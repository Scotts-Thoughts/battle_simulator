# Battle Simulator

Plays one Pokémon trainer battle thousands of times **in the real game** with a fixed strategy,
and reports the chance the strategy wins (with a 95% confidence interval), where it loses, and
why. Built for solo-challenge planning against your patched builds:

| Game | ROM on this PC | Console, emulator |
|---|---|---|
| Pokémon Red, Blue | `1-Red v2.gbc`, `1-Blue v2.gbc` (older replays: `archives/1-Red v1.0.1.gb`, `archives/1-Blue v1.0.1.gb`) | Game Boy (run as Super Shuckie does: Game Boy Color, or Game Boy / Super Game Boy 2), SameBoy |
| Pokémon Yellow | `1-Yellow v1.0.1.gbc` | the same |
| Pokémon Crystal | `2-Crystal v2.2.1.gbc` | Game Boy Color, SameBoy |
| Pokémon Emerald, FireRed | `3-Emerald v1.6.0.gba`, `3-FireRed v1.6.0.gba` | Game Boy Advance, mGBA |
| Pokémon Platinum, HeartGold | `4-Platinum v6.nds`, `4-HeartGold v6.nds` (older replays: `2026 desktop backups/HeartGold-2026 v5.nds`) | Nintendo DS, melonDS |
| Pokémon Crystal, Emerald, FireRed, SoulSilver, Platinum (original cartridges) | `originals/2-Crystal.gbc`, `originals/3-Emerald.gba`, `originals/3-FireRed.gba`, `originals/4-SoulSilver.nds`, `originals/4-Platinum.nds` | the same; symbols from the pret decomps' builds |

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

**Which game, which ROM**: a save state records the ROM it was made on (the cartridge title and
global checksum SameBoy keeps, the ROM's CRC-32 in mGBA's header, the copy of the cartridge
header a DS keeps in RAM) and a replay keeps the ROM's hash, so the exact build is found by
itself among every ROM in your **ROM folders** (Settings → ROMs in the app; `--roms DIR` on the
command line, else the app's folders; this PC's `A:\Dropbox\stp-projects\programs\roms` until
any are set). `--game` is only needed where there is no state (`fixture`, `trainers`). A ROM's
symbols then come from (`crates/sim/src/roms.rs`):

1. **built in**: the stp releases and the original Crystal, Emerald, FireRed, Platinum and SoulSilver
   (`KNOWN_ROMS`, by SHA-1) — the ROM is all anyone needs;
2. **your hack**: a build added with *Add your own hack* in the app (`battlesim add-hack ROM
   FILE`): the `.sym` (Game Boy), `.elf` (Game Boy Advance) or linker map `main.nef.xMAP` /
   `main.elf.xMAP` (DS) of the same build, turned into a symbol list under
   `%APPDATA%\battlesim\hacks` and checked by loading the game with it;
3. **borrowed**: another build's symbols, when the ROM has the same code everywhere the simulator
   relies on it — the whole ROM banks of the hooked routines (Game Boy), the hooked functions
   with their literal pools (GBA), the ARM9 binary and the battle overlay (DS) — so the RAM
   layout that code names is the same too (`syms/fingerprints.txt`, `battlesim fingerprints`);
4. otherwise none, and the app says why. The original Red, Blue and Yellow are not supported yet:
   they have no battle turn counter (the stp builds' `wStatsBattleTurns`), which the driver reads.

`--rom` and `--sym` override all of this (see Commands).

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
| `battlesim inspect --state S` | What the tool sees: your Pokémon (moves, PP, battle stats, experience and how much is left to the next level, the moves it learns next), the trainer and their party. Run this first on a new state. |
| `battlesim check --state S --strategy F` | Validate a strategy against that battle without running it. |
| `battlesim run --state S --strategy F [--runs N] [--until-ci 1.0] [--threads T] [--seed X] [--mode authentic\|ideal] [--max-delay F] [--turbo] [--json out.json] [--csv out.csv] [--logs]` | Simulate and summarize. `--until-ci 1.0` stops once the 95% interval is within ±1 point (after at least 100 battles; `--runs` is then the cap). `--logs` keeps every turn of every battle in the JSON. `--turbo` is for the Game Boy games only. `--accurate-time` times the battles as played and prints the expected time to win (see *Expected time to win* below; `--reset-seconds R` gives the reset for a state saved in battle). `run`, `check`, `replay` and `calibrate` also take `--exp N`: your Pokémon's experience points (within its level). |
| `battlesim replay --state S --strategy F --seed X --index I [--watch] [--turn T] [--export-shuckie F.replay] [--export-video F.mp4]` | Re-run battle *I* exactly and print its turn log; `--watch` opens it in the viewer (playback starts at the first frame), `--turn T` fills in turn *T* so the viewer's Go jumps there. `--export-shuckie` writes it as a Super Shuckie replay file, `--export-video` as an MP4 (`--video-speed N`, `--video-turns A B`; see below). Same seed + index = same battle, bit for bit. |
| `battlesim run ...` / `--emulator` | `run` and `replay` play the battles on the native engine by default (every game here; parity mode), thousands of times faster than the emulator (see *The native engine* below). Battles it does not cover are played on the emulator, the same battles; the summary says how many. `--mode authentic\|ideal\|parity`, `--emulator` (authentic) or `--accurate-time` plays them on the emulator instead; `--native` asks for the native engine explicitly. |
| `battlesim native-check --state S --strategy F [--runs N] [--first I] [--threads T]` | Red, Blue, Yellow and Crystal (Generation 4 likewise): play each battle on the emulator (parity mode) and on the native engine from the same random stream, and report the first place any of them part: a `Random` call from a different routine, a byte of battle memory at the top of a turn, or the battle's record. |
| `battlesim calibrate --state S --strategy F --runs N [--mode M] [--compare-modes]` | Checks against the game: the damage calculator hit by hit, crit rates, the damage-roll distribution, the enemy AI's choices; with `--compare-modes`, authentic mode against itself with 2.5x longer waits (it must not change), or ideal against authentic. |
| `battlesim fixture --game G --out F [--sav S \| --base S] [--mon SPEC]... [--trainer T] [--badges] [--model cgb\|dmg\|sgb2]` | Make a test state without playing: continue a battery save (`--sav`), start from an overworld state (`--base`), or play a new game's intro; optionally replace the party (`Jigglypuff:78:Curse,Return,Rest,Attract:Leftovers[:HP[:STATUS]]`, STATUS `psn tox brn par frz slp`) and start a trainer battle. `--badge-count N` gives the first N badges and no others (Crystal, HeartGold, SoulSilver: 9-16 adds Kanto's). Trainers are named (`RED`, `ROXANNE`), or given as `CLASS:ID` (Game Boy) or by number (Game Boy Advance, Nintendo DS); an ambiguous name lists the candidates. `--model` picks the Game Boy for a new game. In Generation 4 the built Pokémon have 31 in every IV, no EVs and a neutral nature, and the game builds the trainer's party itself. |
| `battlesim trainers --game G [FILTER]` | Every trainer in the ROM with its party, for `fixture --trainer` (FILTER matches class or party). |
| `battlesim battles --replay R [--save DIR]` | Every trainer battle in a Super Shuckie replay, any game (trainer, name, major-battle category, when, party); `--save` also writes each battle's start state into DIR. |
| `battlesim route --state S --route R [--nth K] [--out F] [--runs N] [--threads T] [--seed X]` | Set a battle up from an XP router route (see *Routes from the XP router* below): finds the route's battle against this party (the *K*th with it), shows your Pokémon as the route has it there and what that changes, and prints the strategy written from the route's plan (`--out` saves it). `--runs` also runs it, with your Pokémon changed as the route has it. |
| `battlesim roms [--roms DIR]...` | Every ROM in the ROM folders, and where its symbols come from (built in, your hack, borrowed, or why none). |
| `battlesim add-hack ROM FILE [--name N]` | Add a build of your own hack: its ROM and, from the same build, the `.sym` (Game Boy), `.elf` (Game Boy Advance) or `main.nef.xMAP` / `main.elf.xMAP` (DS). The app's *Add your own hack* does the same. |
| `battlesim syms IN OUT` | The symbol list of a build: from a GBA `.elf` or a DS linker map (`.xMAP`), as `syms/elf_syms.py` and `syms/nds_syms.py` make it, without Python or readelf. |
| `battlesim fingerprints` | Remake `syms/fingerprints.txt` from the shipped ROMs in the ROM folders (after adding to `KNOWN_ROMS`; rebuild after). |
| `battlesim from-replay --replay R --trainer N [--nth K] --out S` | A save state at the start of the battle against trainer *N* as `battles` lists it (a number, or `CLASS:ID` on the Game Boy; the *K*th if you fought them more than once), exactly as you played up to it: your party, items and levels, the trainer's real party. Then `inspect`/`run` it like any state. |

