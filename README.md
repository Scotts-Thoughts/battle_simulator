# Battle Simulator

Plays one Pokémon trainer battle thousands of times **in the real game** with a fixed strategy,
and reports the chance the strategy wins (with a 95% confidence interval), where it loses, and
why. Built for solo-challenge planning against your patched builds:

| Game | ROM on this PC | Console, emulator |
|---|---|---|
| Pokémon Red, Blue | `1-Red v1.0.1.gb`, `1-Blue v1.0.1.gb` | Game Boy (run as Super Shuckie does: Game Boy Color, or Game Boy / Super Game Boy 2), SameBoy |
| Pokémon Yellow | `1-Yellow v1.0.1.gbc` | the same |
| Pokémon Crystal | `2-Crystal v2.2.1.gbc` | Game Boy Color, SameBoy |
| Pokémon Emerald, FireRed | `3-Emerald v1.6.0.gba`, `3-FireRed v1.6.0.gba` | Game Boy Advance, mGBA |
| Pokémon Platinum, HeartGold | `4-Platinum v6.nds`, `4-HeartGold v6.nds` | Nintendo DS, melonDS |
| Pokémon SoulSilver, Platinum (original cartridges) | `originals-SoulSilver.nds`, `originals-Platinum.nds` | the same; symbols from the pret decomps' builds |

See `PLAN.md` for the design (written for Crystal; the other games follow it) and `PLAN-gen4.md`
for Generation 4.

The emulators are Super Shuckie's own, set up the same way, so a Super Shuckie `.save_state` loads
as it is: SameBoy through the vendored `safeboy` crate (CGB-0 with Super Shuckie's fast boot ROM,
accurate RTC; DMG-B and SGB2 for Game Boy games saved in those modes), and mGBA 0.10.5 linked
from the same `libmgba.a` Super Shuckie builds (BIOS skipped with mGBA's built-in BIOS, RTC on a
fake epoch), and melonDS 1.1 through Super Shuckie's own `melonds-rs` wrapper and the
`libcore.a` its build made (FreeBIOS, generated firmware, direct boot, JIT off). Trainer AI, AI
item use, badge boosts, mid-battle level-ups and every bug and patch change come from the ROM
itself.

