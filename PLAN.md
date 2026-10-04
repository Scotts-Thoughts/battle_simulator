# Battle Simulator for Pokémon Solo Challenges — Implementation Plan

Written 2026-10-02. MVP target: Pokémon Crystal (your patched build, `2-Crystal v2.2.1.gbc`).

(Since then the tool also covers Red, Blue and Yellow on SameBoy and Emerald and FireRed on mGBA,
each game behind the `Backend` trait in `crates/sim/src/backend.rs`, built the way this plan lays
out for Crystal. What differs per game is in the README; the measurements are in
`docs/verification.md`.)

## 1. What we are building

A Rust tool that takes

1. a Super Shuckie save state with the player standing next to a trainer,
2. a strategy ("Curse x6, then Return, Rest if Body Slam can KO"),

and plays that battle thousands of times in the real game engine, with different RNG each time,
to report the chance the strategy wins (with a confidence interval), where it loses, and why.

Because the real ROM is running, everything the game does is included for free: trainer AI, AI
item use, mid-battle level-ups, badge boosts, every Gen 2 bug, and every change in your patch.
Nothing about battle mechanics is re-implemented, except one small damage calculator used for
"am I in KO range" conditions (section 7.4), and that is checked against the emulator.

## 2. What I verified before writing this

| Fact | Evidence |
|---|---|
| Super Shuckie's Game Boy core is SameBoy, wrapped by the `safeboy` crate vendored at `A:\Programs\supershuckie\third-party\safeboy`. | `supershuckie-core/src/emulator/game_boy_color.rs` |
| A `.save_state` file is the raw SameBoy state, with no wrapper. | `supershuckie-frontend/src/lib.rs:341-356, 503` |
| Crystal is created as `Model::Cgb0` with `bootrom/cgb/cgb_boot/cgb_boot_fast.bin` and `RtcMode::Accurate`. | `supershuckie-frontend/src/lib.rs:1225, 1302` |
| The new bot API (`/step`, `/read-memory`) costs about 2.8 ms per round trip plus about 1 ms per frame, has no save-state route, and serves one game on one fixed port. | `bot-input-spec.md`, `docs/external_commands.md` |
| SameBoy driven directly from Rust runs Crystal at **about 2,100 frames/s per thread (35x real time)**; a save or load of a state takes **about 8 µs** (116 KB). This PC has 24 logical cores. | Throwaway benchmark I built and ran today (20,000 frames from boot; rendering on or off made under 5% difference) |
| That benchmark built with your default `x86_64-pc-windows-msvc` toolchain, with `C:\msys64\ucrt64\bin` on `PATH`. | Same benchmark |
| `stp-pokecrystal/pokecrystal.gbc` is byte-identical to `roms/2-Crystal v2.2.1.gbc`, so `pokecrystal.sym` gives exact addresses for the ROM you play. | SHA-1 `57debaef…` on both |
| Battle RNG outside link battles is `Random`: `hRandomAdd += rDIV`, `hRandomSub -= rDIV`, also run once per frame in VBlank. | `home/random.asm`, `home/vblank.asm`, `engine/battle/core.asm:6916` |
| `wOptions` bit 4 (`NO_TEXT_SCROLL`) makes text print instantly; bit 7 turns battle animations off. | `home/print_text.asm:13`, `constants/wram_constants.asm` |
| `safeboy` exposes `read_memory` and `executing_instruction` callbacks. | `safeboy/src/instance/instance_inner/callbacks.rs` |
| Your Crystal `save states` folder in Super Shuckie's `UserData` is currently empty. | Directory listing |

Not yet measured: how many frames one full battle takes. Every throughput figure below that
depends on it is an estimate until Phase 0 measures it.

## 3. The main design decisions

### 3.1 Embed the emulator core in-process instead of driving the Super Shuckie app

You suggested running Super Shuckie headless and using its programmatic input system. I recommend
using the same emulator core (the same vendored `safeboy` crate, constructed the same way) inside
the simulator process, not the app's REST API.

