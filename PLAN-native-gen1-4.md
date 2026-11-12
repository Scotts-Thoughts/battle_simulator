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
| Emerald/FireRed | `Random()`: LCG on `gRngValue`, no separate battle RNG | `VBlankIntr` and `VBlankCB_Battle` every frame; FireRed's rain animation (`AnimTask_CreateRaindrops`, even with animations off) | Hook `Random`; battle callers (by LR) take the stream, frame and animation callers are left alone. Matching from a seed does not work: the LCG advances every frame, so the draws depend on text and menu timing |
| Platinum/HGSS | see 1.2 | | |

Gen 1 and Gen 3 therefore work like Crystal: a stream, not a seed.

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
King's Rock, Future Sight's side flag, Struggle's target, Roar's loop. About 22,000 lines of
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
offsets and the same RNG call sites. HeartGold has 225 battle-script commands to Platinum's 223 (a
mid-battle trainer message check and a display call), so the command table is built per ROM by
name, as for Crystal; it has one more server state (the Bug-Catching Contest).

**Decompilation.** Platinum is all C: `battle_script.c` 12,100 lines, `battle_lib.c` 8,200, the
player controller 4,900, `trainer_ai.c` 4,200 (109 AI commands), plus 8,100 lines of AI script and
about 12,000 lines of effect, sub- and move scripts read from the ROM. HeartGold has its battle
commands, library and server in C, but its trainer AI (12,600 lines) and the opponent controller
are still assembly; the AI is ported from Platinum's C and verified on HeartGold.

**Shape of the port.** Rust structs laid out exactly like the C structs (`#[repr(C)]`, cast to and
from the bytes of the snapshot's battle context, about 0x3160 bytes, plus the parties and trainer
data), so importing is one copy and native-check is a byte comparison with a mask. Battle and AI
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
3. Generation 3: parity mode on the GBA emulator, then Emerald and FireRed, stp and cartridges.
4. Generation 4: Platinum, HeartGold/SoulSilver, stp and cartridges.
5. Everywhere: `run --native` and the app's *native* choice for every game, `native-check`, a
   sweep over every trainer, results in this file and the README.

Each game is checked the same way: native-check on the strategies in `strategies/` and on a sweep
of every trainer (`fixture`), the Thunder-accuracy test, native win rates inside ideal mode's
intervals, and speed on one and four threads. A game's branch state is pushed when its engine
passes.

## 4. Results

(Each game's section is added below as it passes.)
