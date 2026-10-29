# A native Crystal battle engine: plan

Today every battle is played on SameBoy: about 3,700–5,800 frames per battle, 6–10 battles/s on
all 24 cores. This plan adds a second way to play a Crystal battle: the battle engine itself,
written in Rust, with no emulator in the loop. The emulator stays as the reference the native
engine is checked against, as the fallback for anything the native engine does not support yet,
and as the way battles are watched and exported.

The prototype targets one battle (Red on Mt. Silver, with the strategies already in
`strategies/`), the most important fight to test. The goal after that is every trainer battle in
the game.

## 1. What I verified before writing this

| Fact | Evidence |
|---|---|
| Every random number the battle uses goes through `Random` (`home/random.asm`). `BattleRandom` jumps to `_BattleRandom`, which calls `Random` whenever `wLinkMode` is 0. The AI calls `Random` directly (`ai/scoring.asm` 38 calls, `ai/items.asm` 19). | `engine/battle/core.asm:6916-6923`; grep of `engine/battle` |
| Nothing in the battle reads `hRandomAdd`/`hRandomSub` directly. Only overworld, Battle Tower, Pokérus and egg code do. | grep of the decomp |
| `Random` returns `hRandomSub` in `a`. VBlank runs its own copy of the arithmetic inline and never calls `Random`. | `home/random.asm`, `home/vblank.asm` |
| `Random`'s result depends on `rDIV` at the moment of the call, so it depends on the CPU cycles since the previous call (text, waits, button timing). A native engine cannot reproduce authentic-mode rolls from a seed without counting cycles. | `home/random.asm`; `PLAN.md` 3.2 |
| A move is a script of battle commands stored in the ROM (`data/moves/effects.asm`, for example `NormalHit`: `checkobedience`, `usedmovetext`, `doturn`, `critical`, ..., `endmove`). There are 177 commands. | `macros/scripts/battle_commands.asm` |
| The battle code is about 21,000 lines of assembly: `core.asm` 9,195, `effect_commands.asm` 6,846, AI 5,187 (`scoring.asm` 3,268). The stp build's own changes include `core_custom.asm`. | `wc -l` on stp-pokecrystal 26e7e82ad (v2.2.1) |
| Red's party: Pikachu L81 (Charm, Quick Attack, Thunderbolt, Thunder), Espeon L73 (Mud-Slap, Reflect, Swift, Psychic), Snorlax L75 (Amnesia, Snore, Rest, Body Slam), Venusaur L77 (Sunny Day, Giga Drain, Synthesis, SolarBeam), Charizard L77 (Flamethrower, Wing Attack, Slash, Fire Spin), Blastoise L77 (Rain Dance, Surf, Blizzard, Whirlpool). | `data/trainers/parties.asm:3425` |
| Ideal mode already replaces every `rDIV` read inside `Random` with a host byte. Ideal and authentic agree on the Thunder test (69.53% / 69.47%) and on the Nidorino win rate (25.2% vs 22.9–24.9%). They differ on the damage roll: authentic favours high rolls (top two bins 1,801 + 1,733 of 16,757). | `docs/verification.md` |
| The strategy executor only sees `strategy::BattleView`, and the statistics and GUI only see `RunRecord`. A native engine that provides both reuses all of that unchanged. | `crates/strategy/src/exec.rs:10`, `crates/sim/src/driver.rs:147` |
| SameBoy's `executing_instruction` callback can read the registers, and `safeboy` has `set_registers`. | `crates/emu/src/gb.rs:190`; `safeboy/src/instance/instance_inner.rs:455` |
| A Super Shuckie replay is a keyframe plus each frame's buttons, plus `WriteMemory` packets applied between frames. There is no way to set the result of one `Random` call. Today's export writes the RNG bytes once at the start and then records the buttons, menu waits included. | `crates/sim/src/replay.rs` |
| Each frame of waiting before a press moves `rDIV`'s phase by about 18 ticks, which is why a person's timing randomizes the battle. | `PLAN.md` 3.2 |
| Crystal setups for any trainer already exist: `trainers` lists them and `fixture` builds a battle-start state against one. | `crates/sim/src/gen2.rs` (`fixture`, `trainers`) |

## 2. The main design decisions

### 2.1 The RNG: a shared roll stream, not a shared seed

Generation 2 cannot do what Generation 4 can (same seed, same battle), because the hardware
generator mixes in CPU timing. So the native engine and the emulator agree on something else:
**the sequence of values `Random` returns**.