- **Speed.** REST stepping costs about 1 ms per frame plus 2.8 ms per call. In-process is about
  0.48 ms per frame with no per-call cost.
- **Parallelism.** The app is one game on one port. In-process, each worker thread owns an
  emulator, so throughput scales with cores.
- **Save states.** The REST API cannot load a state. In-process a load is 8 µs, so each run
  starts from a snapshot in memory.
- **Compatibility is kept.** Same SameBoy version, model, boot ROM and RTC mode, so states saved
  in Super Shuckie load as they are. The tool checks the state's model on load
  (`safeboy::model_for_save_state`).

Depend on `safeboy` only, not `supershuckie-core`: the core crate unconditionally links melonDS,
mGBA and Azahar, which the simulator does not need.

The REST bot API remains useful for one thing: an optional "watch this strategy in the real
app" mode later (section 9, Phase 8).

### 3.2 Randomness: inject entropy into the game's own RNG

A save state is deterministic. The same state with the same inputs gives the same battle every
time. Each run needs fresh entropy.

**Default ("authentic") mode.** At every decision point (each time the battle menu appears), the
driver writes two bytes from a host PRNG into `hRandomAdd` and `hRandomSub`, and waits a random
0–15 frames before pressing anything. Each frame of delay shifts `rDIV` by about 18 ticks, so the
delay covers the divider's phase as a human's input timing does. The game's `Random` routine
is untouched, so the relationship between consecutive rolls within a turn is the one the real
game has.

**Fallback ("ideal") mode.** Use the `read_memory` callback to replace the value read from `rDIV`
while the program counter is inside `Random`, with a host PRNG byte. Every random number is then
uniform and independent. This costs a callback per memory read; the slowdown needs measuring.

**Gate.** Phase 3 runs a statistical check (crit rate, the 39 damage rolls, accuracy, secondary
effect rates, AI move choice) on about 100,000 single turns. Authentic mode ships as the default
only if it passes; otherwise ideal mode becomes the default.

Every run's host PRNG is seeded from `(master seed, run index)`, so any single run can be
replayed exactly, regardless of how threads were scheduled.

### 3.3 Drive the game with button presses, read state from RAM

- Actions go through the joypad, as a player's would. The only memory writes are the RNG bytes
  above and, at setup, the speed flags in `wOptions`.
- State (HP, status, stat stages, screens, weather, PP, current enemy mon, battle result) is read
  straight from WRAM each frame; a read is a slice into SameBoy's memory and costs nothing.
- All addresses are looked up by name in `pokecrystal.sym` at startup, never hard-coded, so a new
  build of your patch works by pointing at its `.sym`.
- Move, species and item names, move data, base stats and the type chart are read out of the ROM
  through the same symbols, so the strategy file's names and the damage calculator always match
  the ROM under test.

### 3.4 Speed levers, in the order they will be applied

1. In-process core, one emulator per thread (rayon), rendering off.
2. Play the opening once: talk to the trainer, get to the first battle menu, snapshot there.
   Every run starts from that snapshot. Nothing random happens before the first menu in a trainer
   battle (the enemy picks its move after you pick yours).
3. Set instant text and animations off in `wOptions` before the snapshot (configurable, in case
   you want the exact timing of your recording settings).
4. Stop each run the moment the game sets its result; do not play the victory or blackout text.
5. Stop the whole job early once the confidence interval is as narrow as requested.
6. Later and optional (Phase 7): compiler tuning (clang, LTO, PGO), and an opt-in "turbo" mode
   that shortens the game's delay loops in the in-memory ROM copy, accepted only if its win-rate
   distribution matches normal mode.

**Throughput estimate.** `battles/s ≈ effective threads × 2,100 ÷ frames per battle`. If a Red
fight is around 8,000 frames with instant text and no animations (my estimate, not measured), one
thread does a battle in about 4 s, and 12–20 effective threads give 3–5 battles/s: 1,000 battles
in 3–5 minutes, 10,000 in 35–55 minutes. Short fights (a gym leader swept in six turns) will be
several times faster.