`--rom`, `--sym` and `--boot-rom` override the ROM library (above) and Super Shuckie's
`cgb_boot_fast.bin`. Point `--sym` at the symbols of whatever build the ROM is: a `.sym` for the
Game Boy games, and for the others the list `battlesim syms` makes from the build's `.elf` or
`.xMAP`. Every
address and every table (moves, species, items, type chart, trainers) is looked up by name, and
a startup check refuses symbols that do not match the ROM. The shipped symbols are from the stp
decomp builds that reproduce the ROMs byte for byte, and pret's for the original Emerald
(pokeemerald c925b8482) and FireRed (pokefirered 037335f4c, `firered_rev1`) (`KNOWN_ROMS` in
`crates/sim/src/game.rs`). Labels pret has renamed are looked up under either name
(`wd730`/`wStatusFlags5`, `gBattleTerrain`/`gBattleEnvironment`).

## The GUI (`battlesim-gui`)

A test is built on six tabs along the top: 1 Load, 2 Configure, 3 Strategy, 4 Test, 5 Results
and 6 Save; the rail on the left holds saved Tests, the History of finished runs, the Queue, Issues
and Settings. All of it sits under one top bar that holds the battle (your Pokémon
vs the trainer, the state file) and the run controls: battle-count presets (100 / 1 000 / 5 000 /
until the 95% interval is within ±1 point), authentic or ideal RNG, a ⚙ menu for threads, seed,
turbo (Game Boy games) and custom counts, and **Run** (it turns into **Stop** while a run is
going, and a strip along the bottom shows the progress, live win rate, interval and speed). Run
saves the strategy first when it has a file, so the file on disk is always the one the results
belong to. The last state and strategy reopen on launch, with the replay whose battles were
listed, and run settings are remembered (`%APPDATA%\battlesim\gui.prefs`). The window opens where
it was last closed, at the same size (or maximized), kept on a monitor that's still connected
(`%APPDATA%\battlesim\window.ron`; a watch window keeps its own in `watch-window.ron`; delete the
file to get the default size back). Edits made to the strategy file in another editor are picked
up within a second; if there are unsaved edits in the app too, it asks which to keep. Any game's
state can be opened; the game is recognized from it.

1. **Load**: browse for a save state (it loads as soon as it is picked), a replay, a route, a
   strategy or a bundle, or drop any of them anywhere on the window; recent save states and
   strategies are one click. **Open route…** (under the replay) reads an XP router route; it
   reopens on the next launch (see *Routes from the XP router* below). ROM, symbols, boot ROM, opener and text speed are in Settings (blank = found
   automatically) and only matter for another build.