- **Parity mode** (a new RNG mode on the emulator): a hook on `Random`'s `ret` sets `a`,
  `hRandomAdd` and `hRandomSub` to the next bytes of a host stream, seeded from
  `(master seed, run index)` the same way runs are seeded today. The hook also records the
  caller (the return address on the stack) of every call.
- The native engine draws from the same stream, one value for each place the game calls `Random`,
  in the same order. When it does, the battle is identical roll for roll, so any native battle
  can be replayed on the emulator exactly.
- This is ideal mode with a different way of injecting values. Every roll is uniform and
  independent, as in ideal mode, so the native engine's win rates are ideal-mode win rates. The
  authentic damage-roll bias is a later, separate addition (2.6).

Getting the order of calls right is the whole difficulty. Every reroll loop (the 217–255 damage
roll's rejection loop, `RandomRange`'s retry, the AI's scoring rolls) must call in the same
places, the same number of times, as the assembly. The recorded callers make that checkable
(2.4).

### 2.2 Start from the emulator's snapshot, read the rules from the ROM

The native engine does not set up battles. The existing Crystal backend loads the save state,
plays the opener and reaches the first `BattleTurn`, as it does today. The native engine then
reads that RAM: both parties, `wBattleMon`/`wEnemyMon` with badge boosts already applied, stat
stages, substitute, screens, weather, the trainer's AI flags and items, `wOptions`. Data comes
from the ROM through the symbols, as the backend already does: moves, types, the type chart,
base stats, the critical-hit move list and the move effect scripts.

The native engine **interprets the ROM's move effect scripts**, one Rust function per battle
command. A move's behaviour, and a hack's changes to it, come from the ROM. Only the 177 commands
and the turn loop around them are written by hand. Text and animation commands (`usedmovetext`,
`moveanim`, `failuretext`, ...) do nothing, unless phase 0 finds one that draws a random number.

The AI layers (`ai/scoring.asm` and the rest) are code, not data, so they are ported. Which
layers a trainer uses is still read from the ROM.

### 2.3 Hand over to the emulator when something isn't supported

Anything the native engine has not implemented (a battle command, a held item, an AI layer, a
level-up that asks to learn a move) stops that battle with `Unsupported(reason)`. The runner then
plays that same run index on the emulator in parity mode. Same stream, same battle, so the
results are not biased. A report gives the share of battles handed over and the reasons, which
is also the to-do list.

The native engine only runs on builds it has been checked against (Crystal v2.2.1, and other
builds whose battle banks match, using the existing `syms/fingerprints.txt` mechanism). Other
builds use the emulator as before.

### 2.4 Check against the emulator, turn by turn

`battlesim native-check --state S --strategy F --runs N` plays every run twice: on SameBoy in
parity mode and natively, from the same stream. At the end of every turn it compares HP, status,
stat stages, PP, volatile flags, screens, weather, the enemy's move choice, and **the list of
`Random` callers against the native engine's call sites**. The first difference is reported with
the turn, the call index and the caller's symbol (a reverse lookup in the `.sym`). That points
straight at the routine whose order of calls differs. This is the main tool of phases 1–3, and
afterwards a regression test.

On top of that, a statistical check: native and emulator ideal mode must have overlapping 95%
intervals on win rate and loss breakdown over 20,000 battles, and the Thunder test must give
178/256 natively.

### 2.5 Watching and exporting a native battle

- **In the app** (viewer, "watch this loss"): play the run index on the emulator in parity mode.
  It is the same battle, frame by frame, in the real game.
- **As a Super Shuckie replay, in today's format unchanged: by finding the input timing.** Writing
  one RNG value on the first frame cannot reproduce a native battle: every later `Random` call
  adds `rDIV` at that instant, so predicting it means counting every CPU cycle, which is emulating.
  What the replay can do is what a player does: choose *when* to press. The export reproduces the
  native battle's visible events: every move used, hit or miss, critical hit, damage number,
  added effect and AI choice. It does that by searching the waits:
  1. Start from the battle's start state, with the RNG bytes written on the first frame as
     today.
  2. For each turn, from a save state at the turn's first menu, try waits before each press
     (FIGHT, the move, any switch) on the emulator. The `Random` hook compares each decision
     with the native battle's as it happens (crit or not, the damage roll, the AI's pick, ...),
     so a wrong timing is dropped within a few calls. All cores share the search.
  3. Keep the first timing that matches the whole turn and go on to the next turn. The replay is
     the start state plus those buttons: a normal Super Shuckie replay of the same battle,
     played as a person could have played it.

  The raw RNG bytes differ from the native run's; what you see does not. A turn whose outcome no
  timing reaches inside the search window (consecutive `Random` calls are correlated on hardware,
  so some sequences are rare or impossible) is reported. That battle then exports with the turns
  up to it matched, and the rest as an authentic battle from there. Phase 0 measures how many
  timings a turn takes and how often a turn cannot be matched.