## 4. Architecture

```
battle-simulator/                 Cargo workspace
  crates/
    emu/        SameBoy wrapper: load ROM + state, step frames, input, memory, snapshot
    crystal/    Game knowledge: .sym parser, ROM tables, charmap, BattleState reader,
                menu detector, damage calculator
    strategy/   Strategy language: parser, AST, validator, per-run executor
    sim/        Battle driver (state machine), run loop, entropy, parallel runner,
                statistics, run logs
    cli/        `battlesim` binary
    gui/        `battlesim-gui` (egui), Phase 6
  strategies/   Example .strat files (your three examples)
  tests/        Fixture states (git-ignored), golden logs
```

`crystal` sits behind a `Game` trait (state reader, menu detector, input recipes, data tables) so
other generations can be added later without touching `strategy` or `sim`.

First commit includes a `.gitignore` covering `*.gb *.gbc *.gba *.nds *.3ds *.sav *.save_state`
and `target/`, per your context file.

Licensing note: `safeboy` is GPL-3.0-only, so if you distribute the tool it must be GPL-3
compatible.

## 5. Component design

### 5.1 `emu`

```rust
pub struct Emulator { /* safeboy::Gameboy */ }
impl Emulator {
    pub fn new(rom: &[u8], boot_rom: &[u8]) -> Self;          // Cgb0, RtcMode::Accurate, turbo, no audio
    pub fn load_state(&mut self, state: &[u8]) -> Result<()>;
    pub fn save_state(&self) -> Vec<u8>;
    pub fn run_frame(&mut self, buttons: Buttons);
    pub fn wram(&self) -> &[u8];  pub fn hram(&self) -> &[u8];
    pub fn write(&mut self, addr: Addr, bytes: &[u8]);
    pub fn registers(&self) -> Registers;
    pub fn set_rendering(&mut self, on: bool);                // on only for the viewer
    pub fn frame_pixels(&self) -> &[u32];
}
```

The boot ROM is taken from Super Shuckie's `bootrom/cgb/cgb_boot/cgb_boot_fast.bin` (path in
config, embedded at build time as a default).

### 5.2 `crystal`: symbols, data, state

- `Symbols::load("pokecrystal.sym")` gives name → (bank, address). A sanity check at startup
  compares a few known byte patterns in the ROM at symbol addresses, to catch a `.sym` that does
  not belong to the ROM.
- `RomData`: move table (power, type, accuracy, PP, effect), move/species/item names decoded via
  the charmap, base stats, type matchups.
- `BattleState` snapshot, read each decision point:
  - mine: species, level, HP/max, status, battle stats, stat stages, moves, PP, item, substatus
    flags (confused, attracted, cursed, encored, disabled move…), screens and their counters;
  - foe: the same, plus party slot index (`wCurOTMon`), party size, which mons are fainted;
  - field: weather and its counter, turn counters, last move used by each side;
  - meta: `wBattleMode`, `wBattleResult`, `wBattleEnded`, trainer class and ID.

### 5.3 Battle driver

A state machine advanced one frame at a time:

| Detected state | Action |
|---|---|
| Overworld, before battle | Run the opener: press A (configurable input list) until `wBattleMode != 0`. |
| Text or animation in progress | Tap B. B advances text but never selects anything, so mashing it is safe. |
| Main battle menu (FIGHT / PKMN / PACK / RUN) | Decision point: inject entropy, read `BattleState`, ask the strategy, navigate to FIGHT, press A. |
| Move list | Move the cursor to the chosen move (verified by reading `wCurMoveNum`), press A. |
| Yes/No box (learn a move, "will you switch") | Answer per config; default is No to both. |
| No menu because the game forces the action (asleep, recharging, locked into a move) | Nothing to decide; keep tapping B and log the turn. |
| `wBattleEnded` set, or `wBattleMode` back to 0 | Read `wBattleResult`, finish the run. |