**Which game** is read from the save state (the ROM title SameBoy records, the game code in
mGBA's header, the copy of the cartridge header a DS keeps in RAM), so `--game` is only needed
where there is no state (`fixture`, `trainers`). The
ROM is then this PC's copy of that game, and its symbols the file in `syms/` that matches the
ROM's SHA-1. For Platinum, with two ROMs, a state picks the one whose cartridge header it holds;
without a state `--game platinum` means your v6 build, and `--rom originals-Platinum.nds` the
original. `--rom` and `--sym` override both (see Commands).

## Quick start

```powershell
# one-time: SameBoy's C core and the mGBA shim build with MSYS2's gcc
$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
cargo build --release
# binaries land in C:\Users\scott\.cargo-targets\battlesim\release\ (see "Building")

# a Crystal state next to Red on Mt. Silver (any game's state works the same way)
battlesim inspect --state mt-silver.save_state
battlesim run --state mt-silver.save_state --strategy strategies\nidorina-vs-red.strat --runs 5000
battlesim-gui --state mt-silver.save_state --strategy strategies\nidorina-vs-red.strat
```

The save state must be taken in the overworld **facing the trainer** (the opener presses A until
the battle starts; `--opener a,a,b` changes that). A state saved mid-battle also works, with a
warning: the enemy's first move is already chosen in it, so turn 1 would be the same every run.

## What a run looks like

```
Win rate: 7.1%  (95% CI 5.7% – 8.9%)  over 1000 decided battles
  wins 71  losses 929  draws 0  stalled 0
  RNG mode: Authentic   6.11 battles/s   5811 frames per battle   (164 s)

Losses by enemy Pokémon:
  #2 ESPEON                 648  (69.8% of losses)
  #3 SNORLAX                121  (13.0% of losses)
  #5 CHARIZARD               86  (9.3% of losses)
  ...
Losses by cause (the move that landed the KO):
  ESPEON's PSYCHIC                            579
  CHARIZARD's FLAMETHROWER                     80
  ESPEON's PSYCHIC (critical hit)              69
  SNORLAX's BODY SLAM (critical hit)           66
  ...
Interrupts fired (total over all runs):
  Pikachu: when line 7 -> Curse              1450
  Snorlax: when line 11 -> Rest               472
  Pikachu: when line 6 -> Rest                 99
```

(Crystal: Nidorina L78 from your Mt. Silver save, `strategies/nidorina-vs-red.strat`. Psychic is
super effective on Poison: Espeon decides most of these battles.)

## Commands

| Command | What it does |
|---|---|
| `battlesim inspect --state S` | What the tool sees: your Pokémon (moves, PP, battle stats), the trainer and their party. Run this first on a new state. |
| `battlesim check --state S --strategy F` | Validate a strategy against that battle without running it. |
| `battlesim run --state S --strategy F [--runs N] [--until-ci 1.0] [--threads T] [--seed X] [--mode authentic\|ideal] [--max-delay F] [--turbo] [--json out.json] [--csv out.csv] [--logs]` | Simulate and summarize. `--until-ci 1.0` stops once the 95% interval is within ±1 point (after at least 100 battles; `--runs` is then the cap). `--logs` keeps every turn of every battle in the JSON. `--turbo` is for the Game Boy games only. |
| `battlesim replay --state S --strategy F --seed X --index I [--watch] [--turn T] [--export-shuckie F.replay]` | Re-run battle *I* exactly and print its turn log; `--watch` opens it in the viewer, `--turn T` starts playback at turn *T*. `--export-shuckie` writes it as a Super Shuckie replay file (see below). Same seed + index = same battle, bit for bit. |
| `battlesim calibrate --state S --strategy F --runs N [--mode M] [--compare-modes]` | Checks against the game: the damage calculator hit by hit, crit rates, the damage-roll distribution, the enemy AI's choices; with `--compare-modes`, authentic mode against itself with 2.5x longer waits (it must not change), or ideal against authentic. |
| `battlesim fixture --game G --out F [--sav S \| --base S] [--mon SPEC]... [--trainer T] [--badges] [--model cgb\|dmg\|sgb2]` | Make a test state without playing: continue a battery save (`--sav`), start from an overworld state (`--base`), or play a new game's intro; optionally replace the party (`Jigglypuff:78:Curse,Return,Rest,Attract:Leftovers[:HP[:STATUS]]`, STATUS `psn tox brn par frz slp`) and start a trainer battle. Trainers are named (`RED`, `ROXANNE`), or given as `CLASS:ID` (Game Boy) or by number (Game Boy Advance, Nintendo DS); an ambiguous name lists the candidates. `--model` picks the Game Boy for a new game. In Generation 4 the built Pokémon have 31 in every IV, no EVs and a neutral nature, and the game builds the trainer's party itself. |
| `battlesim trainers --game G [FILTER]` | Every trainer in the ROM with its party, for `fixture --trainer` (FILTER matches class or party). |
| `battlesim battles --replay R [--save DIR]` | Generation 4: every trainer battle in a Super Shuckie replay (trainer number, name, party, when); `--save` also writes each battle's start state into DIR. |
| `battlesim from-replay --replay R --trainer N [--nth K] --out S` | Generation 4: a save state at the start of the battle against trainer *N* (the *K*th if you fought them more than once), exactly as you played up to it: your party, items and levels, the trainer's real party. Then `inspect`/`run` it like any state. |

`--rom`, `--sym` and `--boot-rom` override the default paths on this PC (the ROMs in
`A:\Dropbox\stp-projects\programs\roms`, the symbol files in `syms/`, Super Shuckie's
`cgb_boot_fast.bin`). Point `--sym` at the symbols of whatever build the ROM is: a `.sym` for the
Game Boy games, and for Game Boy Advance games the list `syms/elf_syms.py` makes from the build's
`.elf` (`readelf -sW pokeemerald.elf > x.txt`, `python syms/elf_syms.py x.txt > x.syms`). Every
address and every table (moves, species, items, type chart, trainers) is looked up by name, and
a startup check refuses symbols that do not match the ROM. The shipped symbols are from the stp
decomp builds that reproduce the ROMs byte for byte (`KNOWN_ROMS` in `crates/sim/src/game.rs`).

## The GUI (`battlesim-gui`)

Four screens (Setup, Strategy, Results, Issues) under one top bar that holds the battle (your Pokémon
vs the trainer, the state file) and the run controls: battle-count presets (100 / 1 000 / 5 000 /
until the 95% interval is within ±1 point), authentic or ideal RNG, a ⚙ menu for threads, seed,
turbo (Game Boy games) and custom counts, and **Run** (it turns into **Stop** while a run is
going, and a strip along the bottom shows the progress, live win rate, interval and speed). Run
saves the strategy first when it has a file, so the file on disk is always the one the results
belong to. The last state and strategy reopen on launch, and run settings are remembered
(`%APPDATA%\battlesim\gui.prefs`). Edits made to the strategy file in another editor are picked
up within a second; if there are unsaved edits in the app too, it asks which to keep. Any game's
state can be opened; the game is recognized from it.

1. **Setup**: browse for a save state (it loads as soon as it is picked) or a strategy, or drop
   either file anywhere on the window; recent files are one click. ROM, symbols, boot ROM,
   opener and text speed are under *Advanced* (blank = found automatically) and only matter for
   another build. The right side shows what the tool sees: your Pokémon with stats and moves,
   and the trainer's party.
2. **Strategy**: the `.strat` text with live validation on the left (Open / Save / Save as, or
   Ctrl+O / Ctrl+S); on the right one collapsible card per enemy Pokémon with a one-line summary
   of its steps: steps (move + repeat rule from dropdowns, quick-add chips for each of your
   moves) and interrupts with a condition builder (enemy move can KO me, stat stage, status,
   screens/volatile flags, enemy has used, weather, ...; rows joined by and/or, each with a
   "not"). An enemy without a section gets *+ Return* (your first damaging move) or *+ custom*.
   After a run, each card shows how many losses ended against that Pokémon. Click a problem
   with a line number to put the cursor on that line; sections for Pokémon the trainer does not
   have are listed with a one-click **Remove**. Both sides edit the same text; comments at the
   top of the file are kept.
3. **Results**: the win rate and interval, counts, losses by enemy and by cause, HP left after
   wins and interrupt counts; **Run again** (same seed, the strategy as it is now), **New seed**,
   **Export JSON…** and **Copy summary**; the **example replays** as one-click watch chips; the
   change against the previous run (and whether it is more than chance, by a two-proportion test
   at 95%), with every run of the session listed under *This session* along with the sections
   that changed between runs; and a filterable, sortable run list. Click a run for its turn log,
   double-click (or **watch**) to replay it in the game window.

4. **Issues**: every reported issue (below), with what was fixed and the buttons to close it.

Shortcuts: Ctrl+Enter or F5 runs, Esc stops a run (or closes the viewer), Ctrl+S saves the
strategy, Ctrl+O opens one, Ctrl+Shift+O opens a save state, Ctrl+1/2/3/4 switch screens, F12
reports an issue.

### Reporting issues

Press **F12** (or **Report** at the bottom of the left rail) on any screen, mid-run or not, in
the viewer, while typing. The window is captured as it is; mark the problem on it with the
mouse (three colours, thin or thick, Ctrl+Z undoes) and press **Enter**. Then give it a title
and a description, drop in any photos or text files (or browse), and **Submit** (Ctrl+Enter).
The strategy in the editor (unsaved edits included) and the last run's summary go with it unless
unticked, along with what the app was doing (screen, state, game, run settings, any error).

Each report is a folder in `issues/` at the top of the repository (`0007-short-title/`:
`issue.json`, `screenshot.png`, `attachments/`), committed like the code, so it can be pushed and
picked up on another computer (`BATTLESIM_ISSUES` points the app elsewhere). Then run
**`/issues`** in Claude Code: it works through the Open issues one by one, fixes each, writes
`fix-technical.md` (how) and `fix-user.md` (what changed, in plain words), and marks the issue
**Fix applied**. On the Issues screen (Ctrl+4; the rail shows how many are waiting), check each
fix and press **Resolved**, or **Still broken** with a note to send it back to Open; resolved
issues can be **Reopen**ed. The skill is `.claude/skills/issues/SKILL.md`.

### Example replays

Every run (CLI and GUI) picks a few battles worth watching: one loss to each enemy Pokémon (the
most common way to lose to it), one loss to a critical hit, and a typical win (HP left closest
to the median). The CLI prints them with a ready-to-paste `battlesim replay ... --watch --turn T`
command and puts them in `summary.examples` of the `--json` output; the GUI lists them above the
run list, and **watch** opens each one at the turn that matters.

### The viewer

Watching a run simulates it once (a few seconds, with a save state taken every two seconds of
game time), then plays it back from those checkpoints: play/pause, step a frame or a turn in
either direction, a frame slider, a turn box, and clicking a row of the turn log jumps there.
Speeds are 1x–16x or max. Keys: Space plays/pauses, Left/Right step a frame (Shift: 10),
Up/Down a turn, Home/End jump to the ends, Esc closes. The picture is three times the console's
resolution (480x432 Game Boy, 720x480 Game Boy Advance).

**Export Super Shuckie replay…** writes the watched battle as a `.replay` file (any run, not only
the examples; the Results tab has the same button on each example). Drop it in Super Shuckie's
`<UserData>/<rom file name>-data/replays` folder and open it with Replays → Play replay; the
battle plays out exactly as simulated, on the console the state was made on (Game Boy Color,
Game Boy, Super Game Boy 2 or Game Boy Advance). This needs **authentic RNG and turbo off**
(ideal mode feeds the game random numbers the emulator cannot reproduce; turbo patches the ROM in
memory), and for the Game Boy games the default boot ROM (another one makes Super Shuckie warn
about the BIOS hash, though it still plays).

`battlesim-gui --state S --strategy F` opens with both loaded; `battlesim replay ... --watch`
opens the viewer directly.

## Strategy language

One section per enemy Pokémon; steps run in order.

```
# Nidorina vs Red
Pikachu:
  Attract, Curse to +2, Return
  when in_ko_range(Thunder): Rest
  when my.atk < +2 and foe.used(Charm): Curse
Espeon:    Return
Snorlax:
  Curse to +6
  Curse until not foe.reflect
  Return
  when paralyzed or in_ko_range(Body Slam): Rest
default:   Return
```

**Sections.** `Species:` (by name), `#3:` (enemy party slot, for duplicate species) or
`default:` (any mon without its own section). Steps can share a line (comma-separated) or go one
per line. When the enemy mon changes, its section starts at its first step; a mon that comes back
resumes where it left off.

**Steps.**

| Step | Meaning |
|---|---|
| `Move` | Use once. As a section's last step it repeats until the enemy faints. |
| `Move xN` | Use N times (counted when chosen, so a fully paralyzed turn still counts; use `to +N` when the stage is what matters). |
| `Move until <condition>` | Repeat until the condition holds; skipped if it already does. |
| `Move until KO` | Explicit form of the last-step rule. |
| `Move to +N` / `Move to atk +N` | Until my stage of that stat is at least N. The stat is inferred for stat-raising moves (Curse, Belly Drum and Defense Curl included). |

After the last step is used up, its move keeps being used.

**Interrupts.** `when <condition>: Move` lines go after the steps (before them works too). Every turn they are checked
top to bottom; the first true one is used and the step list stays where it was.

**Unusable moves.** If the planned move has no PP or is disabled (or, in Generation 3, the game
would refuse it: Taunt, Torment, Encore, Imprison, a Choice Band lock), the next usable step's
move is used for that turn, then `fallback: Move` if the section has one, then any usable move.
The run records it, and the report counts such runs.

**Conditions** (combine with `and`, `or`, `not`, parentheses; compare with `< <= == != >= >`):

| Expression | Meaning |
|---|---|
| `my.hp`, `my.hp%`, `foe.hp%`, `my.max_hp`, `foe.level` | HP (percent rounds down), level |
| `my.status == par`, `foe.status == slp`; shorthand `paralyzed`, `asleep`, `poisoned`, `burned`, `frozen` (mine) or `foe.paralyzed` | Status: `par slp psn brn frz none` |
| `my.atk`, `my.def`, `my.spe`, `my.spa`, `my.spd`, `my.acc`, `my.eva`, `foe.*` | Stat stage, −6 to +6 (`my.atk < +2`). In Generation 1, `spa` and `spd` both read the Special stage. |
| `my.reflect`, `foe.light_screen`, `my.safeguard`, `foe.spikes` | Screens |
| `foe.confused`, `foe.attracted`, `my.cursed`, `my.encored`, `my.disabled`, `foe.seeded`, `foe.substitute`, `my.toxic`, `my.recharging`, `foe.identified`, `my.protected`, `my.trapped`, ... | Volatile conditions |
| `weather == rain` (`sun`, `sand`, `hail`, `none`) | Weather (Generation 1 has none; hail is Generation 3) |
| `my.pp(Return) > 0` | PP left |
| `foe.used(Charm)` | The enemy mon used it since it came in |
| `foe.last_move == Charm` (`"Body Slam"` with quotes for spaces) | Last move used |
| `turn`, `turns_here`, `foes_left` | Turns you chose a move in this battle / against this mon; enemy mons left |
| `in_ko_range(Body Slam)` | The enemy's Body Slam can KO me right now (its highest non-crit roll ≥ my HP) |
| `in_ko_range(Body Slam, crit)` | The same, counting a critical hit |
| `in_ko_range(any)` | Any of the enemy mon's moves (all four, revealed or not) |
| `can_ko(Return)` / `always_kos(Return)` | My move can KO (highest roll) / always KOs (lowest roll); add `, crit` to count a crit |

Validation runs before anything simulates: every move must exist and be yours (or, in
`in_ko_range` / `foe.used`, one that enemy actually knows), every section must name a mon the
trainer has, every enemy mon must be covered, and the damage conditions only accept moves the
calculator supports (see below). Errors give line numbers.

## Randomness

A save state is deterministic, so each battle needs fresh entropy. Two modes:

- **authentic** (default): the game as you play it. The game's RNG state is seeded once when the
  battle starts, and after that the only entropy is timing: a random 0–120 frame wait at every
  menu before anything is pressed. The game's `Random` is untouched. `--max-delay` changes the
  wait; results do not depend on it (below).
- **ideal**: every call of the game's `Random` gets fresh, independent host randomness: the
  textbook model.

Per game:

| | Seeded at the snapshot (authentic) | Ideal mode | Snapshot (top of turn 1) |
|---|---|---|---|
| Red, Blue, Yellow | `hRandomAdd`/`hRandomSub`, and the divider's phase (below) | every `rDIV` read inside `Random` returns a host random byte | the first `MainInBattleLoop`; the enemy picks its move after you |
| Crystal | `hRandomAdd`/`hRandomSub` | the same | `BattleTurn`, before the enemy AI picks its first move |
| Emerald, FireRed | `gRngValue` (the 32-bit LCG state), and `gRandomTurnNumber` (turn 1's Quick Claw roll, drawn before the snapshot) | a hook on `Random` replaces `gRngValue` with a host random value before every call | `gBattleMainFunc` becoming `HandleTurnActionSelectionState`, before the AI chooses |
| Platinum, HeartGold | the battle's own LCG (`BattleSystem+0x2448`), and `speedRand` (turn 1's Quick Claw rolls) | the battle's LCG gets a fresh host random seed before every frame | the controller starting command selection with turn 0, before the AI chooses |

The Game Boy Advance games advance their RNG every frame (their VBlank handler calls `Random`),
so the waits there spread the battle over the whole RNG cycle; on the Game Boy the RNG bytes
accumulate the divider every frame. Generation 4 is different: the battle has its own LCG that
moves only when the battle logic draws from it, never with time, so when you press a button
cannot change what happens. The waits would add nothing there, so Generation 4 does not wait
(`--max-delay` still adds them), and the same seed gives the same battle, roll for roll, whatever
the waits. Each battle's host PRNG is derived from (seed, battle index) only, so results do not
depend on thread scheduling.

### What the gate found (this changed the design)

Crystal (the first game):

1. **Crystal's damage roll is not uniform on real hardware.** The game picks the 217–255 roll
   by calling `Random` until it gets a value ≥ 217 (about 6.5 tries), and consecutive calls
   differ by an almost constant `rDIV` step, so high rolls come up more often: about 41.5% of
   rolls land in the top 40% of the range instead of 40%. Every mode that leaves `Random` alone
   shows this, with any timing; only ideal mode is uniform. So uniformity is the wrong reference
   for authentic mode, and `calibrate` requires it only of ideal mode on the Game Boy.
2. **Re-seeding at every menu skews the enemy AI.** On real hardware the RNG bytes accumulate
   `rDIV` every frame, so they are tied to the divider's phase; writing fresh bytes breaks that
   tie. Against timing-only entropy, re-seeding changed which move the AI picks when a mon
   comes in (Snorlax used Body Slam 32% of the time instead of 42%; chi² 53, 11 df,
   p = 2×10⁻⁷), while timing-only entropy gave the same AI choices and rolls whether the waits
   were up to 120 or 300 frames (p = 0.999 and 0.99). So authentic mode is timing-only, and
   `calibrate --compare-modes` checks that its results do not depend on the wait length.

Generation 1:

3. **The accuracy roll depends on the divider's phase.** Red/Blue/Yellow roll the damage
   (`Random` until it gives 217–255, from `hRandomAdd`) right before the accuracy roll, so the
   accuracy roll's value depends strongly on where the divider is in its cycle when the battle
   starts: with the same divider phase every run (what a save state gives), a 70% move hit 96.8%
   of the time with no waits and drifted toward 70% only as the waits grew (76.5% at 120 frames,
   69.8% at 4,095). In real play the phase is anywhere in its 4,096-frame cycle, so authentic
   mode also sets it uniformly at the snapshot (keeping the low bits fixed at that point of the
   frame). Then a 70% move hits 71.2% of the time, independent of the waits: the game's own
   number with every RNG state equally likely (ideal mode gives the textbook 178/256 = 69.5%).

Crit rates match the game's table in every game (in Generation 1's authentic mode the rolls
within one battle are correlated, so a single row can stray further than the binomial z allows;
ideal mode matches everywhere), and the analytic test passes in both modes for every game: a
Raichu at 1 HP and poisoned, faster than a lone weak enemy, wins exactly when Thunder hits, so its
win rate is Thunder's hit chance (178/256 = 69.53% on the Game Boy, 45886/65536 = 70.02% in
Generation 3, whose `Random() % 100` favors low values slightly). Measured over 20,000 battles:
Red 71.2% authentic, 69.4% ideal; Emerald 70.2% in both. Full numbers are in
`docs/verification.md`.