2. **Configure**: the battle on the left, your Pokémon on the right. The battle is the loaded
   save state's, or one picked from a replay's battles; under it the trainer's party, each with
   its picture and Speed (green when yours is higher, red when theirs is, amber for a tie).
   - **A replay's battles**: after **Load replay…** on 1 Load (or dropping a `.replay`; a Super
     Shuckie replay of any game), the app finds every trainer battle in it and makes a save state at the start of each, exactly as you played
     up to it (see *States from replays* below), listing them as they are made. Major battles
     have the router's colours (rival, gym leader, Elite Four, champion, post-game, boss, team
     admin; *Major* shows only those). Click a battle to load its state; one not made yet is made
     next. The states go under `%APPDATA%\battlesim\replays\` (**Open folder**), so the same
     replay opens again at once. The replay stays listed on the next launch, until it is closed
     (**×**).
   - **Your Pokémon**, with its picture and its stats as the battle has them, is editable: click
     any stat, IV, EV (DVs and stat experience in Generations 1 and 2), move, PP, the held item or the ability to change it. The level
     has − and + buttons (or type it); its experience is set to the least for that level. **Exp**
     beside it sets the exact experience points, within what the level allows, with how many are
     left to the next level; **1 short** puts it one point short, so the first knockout's
     experience levels it up (see *Levelling up mid-battle* below). Changing
     the level, an IV or an EV works the stats out again from the base stats, level and nature; a
     stat can also be typed as it is. Changed values show in the accent colour, and **Reset to the save state** undoes
     them. The change is written into the save state before the battle is prepared, so every test
     from this state (runs, the queue, the viewer, exported replays) uses it with no new save
     state, and the strategy is checked against the new moves. Changes are kept per save state
     between launches and go with a saved or queued test. The limits are the game's: Generation 1
     has no items or abilities, Generation 2 no abilities, and Generation 3 picks between the
     species' own two abilities (it stores which one); Generation 4 takes any ability. The nature
     (Generations 3 and 4) is picked from a list: it is written as a new personality value with
     that nature that keeps the gender, shininess and ability. Enter, or picking from a list, moves
     on to the next field: species, level, item, then the four moves, so a Pokémon can be set up
     from the keyboard alone (type, Enter, type, Enter, ...).
     **In the battle** lists the rest of your party as chips: click one to leave it out (an HM
     user, say) or put it back, and *party of 6* becomes *party of 1*. One left out has its HP set
     to 0 in every copy of the party the battle reads, so the battle cannot send it out: losing
     your Pokémon loses the battle. The Pokémon that leads stays in. It is kept with the other
     changes (per save state, in tests and variants), and survives the route's or the Router's
     Pokémon being put in.
3. **Strategy**: the `.strat` text with live validation on the left (Open / Save / Save as, or
   Ctrl+O / Ctrl+S); on the right one collapsible card per enemy Pokémon, with its picture and a
   one-line summary of its steps (a species the trainer has more than once gets a card per party
   slot, `#3:` in the text, so each one can be planned on its own). Every card has a button per
   move of yours, open or closed: each adds a step with that move (and the section, if there is
   none yet). Inside: steps (move + repeat rule from dropdowns), *When … use* rows ("when
   *condition* → use *move*") and *Count as lost when …* rows, with a condition builder (enemy move
   can KO me, stat stage, status, screens/volatile flags, enemy has used, weather, ...; parts
   joined by one-click *when / when not*, *and / and not / or / or not*). An *Every enemy* card at
   the top holds the rules for the whole battle. A "status is" condition starts from the move it
   uses: the enemy having no status for a move that gives one, any status of yours
   (`my.status == any`) for one that heals.
   A new strategy (**New from this battle**, **+ New**, **Reset to defaults**) is only
   `default: best`: every enemy gets the best attack, and each enemy's own card starts empty, so
   the first move clicked on one starts its section with that move. **Clear** empties the strategy
   instead, putting nothing in (not even the default). Both put the old one aside, with **Bring it
   back** above the strategy.
   **Presets** on each card saves that card's plan (steps, *When … use*, fallback, *Count as
   lost when …*) under a name, and puts a saved one on any card later, in this battle or another
   (replacing that card's plan). Those saved from the same species are listed first; one that
   uses a move your Pokémon doesn't have is shown in amber and says which. Kept in
   `%APPDATA%\battlesim\presets.json`.
   After a run, each card shows how many losses ended against that Pokémon. Click a problem
   with a line number to put the cursor on that line; sections for Pokémon the trainer does not
   have are listed with a one-click **Remove**. Both sides edit the same text; comments at the
   top of the file are kept.
4. **Test**: how many battles, RNG, seed, threads and turbo, with **Run** and **+ Queue**; under
   them, **Compare variants**, **Across levels**, **Across PP** (see *Variants* below) and **Test route** (see
   *Routes from the XP router*).
5. **Results**: the win rate and interval, counts, how long wins and losses last (frames, average
   and median, and the average at 4x speed), the **expected time to win** (with accurate time
   accounting on; see *Expected time to win* below), losses by enemy and by cause, HP left after wins and
   interrupt counts; **Level-ups**: each way your Pokémon levelled up (the level, the enemy whose
   knockout did it, the turn, the move learned and the one it replaced, or a move not learned), in
   how many battles and how many of those were won, with a watch button; the run list marks a run
   that levelled up (`Lv 26 +move` when it learned one) and its turn log shows the level-up; **Run again** (same seed, the strategy as it is now), **New seed**, **Export
   JSON…** and **Copy summary**; the **example replays** as one-click watch chips; the change
   against the previous run (and whether it is more than chance, by a two-proportion test at
   95%); and a filterable, sortable run list using the rest of the window. Click a run for its
   turn log, double-click (or **watch**) to replay it in the game window.
6. **Save**: the strategy (**Save**, **Save as…**), the test (named, kept under Tests, or put in
   the queue), Super Shuckie replays of runs (the example runs, the one picked on Results, or any
   run by number), the results (**Export JSON…**, **Copy summary**; every run is also kept under
   History), or all of it as one **bundle**: a `.battlesim` file (a zip) with the save state, the
   battle as the tool saw it, your Pokémon's changes, the strategy, the test settings and the
   results with the test they came from. **Open bundle…** on 1 Load (or dropping it on the window)
   brings the test back, the results under History and on Results.

### Variants

Every battle keeps its **variants**: named ways to fight it, each a strategy and changes to your
Pokémon. A battle is a save state, so each battle of a replay has its own (a rematch too), and so
does a save state loaded on its own. The variants show as chips across the top of 2 Configure and
3 Strategy, each with its latest win rate (`*` when it has changed since). The one being edited is
kept as it changes, and comes back when the battle is loaded again, from the replay's list (which
shows how many variants each battle has and the best win rate) or on the next launch. **+ New**
starts a fresh strategy, **Duplicate** copies the one being edited, double-click (or **⋯ →
Rename**) renames, **⋯ → Delete** deletes, and **⋯** also copies the variants of the same trainer
from another playthrough (strategies only; your Pokémon stays as this save state has it). Opening a
strategy file switches to the variant with its text, or adds it as a new one; opening a saved test
or a past result that is none of the variants edits it apart from them until **Save as a new
variant**. They are kept in `%APPDATA%\battlesim\variants\`, one file per save state, found again
by its contents if the file moves.

4 Test lists the variants grouped by how they were made, the newest group first: each range made from
a step's copy button (3 Strategy), copies made several at once, those from another playthrough, and
those made one at a time. Click a variant to tick it, a group's box to tick all of it, or **Only
these** to tick that group and nothing else. Variants just made from a step are the only ones ticked.
The pencil (or a right-click) renames a variant or a group in place: Enter keeps the name, Tab keeps
it and goes on to the next variant, Esc leaves it.

**Compare variants** on 4 Test runs the ticked variants on the same battles (the same seed, so run
*i* of each starts from the same random numbers), using the RNG, seed, threads and turbo of the run
settings. Either a set number of battles each (all of one variant's, then all of the next's), or
**until a clear winner**: rounds of battles, each longer than the last, stopping once the best is better than every other beyond chance, or at the
cap. "Beyond chance" is McNemar's test on the battles that went differently for the two (99% when
it looks after every round, 95% for a single look at a set number). The table lists each variant's
battles, win rate and interval, how it stands against the best, and what beats it most, with its
battles under History (**Results** opens them). Esc stops; the battles so far are kept and
compared. Each variant keeps the turn logs of its first 10,000 battles; any battle can still be watched.

**Across levels** on 4 Test runs the variant being edited with your Pokémon at each level from the
lowest to the highest you set (five either side of its own to start). Each level's stats are worked
out again from its IVs, EVs and nature (DVs and stat experience in Generations 1 and 2); moves,
item and the rest stay as 2 Configure has them. Every level plays the same battles (the same seed),
a set number at each, using the run settings. The table lists each level's stats, battles, win
rate and interval, and what beats it most, and the line above it the win rate at the lowest and
highest level, the best level, and from which level on the rest are within chance of the best.
Each level's battles are kept under History, with the turn logs of the first 1,000 at each (so
saving stays quick); any battle can still be watched.

**Across PP** does the same with one move's starting PP: pick the move and the lowest and highest PP
(none to its full PP to start; up to what three PP Ups give), and the variant being edited plays the
same battles with the move starting at each. The other moves keep the PP 2 Configure gives them.
Struggle comes only once every move is out of PP, so for a Pokémon that is to use it, set the others
to 0 there; the card says which still have some. The table adds **Struggled**, the share of battles
that came to Struggle. Its graphic picks out the first PP to reach the target win rate or, when
fewer PP win more, the most PP that still does.

### The rail and shortcuts

**History** (on the rail) lists every run of the session under *This session*, each with the
sections that changed since the run before and the difference it made, then every finished run
kept on disk, to open again. **Issues**: every reported issue (below), with what was fixed and the
buttons to close it.

Shortcuts: Ctrl+Enter or F5 runs, Esc stops a run or a comparison (or closes the viewer), Ctrl+S saves the
strategy, Ctrl+O opens one, Ctrl+Shift+O opens a save state, Ctrl+1 to Ctrl+6 switch tabs, Ctrl+I
opens Issues, F12 reports an issue.

### Disk space

Every finished run is kept under `%APPDATA%\battlesim\results`: its numbers (2 KB) and its battles,
which with every turn log can be 1.5 GB for 100,000 of them. **Settings → Disk space** shows what past
runs take and sets how much to keep: a limit (10 GB to start, or none), and whether going over it only
warns (a strip along the bottom of every screen, the default) or clears the oldest runs without asking. **Turn logs
saved with each run** picks how many of a run's battles keep theirs on disk (the first 10,000 to
start); every battle's outcome is kept either way. **Clear runs** clears those older than a month or a week, or all. Clearing
deletes a run's battles for good and keeps its win rate, strategy and settings under History, where
**Open** then loads its test to run again; tick **Remove them from History too** to delete runs
altogether. Anything chosen by hand asks first, with how much it frees. Save states made from
replays are counted apart and never cleared, since past runs and tests play from them.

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
**Fix applied**. On the Issues screen (Ctrl+I; the rail shows how many are waiting), check each
fix and press **Resolved**, or **Still broken** with a note to send it back to Open; resolved
issues can be **Reopen**ed. The skill is `.claude/skills/issues/SKILL.md`.

### Example replays

Every run (CLI and GUI) picks a few battles worth watching: one loss to each enemy Pokémon (the
most common way to lose to it), one loss to a critical hit, a typical win (HP left closest
to the median), and one loss and one win where your Pokémon picked up a status during the battle
(the most common status; its turn is the one the status shows up, and says how many losses or
wins had one). When they happen it also picks one loss **out of attacks** (no damaging move had PP
left, and your Pokémon was knocked out before it ever got to use Struggle; its turn is the first
turn without an attack) and one loss and one win **using Struggle** (every move out of PP, so the
game chose Struggle; its turn is the first Struggle). The crit-on-an-earlier-turn and status picks need the turn logs: the GUI always
keeps them, the CLI only with `--logs`. The CLI prints them with a ready-to-paste `battlesim replay ... --watch --turn T`
command and puts them in `summary.examples` of the `--json` output; the GUI lists them above the
run list. **Watch** plays each one from its first frame, with the turn that matters filled in
next to Go so one click jumps there.

### The viewer

Runs keep only their results, so watching one plays it again: one thread simulates it (about
1 400 frames a second on one core, with a save state taken every two seconds of game time) while
the viewer plays those frames back as they come, so playback starts at once; a line under the
picture says how far the regeneration has got, and jumping ahead of it waits for it. Playback
pauses only when it catches up with the regeneration, and goes on by itself; the battle becoming
complete does not move it. Controls:
play/pause, step a frame or a turn in either direction, a frame slider, a turn box, and clicking a
row of the turn log jumps there. Speeds are 1x–16x or max; it starts at 4x. Keys: Space plays/pauses, Left/Right step a frame (Shift: 10),
Up/Down a turn, Home/End jump to the ends, Esc closes. The picture is three times the console's
resolution (480x432 Game Boy, 720x480 Game Boy Advance). A battle plays on past the final
knockout until the fainted Pokémon has slid off the screen: the last enemy one when the battle is
won, yours when it is lost (the run itself, and its frame count, end at the knockout; a loss to a
`lose when` rule stops there). The exported replay below does the same.

**Export video…** (here, and on every run in the Results) writes the battle as an MP4, at 1x, 2x or
4x, all of it or some turns. It works for every game and RNG mode, native engine battles included:
the battle is played again as it is for watching, and its frames go to ffmpeg, which must be
installed (`winget install Gyan.FFmpeg`). Game Boy and Game Boy Advance videos are 1080 lines tall,
Nintendo DS ones 512x768 (both screens at 2x). There is no sound.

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

## Routes from the XP router (`route`)

A route from the XP router (`A:\pkmn_yellow_xp_router`; its routes are in the router's data folder,
`saved_routes`) is read by the router's own engine, linked in, so your Pokémon at each trainer
battle is exactly what the router shows for it: species, level, experience, moves, DVs or IVs,
stat experience or EVs, held item and ability (any game the router knows, custom gens included).
With it comes what a strategy can use of the router's plan for each enemy Pokémon: how many times
each setup move is used against it (the stat stage setup, and the older routes' setup before the
fight), and the highlighted moves in their order (routes saved with move highlights).

Open the replay of the run first (its battles give the save states), then the route.

- **2 Configure** shows the route's battle for the loaded one (the replay's battles are matched to
  the route's in order, so a battle fought again is the same one; a save state on its own is
  matched by the trainer's party, and a party at other levels is marked), your Pokémon and the plan
  as the route has them. **Set from route** puts both into a variant named "Route" (made if there
  is none; the others are kept): your Pokémon changed as the route has it (see *Changing your
  Pokémon*), and a strategy with a section per enemy Pokémon: its setup moves (`Move xN`), then its
  highlighted moves in order, then `best`, the best attack each turn (see *Strategy language*). A
  move the route has that your Pokémon does not know here is left out, with a note. **Pokémon
  only** changes just your Pokémon, in the variant being edited.
- **Test route** on 4 Test runs every battle of the replay that is in the route (**Test all
  battles**), or only the major ones (**Test major battles**: rivals, gym leaders, the Elite Four,
  champions, bosses and admins), each a set number of times, with your Pokémon as the route has it
  there. Each battle runs its current variant's strategy; one with no variants gets the strategy
  Set from route would write. A battle fought more than once runs once (its last attempt). The
  table lists each battle with its strategy, win rate and interval and what beats it most, and the
  line above it how many were won at least 95% of the time and the hardest ones; each battle's runs
  are kept under History (**Results** opens them). The last test is kept between launches.

What a route does not say stays as the save state has it: the nature (it comes from the
personality value), the form, and the PP left (a move is given its full PP with the route's PP
Ups). A different species (the route's Pokémon evolved at another time) is refused.

### Sent from the running router

While the app is open, the router shows **Send to Battle Simulator** on an event's Pre-Event State.
It puts the Pokémon shown there (species, level, experience, DVs or IVs, stat experience or EVs,
nature, ability, held item, moves and the PP left) on **2 Configure**, in the loaded battle and the
variant being edited, as if typed in. With no battle loaded, or one from another generation, it waits
on 2 Configure and goes into the next battle that fits. It needs no route or replay open here.

The router finds the app at `http://127.0.0.1:30162` (`crates/gui/src/router_link.rs`): `GET /status`,
and `POST /pokemon` with the JSON of `crates/route/src/sent.rs`. Only programs on this PC can use it,
not web pages. With two copies of the app open, the first has the port.