Menu detection uses two independent signals that must agree: the tilemap in WRAM (`wTilemap`
contains the literal menu text and cursor glyph) and the menu cursor variables. Phase 1 confirms
which signals are reliable frame by frame; if the tilemap proves insufficient, the fallback is
the `executing_instruction` callback on the entry addresses of `BattleMenu` and
`MoveSelectionScreen`.

Safety nets: a per-run frame cap and a turn cap (reported as "stalled", never silently dropped),
and handling for a chosen move that cannot be used (0 PP, disabled): fall through to the next
usable step, or to the section's `fallback`, and record that it happened.

The result is the game's own verdict from `wBattleResult`, so double KOs and similar edge cases
are decided by the game, not by the tool.

### 5.4 Runner and statistics

- `rayon` pool; each worker owns one `Emulator` and loops: load snapshot, seed run PRNG from
  `(master seed, run index)`, drive to a result, emit a `RunRecord`.
- `RunRecord`: seed, result, turns, frames, final HP, enemy mon on the field at the end, per-turn
  log (both moves, damage, crit, miss, status changes), which interrupts fired, any fallbacks.
- Summary: win rate with a 95% Wilson interval, losses grouped by enemy mon and by cause (the
  move that landed the KO, and whether it was a crit), turn-count and remaining-HP histograms,
  how often each interrupt fired, stalled-run count.
- Stopping rules: `--runs N`, or `--until-ci 1.0` (stop when the interval's half-width is under
  one percentage point), with a hard cap.
- Output: terminal summary, plus JSON and CSV of all run records.

### 5.5 Replay and debugging

- `battlesim replay --seed S --run I` re-runs one battle with the turn log printed, since runs
  are deterministic given their seed.
- `--watch` opens a window that renders the run at a chosen speed (the viewer in the GUI uses the
  same code). This is the main way to find out why a strategy loses or why the driver got stuck.
- `battlesim inspect state.save_state` prints what the tool sees: trainer, both parties, your
  moves and PP. Run this first on any new state.

## 6. Strategy language

One plain-text format (`.strat`) that both the CLI and the GUI read and write. Simple strategies
look almost exactly like what you wrote in the brief; conditions are the extra friction.

### 6.1 Rules

- One section per enemy Pokémon, by species name (or `#3` for a party slot, for duplicate
  species). An optional `default:` section covers any mon without its own.
- A section is a list of **steps**, run in order:
  - `Move`: use once. As the last step of a section it repeats until the enemy mon is KO'd.
  - `Move xN`: use N times.
  - `Move until <condition>`: repeat until the condition holds; skipped if it already does.
  - `Move until KO`: explicit form of the last-step rule.
  - `Move to +N` / `Move to atk +N`: shorthand for `until my.atk >= +N`. The stat is inferred for
    single-stat moves and for Curse (attack); otherwise it must be named.
- A section may begin with **interrupts**: `when <condition>: Move`. Before every turn the
  interrupts are checked top to bottom; the first one that is true is used for that turn and the
  step list stays where it was. This is your "(interrupt & return)".
- When the enemy mon changes, the new mon's section starts from its first step. If a mon comes
  back after a switch, its section resumes where it left off.
- The validator checks every move name against the moves actually on your Pokémon in the save
  state, and every section name against the trainer's actual party, before anything runs.

### 6.2 Conditions

| Expression | Meaning |
|---|---|
| `my.hp`, `my.hp%`, `foe.hp%` | Current HP, absolute or percent |
| `my.status`, `foe.status` | `par`, `slp`, `psn`, `brn`, `frz`, `none`; shorthand `paralyzed`, `asleep`, … |
| `my.atk`, `my.def`, `my.spe`, `my.spa`, `my.spd`, `my.acc`, `my.eva`, and `foe.*` | Stat stages, −6 to +6 |
| `my.reflect`, `foe.reflect`, `foe.light_screen`, `my.safeguard` | Screen is up on that side |
| `weather` | `rain`, `sun`, `sand`, `none` |
| `my.pp(Move)` | PP left |
| `foe.last_move`, `foe.used(Move)` | Enemy's last move; whether it has used a move since coming in |
| `foe.attracted`, `foe.confused`, `my.confused`, … | Volatile statuses |
| `turn`, `turns_here` | Turn number in the battle, and against this mon |
| `in_ko_range(Move)` | My HP ≤ the enemy's maximum non-crit damage with that move right now |
| `in_ko_range(Move, crit)` | The same, counting a critical hit |
| `in_ko_range(any)` | The same, over all of the enemy's moves |
| `can_ko(Move)` / `always_kos(Move)` | My move can / is guaranteed to KO (max / min roll) |