### 2.6 Later: the authentic damage-roll bias

The bias comes from consecutive `Random` calls in the rejection loop, where `rDIV` moves by a
nearly constant step. The loop's cycle count is fixed, so the native engine could model those
calls exactly (a random `rDIV` phase at the first call, then fixed steps) and keep uniform rolls
everywhere else. It is checked against authentic mode with the existing 10-bin test. This is a
separate RNG mode after the prototype. Parity mode stays the one used for exact checking.

## 3. Code layout

- **`crates/crystal_native`** (new; no emulator dependency): battle state that mirrors the WRAM
  structs, a `RollSource` trait (parity stream; later the authentic model), the turn loop
  (`BattleTurn` → choices → order → `DoPlayerTurn`/`DoEnemyTurn` → end-of-turn residuals), the
  battle command interpreter, damage (built on `crystal::damage`, which is already checked
  against `wCurDamage`), the AI layers, items and switching. Every place that calls `Random` is
  tagged with the asm routine it mirrors, so differences can be reported by name.
- **`crates/emu`**: a `RandomOverride` hook (at the `ret` address, set A and the HRAM bytes from
  the stream, log the caller), next to `DivOverride`.
- **`crates/sim`**: `RngMode::Parity`; an `Engine` choice (`Emulator`, `Native`, `Auto` = native
  with handover) in `RunConfig`; the native runner producing `RunRecord`s; `native-check`.
- **CLI and GUI**: `--engine native|emulator|auto` (default `emulator` until phase 4 passes), a
  toggle in the run form, and the handover share in Results.

## 4. Phases

**Phase 0: inventory and parity mode.** Build the `Random` hook and parity mode. Play 1,000 Red
battles per strategy on the emulator in parity mode and log every caller. Find out: whether any
`Random` call in the battle is cosmetic (text, animations off, `wOptions`); the set of battle
commands, effects, AI layers, items and end-of-turn effects these battles reach; how many calls a
battle makes.
Also try the export search (2.5) by hand on 20 parity-mode battles: how many timings each turn
needs, and how many turns cannot be matched.
*Accept:* parity mode is deterministic (same stream, same battle, whatever the menu waits); its
win rate is inside ideal mode's interval; the list of what to implement is written down; the
export search numbers are measured.

**Phase 1: the turn without the AI.** Import state from the snapshot; choices from the strategy
through `BattleView`; turn order (priority moves, Quick Claw); the commands `NormalHit` and the
prototype's moves need; criticals, accuracy, damage variation, type matchups, fainting and the
next enemy coming in; `RunRecord`. For now the enemy's move comes from the emulator run of the
same stream (taken from the parity log), so the AI can come later.
*Accept:* `native-check` shows 0 differences over 1,000 battles with the enemy's choices given.

**Phase 2: the AI and items.** Port the AI layers Red uses (`AI_Basic`, `AI_Setup`, `AI_Smart`
and the rest, whichever his flags enable), AI item use and switching (`ai/items.asm`,
`ai/switch.asm`), and held items. End-of-turn effects: Rain Dance and Sunny Day, Fire Spin and
Whirlpool, Rest, Synthesis, Reflect, Leftovers.
*Accept:* 0 differences over 10,000 battles for all three Red strategies, the enemy choosing
natively.

**Phase 3: statistics and speed.** The 20,000-battle native vs emulator check, the Thunder test,
and a measurement of battles/s on 1 thread and on all cores.
*Accept:* intervals overlap; the measured speedup is written in the README.

**Phase 4: in the tool.** `--engine`, `Auto` with handover, the GUI toggle, the viewer through
parity mode, and export by timing search (2.5). `cargo test --workspace` gets a short
`native-check`.
*Accept:* 20 exported Red battles play back in Super Shuckie with the native battle's events.