## The damage calculator

The only re-implemented mechanic, used by `in_ko_range` and `can_ko`. It reads the battle from
RAM and redoes each game's arithmetic step for step, then `calibrate` checks it against the game
hit by hit (below).

**Crystal**: the battle stats from RAM (stages, badge boosts and burn already applied), the 8-bit
truncation of attack/defense, Reflect/Light Screen, critical hits falling back to unmodified stats
when the defender's stage is at least the attacker's, Light Ball/Thick Club/Metal Powder,
type-boosting items, the 997 cap, weather, badge type boosts (yours only), STAB, the type chart
entry by entry (Foresight included) and the 217–255 roll. Return/Frustration, Hidden Power,
Explosion/Self-Destruct, fixed damage (Seismic Toss, Night Shade, Dragon Rage, Sonic Boom, Super
Fang), OHKO moves and multi-hit moves are handled. Refused: Psywave, Present, Magnitude,
Reversal/Flail, Counter, Mirror Coat, Triple Kick, Rollout, Fury Cutter, Future Sight, Beat Up.

**Platinum, HeartGold** (`crates/gen4/src/damage.rs`): Platinum's `BattleSystem_CalcMoveDamage`
step for step (HeartGold's copy has the same arithmetic): power modifiers (Technician after Charge,
type-boosting items and plates, Muscle Band/Wise Glasses, the orbs, Thick Fat, Heatproof, Dry
Skin, Rivalry, Iron Fist, Mud/Water Sport, the pinch abilities), stat modifiers (Choice items,
Soul Dew, DeepSeaTooth/Scale, Light Ball, Metal Powder, Thick Club, Huge/Pure Power, Slow Start,
Hustle, Guts, Marvel Scale, Solar Power, Flower Gift, sandstorm for Rock types), Simple and
Unaware, critical hits skipping the attacker's drops, the defender's boosts and both screens,
burn, weather, Flash Fire; then ×crit (×3 with Sniper), Life Orb, the Metronome item; **then the
roll**, and only after it STAB (Adaptability) and the type chart row by row in the game's order
with its own rounding (Foresight/Scrappy, Iron Ball, Roost, Gravity, Miracle Eye, Levitate,
Magnet Rise, Wonder Guard, Filter/Solid Rock, Expert Belt, Tinted Lens). Variable power: Flail,
Reversal, Return, Frustration, Hidden Power, Eruption, Water Spout, Wring Out, Crush Grip, Gyro
Ball, Low Kick, Grass Knot, Punishment, Trump Card, Brine, Facade, Weather Ball (fog included),
Rollout, Ice Ball, Fury Cutter, Natural Gift, Fling, SmellingSalt, Wake-Up Slap, hits on Fly,
Dig, Dive and Minimize targets, Reckless; as ranges Magnitude, Present, Psywave and the moves
doubled by what happens earlier in the turn (Payback, Revenge, Avalanche, Assurance, Pursuit).
Fixed damage, OHKO moves, multi-hit moves and Spit Up (no roll) are handled. Refused: Counter,
Mirror Coat, Metal Burst, Bide, Future Sight, Doom Desire, Beat Up.