## Changing your Pokémon (`sim::edit`)

The change goes where the game copies your Pokémon's battle data from: the party (in Generation
4 also the battle's own copy of it and the battle's setup data). From a state saved in the
overworld, or at the start of a battle as *Load replay* and `from-replay` make them, the game then
builds the battle from the changed Pokémon itself: badge boosts, abilities that act on entry
(Intimidate, Drought) and all. Generation 4 builds the battle data as the battle starts, so there
it is changed too, before the intro plays. A state saved after your Pokémon was sent out (at a
menu, or at turn 1) already has its battle data: it is changed directly, as the game would have
built it, and the Battle tab notes that an ability that acts on entry did not act. Only the
Pokémon the battle sends out first (the first able to fight) is changed.

**Another species.** *Species* at the top of Your Pokémon swaps it for any other (`write_lead_species`):
the same Pokémon (level, IVs, EVs, held item, friendship, trainer and personality, so the nature
too) as the new species, named after it, with the least experience its level takes, its first
ability and its latest four level-up moves at that level; then everything above changes it
further. This needs the battle to build your Pokémon from the party after the change: a state
saved in the overworld facing the trainer, one from *Load replay* or `from-replay`, or one from
*New battle*. A state saved after the send-out is refused with a note.

## New battle (no save state)