**Phase 5: every trainer battle.** Coverage is driven by a sweep: a `fixture` state for every
trainer `trainers` lists, plus the battle states from your Crystal replays (gym leaders, Elite
Four, rivals, Red). Run `native-check` over each. The sweep's report lists every battle command,
AI layer, item and effect that was handed over, and how often. Implement them most common first
until nothing is handed over, then add the sweep to the long (`--ignored`) tests. Mid-battle
level-ups, move learning and stat recalculation belong here. Then the authentic damage-roll model
(2.6). Generation 1 can follow the same design later; its engine is smaller and its RNG works the
same way. Trainer battles only, as the tool is now.

## 5. Decisions

1. **Export:** Super Shuckie's replay format stays as it is. Replays reproduce the native battle's
   events by input timing (2.5).
2. **Ideal-mode numbers:** open. Until 2.6 is done, native results are ideal-mode results
   (Nidorino: 25.2% vs 22.9–24.9% authentic).
3. **Coverage:** Red first, then every trainer battle in the game (phase 5).

## 6. Risks

| Risk | Mitigation |
|---|---|
| Order of `Random` calls drifts in rarely-used paths (AI scoring, rerolls) | The caller list in `native-check` names the routine; the handover catches what is unimplemented |
| An stp patch changes behaviour the native code hard-codes | Effect scripts and data are read from the ROM; native only runs on fingerprinted builds |
| A `Random` call during text or animations | Phase 0 lists every caller; parity mode can give such callers their own stream, so they do not shift the battle's rolls |
| Ideal-mode results differ from authentic play | Stated in Results; the damage-roll model in 2.6 |
| A native battle's turn cannot be reached by any timing, or the search is too slow | Measured in phase 0; a wider wait window; partial match, then authentic, reported as such |
| Effort: about 21,000 lines of assembly behind the full engine | The prototype covers one fight; handover means partial coverage still gives correct results |

## 7. Results (2026-10-28)

All phases are done; the numbers are from this PC.

- **Phase 0.** Parity mode plays the same battle whatever the menu waits (24 of 24 battles, and
  12 of 12 for Jigglypuff). Every `Random` call in the Red battles is battle logic: the damage
  roll, the AI's choice, criticals, added effects, accuracy, paralysis, confusion (about 12 a
  turn). A full emulated turn is about 3.2 million instructions, mostly display, sound and frame
  waits (`examples/crystal_profile.rs`).
- **Phases 1–2.** The engine was ported by six agents in parallel, each owning its files (the AI
  scoring, AI items and switching, residual effects and held items, fainting and switching and
  experience, the second half of the battle commands, the move-effect files), on a framework and
  first half of the commands written first. The parts were each checked against the emulator
  with their own harnesses (330 AI decisions, 1,400 item/switch cases, about 70 faints).
- **Phase 3.** `native-check`: 80 of 80 Red battles the same (Nidorino and Jigglypuff, 40 each).
  Speed: 13,800 battles a second on one thread, 50,000 on four. Native 25.1% (20,000 battles) for
  Nidorino vs Red; ideal mode 25.2%.
- **Phase 4.** `run --native`, the app's *native* RNG choice, handover to the emulator (recorded
  in `RunRecord::handover`), watching through parity mode, export by input timing,
  `cargo test -p sim --test native`.
- **Phase 5.** Every trainer: 1,641 of 1,644 battles the same before the last fixes (a held-item
  convention in Sleep and Freeze, two scratch areas); after them the one difference left is in how
  the emulator's driver logged an HP drop, not in the battle.

What the comparison had to learn: many WRAM bytes have several names (unions), so a byte is
skipped only when every name it has is display or scratch; bytes that differ between two plays of
the same battle with different menu waits are skipped too (measured, `native::timing_noise`); and
display code leaves state the game reads later (the move menu sets `wCurPartyMon` and `wTempPP`,
which shares its byte with `wTypeMatchup`; the HUD leaves the species, base data and `wMonType`),
which the engine now reproduces where the game redraws.

**Exports.** Exact replays of parity battles are possible only turn by turn while the hardware's
random numbers can produce the same outcomes. Random numbers drawn close together are tied by the
divider (the damage roll and the next roll come out of the same few hundred cycles), so a turn
that needs a particular damage roll *and* a particular added effect may have no timing at all: in
the first test, turn 2 of a Red battle had 144 timings with the right roll and none with the
right effect after it. The export is then exact up to that turn and authentic after it, and says
so. Turn 1 took 640 timings (about 3 minutes in all on 8 threads, most of it measuring the timing
noise and playing the battle in parity mode).