Combine with `and`, `or`, `not`, and comparisons.

### 6.3 Your three examples

```
# Jigglypuff vs Red
Pikachu:   Return
Espeon:    Attract, Return
Snorlax:
  when in_ko_range(Body Slam): Rest
  Curse x6, Return
Venusaur:  Return
Charizard: Return
Blastoise: Return
```

```
# Nidorino vs Red
Pikachu:   Return
Espeon:    Horn Drill
Snorlax:   Horn Drill
Venusaur:  Return, Rain Dance, Return, Return
Charizard: Thunder
Blastoise: Thunder
```

```
# Nidorina vs Red
Pikachu:
  when in_ko_range(Thunder): Rest
  when my.atk < +2 and foe.used(Charm): Curse
  Attract, Curse to +2, Return
Espeon:    Return
Snorlax:
  when paralyzed or in_ko_range(Body Slam): Rest
  Curse to +6
  Curse until not foe.reflect
  Return
Venusaur:  Return
Charizard: Return
Blastoise: Return
```

Two things in these that I guessed and you should confirm:

- Nidorina vs Pikachu had no attacking move listed; I added `Return` as the final step.
- "Stall until Reflect fades" needs a move to stall with; I used Curse (which fails harmlessly at
  +6). Any move can go there.

### 6.4 The damage calculator behind `in_ko_range`

The only re-implemented mechanic. It reads the battle stats from RAM (which already include stat
stages and badge boosts in Gen 2), and applies the Gen 2 formula: level, power, attack/defense
with the 255 overflow rule, crit rules (double level, ignore stages where the game does), item
boosts, Reflect/Light Screen, weather, STAB, type chart, and the 217–255 roll. Fixed-damage and
variable-power moves (Seismic Toss, Return, Magnitude, Reversal, Hidden Power, multi-hit) are
handled case by case; a move the calculator does not support is a validation error, not a guess.

It is tested against the emulator: during simulation the observed `wCurDamage` for every hit is
compared with the calculator's predicted range, and any value outside the range fails the test.

## 7. Phases

Each phase ends with something runnable and a stated acceptance check.

**Phase 0 — Spike and measurements.**
Workspace, `.gitignore`, `emu` crate. Load a real Super Shuckie Crystal state, mash A through one
Red battle, dump HP each turn. Needs one save state from you (next to Red).
*Accept:* state loads and plays; frames-per-battle measured with default options and with instant
text/no animations; the throughput estimate in 3.4 replaced with a measured one.

**Phase 1 — Game knowledge.**
`.sym` parser, ROM tables, charmap, `BattleState`, `battlesim inspect`. Frame-by-frame recording
of the candidate menu signals through a manually driven battle to choose the detector.
*Accept:* `inspect` prints Red's six Pokémon with moves, and your Pokémon with moves and PP,
matching the game screen.

**Phase 2 — Battle driver.**
The state machine in 5.3, with a trivial "always use move 1" strategy; opener; snapshot at first
menu; result detection; frame and turn caps.
*Accept:* 1,000 consecutive runs from the same state all end in a win or loss with zero stalls;
`--watch` shows a run.

**Phase 3 — Randomness.**
Entropy injection, per-run seeding, the statistical gate from 3.2, ideal mode as fallback.
*Accept:* the same seed reproduces the same battle bit for bit; different seeds differ; the
distribution tests pass in the mode chosen as default, and the report says which.