**New battle** on 1 Load sets up any Pokémon against any trainer with no save state of yours
(`sim::new_battle`): pick a ROM from the library, a trainer (the major battles first, in the
router's colours; *all trainers* or a search shows the rest), your Pokémon, its level and how many
badges (the first ones, in order; Crystal and HeartGold/SoulSilver count Kanto's after the
region's eight). The game then sets the battle up itself, so the trainer's party, AI and items and
the badge boosts are the ROM's: a new game is played to the overworld once per ROM (kept under
`%APPDATA%\battlesim\new-game\`), your Pokémon goes in the party, the badges are set and the
battle with the trainer starts (`fixture`). The state goes under `%APPDATA%\battlesim\battles\`
and loads like any other: runs use the native engine, and 2 Configure changes your Pokémon further.
Your bag is the new game's (empty), so a strategy that uses items needs a state from your run.
Double battles are not listed.

## States from replays

A Super Shuckie replay holds a save state every couple of seconds (keyframes) and every input.
The keyframes show where each trainer battle is; playing the recorded inputs from the keyframe
before a battle up to the battle's first frame gives a state there (`sim::from_replay`). The
battle is told from the game's own variables: `wCurOpponent`/`wTrainerNo` (Red, Blue, Yellow),
`wOtherTrainerClass`/`wOtherTrainerID` (Crystal), `gTrainerBattleOpponent_A` (Emerald, FireRed),
the battle's setup data (Platinum, HeartGold). Its first frame comes before your Pokémon is sent
out, which is what lets a change to your Pokémon act as if it had always been there. Major
battles are told from the trainer's class and name as the ROM has them (leaders, the Elite Four,
champions, the rivals including the stp Platinum's Cedric, team bosses and admins, Red) and
coloured as the router colours them.

## Strategy language

One section per enemy Pokémon; steps run in order.

```
# Nidorina vs Red
lose when my.hp% < 25
when in_ko_range(any, crit) and my.pp(Rest) > 0: Rest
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
Venusaur:
  Return
  lose when foe.used(Sunny Day)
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
| `best` | In place of a move, anywhere one goes (steps, `when` lines, `fallback:`): the best attack this turn, worked out from the battle as it stands (see *The best attack* below). `Curse x2, best`. In the app: "+ best" on each card, and "best" in every move list. |
| `Move xN` | Use N times (counted when chosen, so a fully paralyzed turn still counts; use `to +N` when the stage is what matters). |
| `Move until <condition>` | Repeat until the condition holds; skipped if it already does. |
| `Move until KO` | Explicit form of the last-step rule. |
| `Move to +N` / `Move to atk +N` | Until my stage of that stat is at least N. The stat is inferred for stat-raising moves (Curse, Belly Drum and Defense Curl included). In Generations 1–2 the game stops raising a stat once it reaches 999, so a stat at 999 counts as +6 and the step moves on (and one at 1 counts as −6); Generation 3 on has no such limit. |
| `Move to foe.acc -N` / `Move to -N` | Until the enemy's stage of that stat is −N or lower: `Mud-Slap to foe.acc -6`. Without a stat, the one the move lowers (Growl, Scary Face, Mud-Slap, Aurora Beam...). Any stage below 0 means "that low or lower", any other "that high or higher", for either side (`to atk -1`, `to foe.atk +2`). An enemy whose stat can't be lowered (Mist, Clear Body, Keen Eye) never gets there, so the step goes on. In the form: "until stat stage", then "my" or "enemy's". |
| `Move / Move ...` | Moves used in turn, with any of the forms above: `Curse / Protect until foe.pp(Sunny Day) == 0 and weather == none` is Curse, Protect, Curse, Protect, ... A round is one use of each, so a plain step is one round and `xN` is N rounds. A move that cannot be used (no PP, disabled) is skipped and the turn goes on with the next one. Interrupts do not move it on. In the form: "+ in turn with". Not with `retrap`. |
| `Mimic(Move)` | Generation 1: Mimic, picking that enemy move in the game's *WHICH TECHNIQUE?* menu (`Mimic(Leer)`, `Mimic(Body Slam)`). Takes the forms above and works in `when` and `fallback:` lines. Only usable while the enemy out knows the move. A plain `Mimic` copies the enemy's first move. In the form: "copying". |
| `<step> retrap` | For Wrap, Bind, Fire Spin, Clamp, Whirlpool, Sand Tomb and Magma Storm (`Wrap retrap`, `Fire Spin x2 retrap`): once the step is done, use the move again whenever the enemy mon it held gets free (`not foe.bound`). Like an interrupt, the step list waits. Only after the move was used on that enemy mon, so a new one is not trapped on sight. In the form: "reuse when the trap wears off". |

After the last step is used up, its move keeps being used, with one exception: when an enemy's
own section ends on a step that finishes (`Withdraw x4`, `Curse until foe.confused`, `Curse to +6`)
and there is a `default:` section, that enemy goes on to the `default:` section's steps, from the
first. So `Clefairy: Withdraw x4` with `default: Aurora Beam until KO` is four Withdraws, then
Aurora Beam. (Only the steps carry over; the `default:` section's interrupts still cover only
enemies without a section of their own.) A plain last `Move` never finishes, so it is kept until
the KO.

**Interrupts.** `when <condition>: Move` lines go after the steps (before them works too). Every turn they are checked
top to bottom; the first true one is used and the step list stays where it was. (In the app:
the *When … use* rows, "when *condition* → use *move*".) Write `off when <condition>: Move` to turn
one off without deleting it: it is kept but never used, and not checked for mistakes. (In the app:
untick the box at the left of the row; it dims, and ticking it turns it back on.)

In the app, the order is the row order: the ▲ / ▼ buttons on a row move it up (checked sooner) or
down, and the duplicate button puts a copy just below it. Drag a row by the dots at its left to
put it elsewhere in the list (a line shows where it goes) or onto another Pokémon's card or the
*Every enemy* card (dropped on a closed card, or outside its list, it goes last). Hold **Alt** as
you let go to copy it instead of moving it. A card with no section yet takes nothing; add a step
to it first. A condition naming an enemy move (`in_ko_range(Body Slam)`) may not suit the other
Pokémon, and validation then says so.

`when` lines before the first section apply to every enemy, whichever is out, including ones with
their own section (a `default:` section's interrupts, by contrast, only cover enemies without
one). Each turn the enemy's own section's interrupts are checked first, then these, then the
steps. (In the app: the *When … use* rows on the *Every enemy* card.)

**Counting a battle as lost.** `lose when <condition>` in a section ends the battle as a loss the
moment the condition holds while that enemy is out; before the first section, whichever enemy is
out. For battles that are as good as lost once something happens (the enemy sets up Sunny Day,
your HP falls under half, you are paralyzed, you flinch, your Sp. Def drops to −2): the run stops
there, so the time spent losing doesn't inflate the loss lengths. The rules are checked every
frame, not only at turns, and an enemy's move counts as used as soon as the game records it as its
last move. Such losses are grouped under *counted as lost: <rule>* in the report, in the
`gave_up` field of the JSON, and in the `lost_when` column of the CSV. (In the app: *Count as lost
when …* on each card, and on the *Every enemy* card for the whole battle.)

**Mimic.** If your Pokémon knows Mimic, every move an enemy in the battle knows counts as one of
yours: it can be a step, an interrupt or a fallback, and `my.pp(Leer)`, `can_ko(Leer)` and the like
work with it. It becomes usable once Mimic has copied it into Mimic's slot (it keeps Mimic's PP and
stays until you switch out). Until then it is skipped like a move with no PP. Mimic is counted as used
when chosen, even if it misses. To retry until it works, write
`Mimic(Leer) until my.pp(Leer) > 0, Leer x2, Pound`. In Generation 2 on, Mimic copies the enemy's
last move and there is nothing to pick, so `Mimic(Move)` is an error there. Use
`when foe.last_move == Leer: Mimic`.

Once Mimic has copied a move, conditions can follow it for the rest of the battle, against every
enemy after: `mimicked(Leer)` holds while Mimic's slot holds Leer, `mimicked` alone while it holds any
copied move, and `knows(Leer)` while Leer is one of your moves right now, copied or not. So
`when mimicked(Leer) and foe.def > -2: Leer` keeps lowering each enemy's Defense with the copied
Leer, and `when not mimicked and foe.last_move == Leer: Mimic` copies Leer once in Generation 2 on.
(In the app: *Mimic has copied* and *I know move*.)

**The best attack** (`best`). Each turn, every usable move of yours is weighed with the damage
calculator, roll by roll, on the battle as it stands (stat stages, screens, weather, items,
abilities), with its chance to connect (accuracy and the accuracy and evasion stages; Swift and the
like never miss; Thunder in rain), its priority, and what it costs:

1. When the enemy can knock you out this turn (any of its moves, its highest roll), the move most
   likely to knock it out first: its chance to KO this turn (connecting and rolling enough), in
   full when it moves first (higher priority, or the same priority and faster; half on a speed
   tie), at half when it moves second.
2. Otherwise, or when no move can KO this turn, the move that knocks the enemy out in the fewest
   turns on average: worked out exactly over the damage rolls, the number of hits of a multi-hit
   move and the miss chance, choosing the best move again after every hit, and counting the turn a
   two-turn move charges (Solar Beam outside sun, Fly, Dig, Sky Attack, ...) and the turn after a
   hit that leaves the enemy standing spent recharging (Hyper Beam and the like).
3. Ties go to the higher chance to KO this turn, then the surer move, the higher priority, the
   more damage a turn, the more PP left, the earlier slot.

Never picked: Explosion and Self-Destruct (your Pokémon fainting loses the run), Focus Punch, Fake
Out and Last Resort, Dream Eater on an enemy that is awake, Snore while awake, a move whose recoil
could knock you out (unless every attack would), and moves the calculator cannot predict (Counter,
Bide, Psywave in Generation 1, ...). Critical hits are not counted (every move alike). With no
attack usable, `best` is skipped like a move with no PP.

**Unusable moves.** If the planned move has no PP or is disabled (or, in Generation 3, the game
would refuse it: Taunt, Torment, Encore, Imprison, a Choice Band lock), the next usable step's
move is used for that turn, then `fallback: Move` if the section has one, then the best attack
(`best`), then any usable move.
The run records it, and the report counts such runs. With no move usable at all the game uses
Struggle; the turn log shows Struggle for those turns. A run also records the turn your Pokémon
first had no damaging move with PP left and the turn it first used Struggle: the run list marks a
loss **out of attacks** (lost before getting to Struggle) and a win or loss using **Struggle**, the
report counts both, and each has an example replay.

**Levelling up mid-battle.** Knocking out an enemy can level your Pokémon up (set its experience
on 2 Configure, or with `--exp`; **1 short** makes the first knockout do it). Every run records each
level-up: the level, the enemy whose knockout did it and the turn, and the moves learned. A move
that goes into an empty slot is learned as the game does it. A move offered with every slot full
is learned only if a line before the first section says so:

```
learn Thunderbolt over Tail Whip      # forget the slot holding Tail Whip
learn Thunderbolt in slot 2           # forget slot 2, whatever it holds
don't learn Light Screen              # the same as no line: decline it
```

The simulator answers the game's "Delete an older move to make room?" and picks the move in its
"Which move should be forgotten?" list. Once learned, the move is one of yours for the rest of the
battle: steps, interrupts, fallbacks and conditions can name it (`Zubat: Thunderbolt`,
`when my.pp(Thunderbolt) > 0: Thunderbolt`), and until it is learned it is skipped like a move
with no PP. Naming a move your Pokémon learns later without a `learn` line is an error that says
the level it comes at. An HM cannot be forgotten: the game refuses, and the move is not learned
(the report says "did not learn"). `my.level` reads the level as it is. (In the app: the
**Level-up moves** card at the top of 3 Strategy lists the moves your Pokémon learns from its level
now, each with "don't learn", "learn it over *move*" or "learn it in slot *N*"; a learned move gets
a button on every card.) Choosing the move to forget works in Red, Blue, Yellow and Crystal; in
Emerald, FireRed, Platinum and HeartGold/SoulSilver the game shows the summary screen for it, which
the simulator does not drive yet, so there a move offered with every slot full is not learned
(`don't learn` is the only `learn` line accepted) and a move going into an empty slot is.

**Conditions** (combine with `and`, `or`, `not`, parentheses; compare with `< <= == != >= >`):

| Expression | Meaning |
|---|---|
| `my.hp`, `my.hp%`, `foe.hp%`, `my.max_hp`, `foe.level` | HP (percent rounds down), level |
| `my.status == par`, `foe.status == slp`; shorthand `paralyzed`, `asleep`, `poisoned`, `burned`, `frozen` (mine) or `foe.paralyzed` | Status: `par slp psn brn frz none`, and `any` for any of the five (what Rest cures) |
| `my.atk`, `my.def`, `my.spe`, `my.spa`, `my.spd`, `my.acc`, `my.eva`, `foe.*` | Stat stage, −6 to +6 (`my.atk < +2`). In Generation 1, `spa` and `spd` both read the Special stage. In Generations 1–2 a stat that has reached 999 reads +6 (and one at 1 reads −6), since the game won't move it any further: `my.atk == +6` holds once Attack is at 999. |
| `my.reflect`, `foe.light_screen`, `my.safeguard`, `foe.spikes` | Screens |
| `foe.confused`, `foe.attracted`, `my.cursed`, `my.encored`, `my.disabled`, `foe.seeded`, `foe.substitute`, `my.toxic`, `my.recharging`, `foe.identified`, `my.protected`, `my.trapped`, `foe.bound`, ... | Volatile conditions (`bound`: held by Wrap, Bind, Fire Spin and the like, not Mean Look) |
| `foe.charging`, `foe.semi_invulnerable` | `charging`: spent this turn charging a two-turn move (Solar Beam, Razor Wind, Skull Bash, Sky Attack, Fly, Dig, Dive, Bounce, Shadow Force) and lets it loose next turn, so `when foe.charging: Protect` blocks it. `semi_invulnerable`: up in the air, underground or underwater (Fly, Bounce, Dig, Dive) or vanished (Shadow Force) |
| `weather == rain` (`sun`, `sand`, `hail`, `none`) | Weather (Generation 1 has none; hail is Generation 3) |
| `weather_turns == 1` | Turns of weather left, counting the turn being chosen: at 1 the weather ends after this turn. 0 with no weather; 255 for weather that never runs out (Drought, Drizzle, Sand Stream, Snow Warning, overworld weather, fog) |
| `my.pp(Return) > 0` | PP left |
| `foe.pp(Sunny Day) == 0` | PP the enemy mon has left in that move (Generation 2 on; Generation 1 never uses up the enemy's PP, so it is an error there) |
| `foe.used(Charm)` | The enemy mon used it since it came in |
| `foe.last_move == Charm` (`"Body Slam"` with quotes for spaces) | Last move used |
| `turn`, `turns_here`, `foes_left` | Turns you chose a move in this battle / against this mon; enemy mons left, the one out included (`foes_left > 1`: the one out is not their last) |
| `foe.is(Pidgeot)` / `foe.is(#3)` | The enemy mon out now is that species / party slot |
| `alive(Pidgeot)` / `fainted(Pidgeot)` (`#3` works too) | That enemy mon still has HP left, out or waiting (for a species the trainer has twice, either one) / has fainted (= `not alive(...)`) |
| `foe.just_in` | The enemy mon out has just come in, sent out or dragged out by Roar/Whirlwind: this is the first move chosen against it |
| `mimicked(Leer)` / `mimicked` | My Mimic has copied that move (any move): it sits in Mimic's slot for the rest of the battle |
| `knows(Leer)` | Leer is one of my moves right now, a move Mimic copied included |
| `in_ko_range(Body Slam)` | The enemy's Body Slam can KO me right now (its highest non-crit roll ≥ my HP) |
| `in_ko_range(Body Slam, crit)` | The same, counting a critical hit |
| `in_ko_range(any)` | Any of the enemy mon's moves (all four, revealed or not) |
| `can_ko(Return)` / `always_kos(Return)` | My move can KO (highest roll) / always KOs (lowest roll); add `, crit` to count a crit |
| `outspeeds` / `foe.outspeeds` | I (the enemy) move first if both sides use moves of the same priority, by the game's own turn-order rule as things stand: Generations 1–2 compare the battle Speed in RAM (stage and paralysis already applied); Generation 3 adds Swift Swim/Chlorophyll, the third badge's boost (yours only) and Macho Brace; Generation 4 adds Simple, Choice Scarf, Iron Ball, Macho Brace and the Power items, Quick Powder, Quick Feet, Slow Start, Unburden, Tailwind, Custap Berry, Lagging Tail/Full Incense, Stall and Trick Room. A speed tie, which the game settles at random, counts for neither side (`not foe.outspeeds` means faster or tied). Quick Claw's random chance is not counted, and neither is the move's priority (Quick Attack, Counter, ...) |
| `can_ko(Return, 50%)` | My move KOs with at least a 50% chance: the share of its damage rolls that KO (for a multi-hit move, also over the number of hits: 2–5 hits come 3/8, 3/8, 1/8, 1/8). It assumes the move hits; `, crit` works as above |

For example, to phaze with Roar only while it can work, until the enemy's Pidgeot is out
(before the first section, so it applies whichever enemy is out):

```
when foes_left > 1 and alive(Pidgeot) and not foe.is(Pidgeot): Roar
```

Validation runs before anything simulates: every move must exist and be yours (or, in
`in_ko_range` / `foe.used`, one that enemy actually knows), every section must name a mon the
trainer has, every enemy mon must be covered, and the damage conditions only accept moves the
calculator supports (see below). Errors give line numbers.

## Expected time to win (accurate time accounting)

How long a fight takes to win with a strategy, counting every attempt: the lost battles, a reset
after each, and the battle that wins. **Accurate time accounting** in the run settings (the ⚙
menu, 4 Test, Settings; `--accurate-time` on the command line) turns it on, and Results then shows
the expected time with how many attempts that is on average, and the time within which it is won
half the time and nine times in ten.

With it on, each battle is timed as it is played:

- the game's own text speed and animations (the save's options; *Instant text* is off), and no
  turbo;
- a win goes on until "*player* defeated *trainer*!" ("*trainer* was defeated!" in Crystal) has
  printed in full;
- a loss ends where you would reset: when your Pokémon has fainted (its picture has left the
  screen), or at once when one of the strategy's *Count as lost when* rules holds.

It is slower to simulate: the battles are longer, and the text is printed as the game prints it.

The **reset** is measured once per battle, in the game, from a save state made in the overworld
facing the trainer: the game is saved there from the start menu (the entry that saves is found by
trying each one, so the menu's layout does not matter), the console is reset as Super Shuckie
resets it (the boot animation included), the title screen and CONTINUE are pressed through, the
trainer is talked to and the battle's opening is played to its first turn. Results shows the parts
(power on to CONTINUE, then talking to the trainer to the first turn) and keeps the measurement
by the save state's contents (`%APPDATA%\battlesim\reset-times.json`); **measure again** repeats
it. A save state made in a battle (every battle from a replay) has no overworld to save in, so the
reset is typed in instead: seconds from power on to the battle's first turn, as you time it. A
typed time also replaces a measured one (**use measured** goes back).

The expected time is

    opening + (1 − p) / p × (loss + reset) + win

with *p* the win rate, *win* and *loss* the average won and lost battle, and *opening* the first
attempt's (the state to the first turn). Everything measured in frames is turned into time at 4x
speed (Game Boy and Game Boy Advance 59.73 frames a second, DS 59.83); a typed reset is taken as
it is. Measured: Crystal's Red from the fixture state 5.5 s at 4x (power on to CONTINUE 1.8 s,
talking to Red to the first turn 3.7 s); a Red Youngster 6.8 s; an Emerald trainer 5.2 s;
HeartGold's Bugsy 8.3 s.

## Randomness

A save state is deterministic, so each battle needs fresh entropy. Two modes:

- **authentic** (default): the game as you play it. The game's RNG state is seeded once when the
  battle starts, and after that the only entropy is timing: a random 0–120 frame wait at every
  menu before anything is pressed. The game's `Random` is untouched. `--max-delay` changes the
  wait; results do not depend on it (below).
- **ideal**: every call of the game's `Random` gets fresh, independent host randomness: the
  textbook model.
- **parity** (Red, Blue, Yellow, Crystal; `--mode parity`, and what `--native` uses): ideal mode with another way in.
  Each call of `Random` returns the next value of a host stream seeded from (seed, battle), so the
  native engine, drawing from the same stream, plays the same battle roll for roll. Its odds are
  ideal mode's. In Generation 1 VBlank also calls `Random` every frame; that call is left alone,
  so only the battle's own calls take the stream and menu timing changes nothing. Elsewhere it is
  ideal mode (Generation 4: authentic, whose RNG is already a stream).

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

## The native engine (Crystal)

`crates/crystal_native` is Crystal's battle engine in Rust, ported routine by routine from the
stp-pokecrystal assembly (PLAN-native-gen2.md): the turn loop, every battle command and move
effect, the trainer AI's move scoring, items and switching, residual effects and held items, and
an enemy fainting (experience, level-ups, move learning, the next Pokémon coming in). It plays a
battle in the game's own memory layout, starting from the emulator's RAM at the top of turn 1, so
the parties, badge boosts and everything else the game set up come with it; tables are read from
the ROM. It does not draw, play sound or wait for frames.

- **How to use it:** the default, in the app (*native* beside *authentic* and *ideal* in the run
  settings; a saved choice of another engine is kept) and for `run` on the command line. Watching a battle uses the emulator in parity
  mode: the same battle, frame by frame.
- **Speed:** about 13,800 battles a second on one thread for Nidorino vs Red, about 50,000 on four
  (the emulator: 6 a second on all 24 cores).
- **Odds:** ideal mode's. The real game's damage roll leans high (see *Randomness*); fair dice do
  not. Nidorino vs Red: native 25.1% over 20,000 battles; ideal 25.2%; authentic 22.9–24.9%.
- **What it covers:** trainer battles on Crystal v2.2.1 and builds with the same battle code, and
  on the original cartridge (the stp builds' battle-code changes are read from the ROM: the AI
  seeing one Pokémon in your party, the turn counter, two extra growth rates). A
  battle that reaches something it does not cover (wild, link or Battle Tower battles, the
  player's Pokémon switching, disobedience, Berserk Gene, a forced switch, evolving) is played on
  the emulator in parity mode: the same battle, so results do not depend on which played it, and
  the summary lists why.
- **Checked against the game:** `native-check` compares a battle played both ways: every `Random`
  call's routine in order, the battle memory at the top of every turn (what only the screen,
  sound, menus and statistics use aside, and bytes that differ between two plays of the same
  battle with different menu timing), and the battle's record. On the three Red strategies, 80 of
  80 battles were the same; over every trainer in the game (`examples/native_sweep.rs`: a Nidoking
  a few levels above the trainer's best, `default: best`, 3 battles each), 1,641 of 1,644 before
  the last fixes, and the one left differs only in how the emulator's driver logged an HP drop.
  `cargo test --release -p sim --test native` checks a few.
- **Super Shuckie replays** (`replay --native --export-shuckie F.replay`, and the app's export):
  a native battle's random numbers cannot go in a replay, but its timing can. The export plays the
  battle in authentic mode from the start state (with its RNG bytes), trying seeds for turn 1's AI
  choice and then different waits before FIGHT and the move each turn, and keeps the first timing
  whose battle memory matches the parity battle's at every battle command, turn and menu. On the
  Game Boy, random numbers drawn close together are tied by the timer, so some turns cannot happen
  on the real game: then the replay is exact up to that turn and an authentic battle with the same
  strategy after it, and the command says which turns matched. A 3-turn Red battle took about
  3 minutes on 8 threads (turn 1 exact; turn 2's damage roll and added effect could not both be
  matched).

## The native engine (Red, Blue, Yellow)

`crates/gen1_native` is Generation 1's battle engine in Rust, ported routine by routine from pret
pokered and pokeyellow (PLAN-native-gen1-4.md, *Gen 1 results*): the turn loop, move execution,
damage, every move effect, the trainer AI's move choice and its items and switching (the class
routines are read from the ROM and interpreted), fainting, experience, level-ups, move learning
and the next Pokémon. Like Crystal's, it plays in the game's own memory from the emulator's RAM at
the top of turn 1, reads its tables from the ROM, and draws its random numbers from parity mode's
stream (Generation 1's VBlank `Random` call every frame is left out of the stream), so a native
battle is the emulator's parity battle of the same seed. One engine serves the stp builds (Red/Blue
v2 and v1.0.1, Yellow v2 and v1.0.1) and the cartridges; what differs (Yellow's engine changes,
Lorelei's Dewgong, Struggle's id in Yellow v2, the trainers' AI routines) is found from the ROM.

- **How to use it:** `run --native` (`native-check` to compare), or *native* in the app's run
  settings. Trainer battles; a battle that reaches something not covered (a
  traded Pokémon that may disobey, wild, link or Safari battles) is played on the emulator, the
  same battle.
- **Speed:** Jolteon against Lorelei (about 9 turns): 10,500 battles a second on one thread, 43,600
  on four; Brock (3 turns): 34,800 and 110,000 (the emulator: under 2 a second on four).
- **Odds:** ideal mode's: Jolteon L40 against Lorelei, native 59.4% (58.7–60.1) over 20,000
  battles, ideal mode 59.3% (57.6–61.1) over 3,000. Thunder: 69.53% natively, the accuracy byte's
  178/256.
- **Checked against the game:** every trainer in every build, three battles each with a Nidoking,
  with a random Pokémon and moves for each trainer, and with boundary-heavy random streams: 30,114 battles over Red/Blue v2, Red v1.0.1, Yellow v2 and
  v1.0.1 and the three cartridges, none different in the battle; only Mimic on your side was
  handed over then. Mimic on your side is now played natively too (the strategy's `Mimic(Leer)`
  picks in the *WHICH TECHNIQUE?* menu).
  `cargo test --release --workspace --test native_gen1` checks a few battles, Mimic and the Thunder test.

## The native engine (Platinum, HeartGold, SoulSilver)

`crates/gen4_native` is Generation 4's battle engine in Rust, a line-by-line port of the
pokeplatinum decompilation's battle server, battle library, battle script commands and trainer
AI (PLAN-native-gen1-4.md, *Gen 4 results*). Its state is the game's own `BattleContext`, byte for
byte, plus the battle's parties and the `BattleSystem` fields the battle reads, taken from the
emulator's snapshot at the top of turn 1; the move, sub- and effect scripts and the AI script are
read from the ROM and interpreted. Generation 4's battle has its own random number generator,
seeded once (the simulator seeds it, and Quick Claw's first rolls, per run) and moved only by the
battle, so a native battle is the very battle the emulator plays in authentic mode from the same
seed, draw for draw: the native engine's odds are authentic mode's, and a native run's replay is
simply the emulator's run of the same seed.

- **How to use it:** `run --native` (`native-check` to compare). Platinum (the stp build and the
  cartridge), HeartGold and SoulSilver (likewise). Single trainer battles; double battles, the
  player's own switching, catching and a few moves and items the game itself leaves undefined
  (Weather Ball's type with no weather, Chatter without a recorded cry) are played on the
  emulator, the same battle.
- **Speed:** a one-turn battle about 23,000 a second on one thread; an 8-turn battle against Roark
  about 1,700 a second on one thread and 6,700 on four (the emulator: 0.63 a second on four,
  about 10,000 times slower).
- **Checked against the game:** at every turn start the battle context, the battle LCG and the
  rest of the `BattleSystem` fields, and both parties (decrypted) must be the emulator's, and each
  turn's moves and hits the same. Every single trainer in Platinum, two battles each: 1,795 of
  1,798 the same, 3 handed over, none different (with eight other parties in turn: 1,755 the same,
  43 handed over, none different); every single trainer in HeartGold: 1,417 of 1,424 the same
  and, after one fix, none different. Thunder: 69.9% (69.3–70.5) over 20,000 battles,
  the game's 70.0%. Monferno against Roark, 2,000 battles with the same seed on the emulator in
  authentic mode and natively: all 2,000 the same (66.5%). `cargo test --release --workspace
  --test native_gen4` checks a few battles.

## The native engine (Emerald, FireRed)

`crates/gen3_native` is Generation 3's battle engine in Rust, a statement-by-statement port of the
decompilations' battle files (`battle_main.c`, `battle_util.c`, `battle_script_commands.c`, the
AI's two files, the controllers' logic and the battle parts of `pokemon.c`), Emerald and FireRed in
one code base with the games' differences switched on the game (PLAN-native-gen1-4.md, *Gen 3
results*). It runs on a byte image of the game's own EWRAM and IWRAM, taken from the emulator's
snapshot at the top of turn 1, with every struct and global reached through accessors generated
from the decomps' headers (both games' layouts); the battle scripts, AI scripts and data tables
are read from the ROM, and the command and callback tables are the ROM's own, resolved by name.

Generation 3 has one random number generator, which the game also advances twice a frame
(VBlank) and in some animations, so a battle depends on frame timing. Parity mode removes that:
a hook on `Random`'s load of its state gives every call from the battle logic (the functions of
the battle files, by symbol) the next value of a stream, and leaves the frame's calls alone; the
native engine draws the same stream. The same parity stream with different waits at the menus
gives the same battle on the emulator (`gen3_parity_gate`).

- **How to use it:** `run --native` (parity mode; `native-check` to compare). Emerald and FireRed,
  the stp builds and the cartridges. Single trainer battles; double battles, the player's party
  menu and bag, catching, link and Frontier battles, FireRed's tutorial, Old Man and Pokédude
  battles are played on the emulator, the same battle.
- **Speed:** a one-turn battle about 8,750 a second on one thread; a 15-turn battle against
  Roxanne 374 a second on one thread and 1,437 on four (the emulator: 1.24 a second on four,
  about 1,150 times slower).
- **Checked against the game:** the battle-logic `Random` callers call by call, and at every
  turn start the battle's variables, its heap blocks and both parties byte for byte (display state
  masked), then each turn's moves and hits. Every single trainer (a Pokémon 3 levels above their
  best): Emerald 1,553 of 1,554 battles the same (stp, 2 each), 776 of 777 with eight other parties
  in turn, 777 of 777 with boundary-heavy random streams, 776 of 777 on the cartridge; FireRed
  1,417 of 1,418, 708 of 709 with the eight parties (one recorder difference, fixed), 709 of 709
  with boundary streams, 709 of 709 on the cartridge. The rest were handed over (a division by
  zero the game does), none different. Thunder: 69.9% (69.3–70.4) over 20,000 battles, the
  game's 70.0%. Combusken against Roxanne: 82.8% (82.2–83.3) natively over 20,000 battles,
  84.1% (82.4–85.6) on the emulator in ideal mode over 2,000. `cargo test --release --workspace
  --test native_gen3` checks a few battles of each game.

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
- The XP router's engine (`xpr-core`, `xpr-data`, `xpr-engine`) by path from
  `A:\pkmn_yellow_xp_router\rust\crates`, with its game data built in (`embed-data`), so the
  router's own code works out a route's Pokémon at each battle; custom gens are read from the
  router's data folder (its `config.json`'s `user_data_location`).