**Red, Blue, Yellow**: the same structure with Generation 1's rules: one Special stat, critical
hits on the party's unmodified stats (doubling the level), Reflect/Light Screen doubling the
defense, Explosion halving it, the /4 scaling of large stats, STAB, the type chart entry by entry
and the 217–255 roll; fixed and level damage, Super Fang, OHKO moves (by Speed) and multi-hit
moves. Refused: Psywave, Bide, Counter.

**Emerald, FireRed**: `CalculateBaseDamage` and the battle script commands around it
(`damagecalc`, `typecalc`, `adjustnormaldamage`), with the 16-bit stat arithmetic: stat stages
through `gStatStageRatios` (a critical hit ignores your drops and the defender's boosts), badge
boosts (yours), Huge/Pure Power, Hustle, Guts, Marvel Scale, Plus/Minus, Thick Fat, Choice Band,
type-boosting items, Soul Dew, Deep Sea Tooth/Scale, Light Ball, Metal Powder, Thick Club,
Mud/Water Sport, Overgrow/Blaze/Torrent/Swarm, burn, Reflect/Light Screen (Brick Break removes
them first), weather exactly as the game checks it (only Rain Dance-style rain boosts Water),
Flash Fire, Charge, Helping Hand, critical hits, STAB, the type chart entry by entry (Foresight,
Levitate, Wonder Guard) and the 85–100% roll. Moves whose power, type or multiplier the script
sets are worked out the same way: Hidden Power, Return/Frustration, Flail/Reversal, Eruption/Water
Spout, Weather Ball, Low Kick (Pokédex weight), Facade, SmellingSalt, Rollout, Fury Cutter, Triple
Kick, Spit Up, Surf/Whirlpool/Gust/Twister/Earthquake/Stomp against hidden or Minimized targets;
Revenge, Magnitude and Present give ranges. Fixed damage (Seismic Toss, Night Shade, Dragon Rage,
SonicBoom, Super Fang, Endeavor, Psywave's range), OHKO moves (level and Sturdy) and multi-hit
moves are handled. Refused: Counter, Mirror Coat, Bide, Future Sight/Doom Desire, Beat Up.

`calibrate` checks it at the moment the game holds a hit's damage with everything but the random
roll applied, and the calculator, given the same RAM, must produce exactly that number: a
breakpoint at `BattleCommand_DamageVariation` (Crystal) or `RandomizeDamage` (Generation 1), and
in Generation 3 a hook at `Cmd_adjustnormaldamage` (plus `Cmd_adjustsetdamage` for fixed damage).
In Generation 3 the calculator must also work out the move's power, type and multiplier itself
and agree with what the script set.

## Verification

- Unit tests: symbol parsing (`.sym` and GBA symbol lists), the charmaps, ROM tables, the Pokémon
  data encoding, menu paths, strategy parser (the three examples as golden tests), printer round
  trip, executor, condition evaluation, Wilson interval, chi-square, replay format, SHA-1.
- Emulator tests (`cargo test --release -p sim`; they build their fixtures from a new game, no
  save needed, and skip a game whose ROM is missing), for each of Red, Blue, Yellow, Crystal,
  Emerald and FireRed: the analytic Thunder test in both modes, and battles without a stall and
  with zero calculator mismatches; for Crystal, Red, Emerald and FireRed also determinism by seed
  (same seed and index reproduce a battle bit for bit on another emulator instance; different
  indices differ) and `inspect`/validation on a built fixture. Red also runs on every Game Boy
  model; for Emerald and FireRed a run's recorded inputs replay it from its start state (what a
  Super Shuckie replay does), a battery save the game wrote itself continues to the overworld, and
  a state saved in the overworld facing a trainer starts the battle through the opener.
- Calculator vs the game: **0 mismatches in every game** (Crystal 163,888 hits compared; Red,
  Blue and Yellow 30,473; Emerald and FireRed 24,882 across 20 trainers, plus 10,955 in the mode
  comparisons). Details and every RNG measurement are in `docs/verification.md`.
- Super Shuckie: an exported Emerald replay parses in Super Shuckie's own replay reader, and plays
  through Super Shuckie's own mGBA wrapper to the same RAM as in the simulator (compared every
  1,000 frames to the end). An exported Platinum battle reads back with Super Shuckie's replay
  reader (console, core, inputs) and plays on melonDS to byte-identical RAM.