**Phase 4 — Simple strategies, runner, CLI.** *(first usable version)*
Parser and executor for steps without conditions; validator; rayon runner; statistics; JSON/CSV.
*Accept:* the Nidorino example runs end to end: `battlesim run --state red.save_state
--strategy nidorino.strat --runs 5000` prints a win rate with a confidence interval and a loss
breakdown.

**Phase 5 — Conditions and interrupts.**
Expression language, interrupts, `to +N`, damage calculator with its differential test.
*Accept:* the Jigglypuff and Nidorina examples run; zero calculator mismatches against
`wCurDamage` across 100,000 simulated hits; turn logs show interrupts firing on the right turns.

**Phase 6 — GUI.**
egui desktop app over the same libraries:
- Setup: pick ROM, `.sym`, save state; shows the detected trainer and both parties.
- Strategy: text editor with live validation next to a form builder (one card per enemy mon;
  add step, pick move from your four, pick repeat rule; "add interrupt" opens a condition builder
  with dropdowns). Both edit the same `.strat` text.
- Run: live win rate, confidence interval, runs/s, stop button.
- Results: breakdown charts, sortable run list, click a loss to watch it replayed.
*Accept:* all three examples can be built in the form builder without typing a condition by hand.

**Phase 7 — Performance.**
Profile; clang/LTO/PGO for the SameBoy C code; check scaling across 24 logical cores and pick the
default thread count; measure and, if worthwhile, add the opt-in turbo mode from 3.4.
*Accept:* measured battles/s before and after each change; turbo mode's win rate within the
confidence interval of normal mode on all three examples or it is not shipped.

**Phase 8 — After the MVP (not scheduled).**
Items in strategies (`use Full Restore when …`), comparing strategies side by side with a
significance test, parameter sweeps ("Curse x4 vs x5 vs x6"), "watch in Super Shuckie" through
its bot API, Gold/Silver, then other generations behind the `Game` trait (Gen 1 on the same
SameBoy core first; Gen 3+ need a different core and are a much larger step).

## 8. Testing

- Unit: `.sym` parsing, charmap, strategy parser (the three examples as golden files), condition
  evaluation, Wilson interval.
- Emulator-backed (need the ROM and a fixture state, skipped when absent; fixtures are
  git-ignored): determinism by seed, driver completes N runs without stalling, calculator vs
  `wCurDamage`, RNG distribution tests.
- A sanity benchmark: a strategy with a known analytic answer (for example a one-turn fight
  decided by a single 70%-accurate move) must land inside its confidence interval.

## 9. Risks

| Risk | Mitigation |
|---|---|
| Authentic RNG mode is biased by the fixed timing between rolls | The Phase 3 gate; ideal mode is ready as the fallback |
| Menu detection misfires and presses the wrong thing | Two independent signals; B-only mashing outside menus; stalls are counted and replayable by seed |
| A state saved by a different Super Shuckie/SameBoy version does not load | Depend on the same vendored `safeboy`; check model and report a clear error |
| `.sym` does not match the ROM | Startup sanity check on known byte patterns |
| Frames per battle is much higher than estimated | Phase 0 measures it first; turbo mode in Phase 7 is the lever |
| Damage calculator edge cases | Unsupported moves are refused at validation; differential test against the emulator |
| Hyper-threads give little extra for an emulator workload | Phase 7 measures scaling and sets the default thread count |

## 10. Decisions I need from you

1. **In-process core instead of the Super Shuckie app's REST API** (3.1). This is the largest
   departure from your brief. I recommend it; the plan assumes it.
2. **Speed flags.** May the tool force instant text and animations off for simulations? It only
   changes timing, and the entropy injection makes timing irrelevant to outcomes. I recommend yes.
3. **GUI toolkit.** I planned a native egui app. A local web UI is the alternative if you would
   prefer to style it like your other tools.
4. **Confirm the two guesses in 6.3** (Nidorina's finishing move against Pikachu; what to stall
   with while Reflect is up).
5. **A save state to start with:** Crystal, standing next to Red, facing him, saved from Super
   Shuckie. Phase 0 cannot start without one.