### Running on another PC

`battlesim-gui.exe` and `battlesim.exe` are standalone: they need only DLLs that ship with
Windows, and both carry the symbol files in `syms/` and the two Game Boy boot ROMs (SameBoy's
fast CGB one, MIT; Super Shuckie's DMG stub, GPL-3.0). Copy either one anywhere and run it. Away
from this checkout the symbol files are unpacked to `%LOCALAPPDATA%\battlesim\syms` (a `syms`
folder next to the exe, or `BATTLESIM_SYMS`, still wins), and a default boot ROM path that isn't
there falls back to the built-in copy. Add the folder with your ROMs in Settings → ROMs (or pass
`--roms`); saves and replays find their own ROM in it.
`battlesim view` starts `battlesim-gui.exe` from the same folder, so keep the two together to
use it.

### Releases and updates

Push a commit to `main` whose summary line has `vX.Y.Z` in it (`v0.3.0 faster native runs`):
`.github/workflows/release.yml` builds `battlesim-gui.exe` on GitHub against the Super Shuckie and
XP router commits in `tools/release/deps.txt` (run `tools\release\pin-deps.ps1` first when either
has moved) and publishes the release `vX.Y.Z`. A copy from a release checks for newer ones when
it starts and, if you say so, downloads one, checks it and restarts into it; **Updates** on the
rail lists every version to install, newer or older, and rolls back. A build made here with cargo
never updates itself. [docs/updates.md](docs/updates.md) has the details.

## Layout

```
crates/
  emu/       the machines: SameBoy (gb.rs: state, frames, input, memory views, breakpoints, RNG
             override), mGBA (gba.rs and shim/gba_shim.c: state, frames, input, memory,
             code hooks) and melonDS (nds.rs: state, frames, buttons and touch, memory), behind
             one Machine trait
  gen1/      Red/Blue/Yellow: .sym lookups, ROM tables, battle state, menu detection, damage
             calculator, fixture builder
  gen1_native/  Red, Blue and Yellow's battle engine in Rust (the native engine): core/ (turn
             loop, move execution, damage), effects/ (move effects, stat routines), ai/ (move
             choice layers, the trainer classes' item and switch routines read from the ROM),
             faint/ (fainting, experience, level-ups, the next enemy)
  crystal/   Crystal: the same
  crystal_native/  Crystal's battle engine in Rust (the native engine): core/ (turn loop,
             residual effects, fainting and switching, experience), effects/ (the battle
             commands and move effects), ai/ (move scoring, items, switching); consts.rs is
             generated from the decomp by tools/gen_consts.py
  gen3/      Emerald/FireRed: symbol list, ROM tables, Pokémon data, battle state, menus (the
             battle controllers), damage calculator, fixture builder
  gen4/      Platinum/HeartGold/SoulSilver: the DS ROM's file system (NARC, overlays, backward LZ), message
             banks, overlay-aware symbol list, ROM tables, Pokémon data, battle state, damage
             calculator, fixture builder
  strategy/  .strat parser, syntax tree, printer, validator, executor, `best` (no emulator
             dependency)
  route/     XP router routes: read by the router's engine; a battle's Pokémon and strategy
  sim/       the Backend trait and one backend per generation, battle driver, opening/snapshot,
             parallel runner, statistics, calibration, Super Shuckie replays, the native
             engine's runner and checks (native.rs) and parity-battle exports (export.rs)
  cli/       battlesim
  gui/       battlesim-gui (egui)
syms/        the symbols of the shipped ROMs, their fingerprints (fingerprints.txt), elf_syms.py
             (GBA) and nds_syms.py (DS, from the build's xMAP, with each symbol's overlay);
             `battlesim syms` does both in Rust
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