- Generation 4 (`cargo test --release -p sim --test gen4`; the battle states come from your
  replays, see `battles --save`): the analytic Thunder test in both modes, with the same seed
  giving identical battles whatever the menu waits; battles finishing, replaying from their inputs
  alone and from (seed, index); a reused core playing a battle to the same RAM as a fresh one;
  fixtures on all four DS ROMs, from a new game and (your v6 builds) from your battery save (the
  trainer's party as in the ROM, ours as specified, battles to the end, every hit matching the
  calculator); the export check above; and, as long runs (`-- --ignored`), 1,000 battles without
  a stall, the calculator against the game on every trainer battle of your Torterra and Meganium
  runs, and `fixture` against every single-battle trainer of every DS ROM (your v6 builds so far:
  Platinum 899, HeartGold 712, no failures). `cargo test -p gen4` also checks the stat formula against every trainer
  Pokémon in those battle states (730, all equal), and `cargo test -p gui` plays a Platinum
  battle in the viewer without a window: every seek shows exactly the frame of a straight
  playback (both screens). Calibration so far: Platinum's Rival battle 354/354 hits,
  HeartGold's Bugsy 157/157, 0 mismatches.

## Performance

Measured on this PC (Core Ultra 9 285K, 24 cores), instant or fast text and animations off,
authentic mode, all cores:

| Battle | Frames per battle | Battles/s |
|---|---|---|
| Crystal: Nidorina vs Red | ~5,800 | 6.1–6.4 |
| Crystal: Jigglypuff vs Red | ~3,700 | 9.5 |
| Red: Nidoking vs the Champion | ~5,100 | 8.6 |
| Emerald: Snorlax vs Champion Wallace | ~10,400 | 5.8 |
| Emerald: Heracross vs Sidney | ~5,700 | 10.5 |

- One thread runs SameBoy at 2,000–2,500 frames/s (Crystal, Red: 35–40x real time) and mGBA at
  about 3,200 (about 50x); all 24 cores give about 17.5x (Game Boy) to 19x (Game Boy Advance) one
  thread.
- Generation 4 is far slower: melonDS runs a battle at about 700 frames/s on one thread (one
  thread: Platinum's Rival battle, 4,015 frames, 0.18 battles/s; HeartGold's Bugsy, 2,013 frames,
  0.34 battles/s). With both screens drawn, as Super Shuckie does, 24 threads give 7,064 frames/s,
  15.4x one thread; the all-core battle speed is still to be measured. Each core takes about
  220 MB (about 5 GB on every core).
- `--turbo` (opt-in, Game Boy games; not for Generation 4, where instant battle text hung every
  battle): cuts every fixed `DelayFrames` wait to one frame in the
  in-memory ROM; 1.15–1.28x faster, and its win rate fell inside normal mode's 95% interval on
  all three Crystal examples (the plan's condition for shipping it).
- Ideal mode: about 20% slower on the Game Boy (a callback on every divider read), no slower in
  Generation 3 (a hook on `Random` only). `calibrate` is about 2.3x slower than `run` on the Game
  Boy and about 2.2x in Generation 3 (it copies RAM at every hooked hit).

Details: `docs/verification.md`.

## Building

- Rust (stable) and MSYS2's UCRT64 gcc on `PATH` (`C:\msys64\ucrt64\bin`) for SameBoy's C core
  and the mGBA shim, the same setup Super Shuckie builds with.
- MSYS2's `dlltool` cannot handle the space in "battle simulator", so `.cargo/config.toml` puts
  build output in `C:\Users\scott\.cargo-targets\battlesim`.
- `safeboy` is used from `A:\Programs\supershuckie\third-party\safeboy` (the vendored copy with
  Super Shuckie's patches), so both tools always run the same SameBoy.
- mGBA: `crates/emu/shim/gba_shim.c` is compiled against Super Shuckie's mGBA headers
  (`A:\Programs\supershuckie\mgba-rs\mgba\include`, or `BATTLESIM_MGBA_SRC`) and linked with the
  `libmgba.a` Super Shuckie builds (`A:\Programs\supershuckie\build\mgba`, or
  `BATTLESIM_MGBA_LIB`), so both tools always run the same mGBA.
- melonDS: Super Shuckie's `melonds-rs` crate by path with its `link-cores` feature, which links
  the `libcore.a`/`libteakra.a` in `A:\Programs\supershuckie\build\melonDS` (or
  `SUPERSHUCKIE_BUILD_DIR`) and the C++ runtime. Super Shuckie's replay reader
  (`supershuckie-replay-recorder`) is used by path the same way.

## Layout

```
crates/
  emu/       the machines: SameBoy (gb.rs: state, frames, input, memory views, breakpoints, RNG
             override), mGBA (gba.rs and shim/gba_shim.c: state, frames, input, memory,
             code hooks) and melonDS (nds.rs: state, frames, buttons and touch, memory), behind
             one Machine trait
  gen1/      Red/Blue/Yellow: .sym lookups, ROM tables, battle state, menu detection, damage
             calculator, fixture builder
  crystal/   Crystal: the same
  gen3/      Emerald/FireRed: symbol list, ROM tables, Pokémon data, battle state, menus (the
             battle controllers), damage calculator, fixture builder
  gen4/      Platinum/HeartGold/SoulSilver: the DS ROM's file system (NARC, overlays, backward LZ), message
             banks, overlay-aware symbol list, ROM tables, Pokémon data, battle state, damage
             calculator, fixture builder
  strategy/  .strat parser, syntax tree, printer, validator, executor (no emulator dependency)
  sim/       the Backend trait and one backend per generation, battle driver, opening/snapshot,
             parallel runner, statistics, calibration, Super Shuckie replays
  cli/       battlesim
  gui/       battlesim-gui (egui)
syms/        the symbols of the shipped ROMs, elf_syms.py (GBA) and nds_syms.py (DS, from the
             build's xMAP, with each symbol's overlay)
strategies/  the three examples from the brief
issues/      issues reported from the app (F12), and Claude's fix notes
.claude/skills/issues/  the /issues skill that works through them
tests/fixtures/  states built from your save (git-ignored; see its README)
```

## Limits and notes

- Trainer battles only, single battles only, one Pokémon of yours doing the fighting: the run ends
  as a loss the moment your active Pokémon faints (HM slaves in the party are never sent out).
  Generation 3 refuses double battles (a `fixture` against a double-battle trainer starts it as a
  single battle). When the last enemy faints, Generation 3 waits for the game's verdict: the same
  attack can still knock you out (recoil, Explosion, Destiny Bond), and the game counts that as a
  defeat. On the Game Boy, double KOs are left to the game's own verdict.
- Learn-move prompts are declined, and any other yes/no box is answered No.
- `turn` counts turns where you chose a move; turns the game plays for you (recharging, Rollout,
  Outrage) do not count. The turn log marks them as forced.
- `foe.used(Move)` is reset when that enemy mon leaves the field.
- The turn counters are the patches' battle-turn statistics (`wBattleTurnCounter` in Crystal,
  `wStatsBattleTurns` in Generation 1) and, in Generation 3, the game's own `battleTurnCounter`;
  vanilla Game Boy ROMs would need those symbols replaced.
- The stp Game Boy Advance builds store Pokémon data unencrypted and in a fixed order; the tool
  reads which way a build does it from its code (`DecryptBoxMon`, `GetSubstruct`), so retail-style
  builds work too.
- Generation 4: menus are answered on the touch screen. Double and tag battles are refused. After
  a knockout the trainer's AI picks the replacement, so `inspect` lists only the lead as certain.
  `fixture --trainer` starts the battle the way a trainer who spots you does: for one frame the
  game's trainer-sight check is replaced by a short routine that sets the battle up through the
  game's own functions (`Encounter_NewVsTrainer`'s calls), so the trainer's party is the one the
  game builds; the original code is back before the state is saved. Platinum and HeartGold are
  the stp v6 builds; SoulSilver and Platinum also run as the original cartridges (encrypted
  Pokémon data; symbols from pret's builds, which match their code: SoulSilver in every file,
  Platinum revision 1 against your revision 0 in all but the GTS overlay). HeartGold's original
  cartridge has no matching build on this PC, and Diamond/Pearl are not set up (see
  `PLAN-gen4.md`).
- Generation 4 memory: a melonDS core takes about 220 MB, so a run on every core holds about 5 GB.
  The cores are kept and reused once a run ends (the GUI holds them until you switch to another
  game): melonDS leaks 32 MB for every core destroyed while more than four exist (its JIT code
  memory, allocated even with the JIT off, is freed with a call Windows refuses), which tore
  through 23 GB in a few minutes of the night's calibration sweep before pooling. Generation 4 strategy conditions include
  `stealth_rock`, `toxic_spikes`, `tailwind`, `lucky_chant`, `gravity`, `trick_room`,
  `heal_block`, `embargo`, `magnet_rise`, `aqua_ring`, `ingrain`, `taunted` and `weather == fog`.
- License: `safeboy`/SameBoy and melonDS are GPL-3.0 and mGBA is MPL-2.0, so this tool is
  GPL-3.0 if distributed.
