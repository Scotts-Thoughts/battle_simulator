# Verification results

Measured on this PC (Intel Core Ultra 9 285K, 24 cores: 8 P + 16 E). Each game has its section:
Crystal (the first game, 2026-10-02), Red/Blue/Yellow and Emerald/FireRed (2026-10-03). Raw
output is in `runs/` (git-ignored).

## Pokémon Crystal

Measured 2026-10-02 with the v2.2.1 ROM and its `pokecrystal.sym`. States: your Nidorina L78
save next to Red on Mt. Silver (`supershuckie 2/UserData/2-Crystal v2.2.1.gbc-data/save
data/default.sav`, continued with `battlesim fixture`), and the same spot with the party replaced
by a Jigglypuff L78 or Nidorino L78 (see `tests/fixtures/README.md`). Strategies:
`strategies/*.strat`.

### Damage calculator vs the game

Breakpoint at the entry of `BattleCommand_DamageVariation`; the calculator, given the RAM at that
instant, must produce `wCurDamage` exactly.

| Calibration run | Hits | Compared | Mismatches | Not compared (already missed: Thunder/Horn Drill check accuracy first) |
|---|---|---|---|---|
| Nidorina, 8,000 battles | 59,644 | 54,766 | 0 | 4,878 |
| Nidorina, 2,500 battles (timing-only RNG) | 18,402 | 16,757 | 0 | 1,645 |
| Nidorino, 4,000 battles | 24,915 | 24,083 | 0 | 832 |
| Jigglypuff, 5,000 battles | 33,095 | 31,895 | 0 | 1,200 |
| Nidorino, 3,000 + 3,000 battles (mode checks) | 37,546 | 36,387 | 0 | 1,159 |
| **Total** | **173,602** | **163,888** | **0** | |

The compared hits include Return (variable power), Psychic, Thunder, Body Slam, Giga Drain,
Solarbeam, Flamethrower, Surf and Blizzard, among others, with stat stages from −2 to +6
(Curse, Charm), Sunny Day and Rain Dance weather, critical hits on both sides and all 16 badge
boosts. Every crit observed was stage 0: no high-crit move (Slash) was compared, so those paths
are covered by code review only.

### RNG

#### Critical hits (rate per hit vs the game's own table, stage 0 = 17/256 = 6.64%)

| Run | Crits / hits | Rate | z |
|---|---|---|---|
| Nidorina 8,000 (re-seeding) | 4,050 / 59,644 | 6.79% | +1.47 |
| Nidorina 2,500 (timing-only) | 1,252 / 18,402 | 6.80% | +0.89 |
| Nidorino 4,000 (re-seeding) | 1,652 / 24,915 | 6.63% | −0.06 |
| Jigglypuff 5,000 (re-seeding) | 2,169 / 33,095 | 6.55% | −0.63 |
| Nidorino 3,000 (timing-only, 300-frame waits) | 1,226 / 18,674 | 6.57% | −0.41 |

#### Analytic test

Raichu L100 at 1 HP and poisoned, against Youngster Joey's Rattata: it wins exactly when Thunder
hits, so the win rate must be 178/256 = 69.53%. (`cargo test --release -p sim`.)

| Mode | Wins / 3,000 | Rate | z |
|---|---|---|---|
| authentic (timing-only) | 2,084 | 69.47% | −0.08 |
| ideal | 2,086 | 69.53% | 0.00 |
| authentic, old re-seeding version | 2,120 | 70.67% | +1.35 |

#### Damage roll (217–255): not uniform on real hardware

Position of each roll in its range, 10 bins (uniform would be equal bins):

| Mode | Rolls | Bins | vs uniform |
|---|---|---|---|
| re-seeding (old authentic), Nidorina | 54,766 | 5383 5220 5165 5536 5392 5366 5544 5763 5770 5627 | p < 1e-6 |
| timing-only, Nidorina | 16,757 | 1641 1627 1620 1623 1626 1623 1726 1737 1801 1733 | p = 0.005 |
| timing-only (300-frame waits), Nidorino | 18,110 | 1795 1771 1752 1760 1807 1749 1799 1828 1985 1864 | p = 0.003 |

Timing-only vs re-seeding (Nidorina): chi² 5.2, 9 df, p = 0.82. Timing-only with 120- vs
300-frame waits (Nidorino): chi² 1.9, 9 df, p = 0.99. The high rolls come up more often in every
mode that leaves `Random` alone: the roll is rejection-sampled from consecutive `Random` calls
that differ by an almost constant `rDIV` step. Ideal mode replaces those reads and is uniform.

#### Enemy AI choice: why re-seeding was dropped

The AI's first move against you after each mon comes in, Nidorino strategy, 3,000 battles each:

| | re-seeding | timing-only (120) | timing-only (300) | ideal (4,000) |
|---|---|---|---|---|
| Pikachu: Charm / Thunder | 2259 / 741 | 2257 / 743 | 2238 / 762 | 2968 / 1032 |
| Espeon: Psychic / Reflect | 1486 / 1514 | 1483 / 1517 | 1496 / 1504 | 2043 / 1957 |
| Snorlax: Amnesia / Body Slam | 1279 / 608 | 1073 / 774 | 1064 / 781 | 1488 / 1018 |
| Venusaur: Solarbeam / Sunny Day | 616 / 593 | 523 / 647 | 525 / 642 | 759 / 867 |
| Charizard: Flamethrower | 1158 | 1115 | 1101 | 1532 |
| Blastoise: Blizzard / Rain Dance / Surf | 34 / 473 / 406 | 19 / 460 / 428 | 24 / 441 / 438 | 32 / 575 / 644 |

Timing-only 120 vs 300: chi² 1.7, 11 df, p = 0.999. Re-seeding vs timing-only: chi² 53.0, 11 df,
p = 2×10⁻⁷. Pikachu and Espeon agree in every mode (they choose right after the battle's single
seeding); the mons that come in later do not under re-seeding, because fresh RNG bytes are no
longer tied to the divider's phase the way they are on hardware. Timing-only is therefore the
default `authentic` mode.

#### Win rates by mode (same strategies)

| | authentic (timing-only) | ideal | re-seeding (old) |
|---|---|---|---|
| Nidorino | 22.9% (21.1–24.8), 2,000; 24.9% (23.4–26.5), 3,000 | 25.2% (23.9–26.5), 4,000 | 23.5% (22.3–24.9), 4,000 |

### Driver

- 0 stalled battles in every run above (more than 60,000 battles across the three strategies and
  all modes), with the battle menu and the move list detected by the tilemap and confirmed by
  the game's cursor variables (`wMenuCursorY`/`wMenuCursorX`) before anything is pressed.
- A 2-frame button press can be missed by Crystal's menus (found while building the fixture
  tool); the driver holds buttons 4 frames and releases 4.
- Determinism: `cargo test` replays a battle on a second emulator instance after other battles
  and compares the full JSON record; different battle indices give different battles.

### Performance

Nidorina strategy, authentic mode:

| Threads | Battles/s | Speed-up |
|---|---|---|
| 1 | 0.37 | 1.0 |
| 4 | 1.42 | 3.8 |
| 8 | 2.48 | 6.7 |
| 12 | 3.53 | 9.5 |
| 16 | 4.70 | 12.7 |
| 24 | 6.47 | 17.5 |

The 16 E-cores are slower than the 8 P-cores, so the curve bends, but every core still helps:
the default is all logical cores.

Turbo (`--turbo`: every `DelayFrames` wait cut to one frame in the in-memory ROM), 2,000 battles
each, seed 41:

| | normal | turbo | frames/battle | speed-up |
|---|---|---|---|---|
| Nidorina | 6.4% (5.4–7.6) | 7.2% (6.1–8.4) | 5,740 → 4,692 | 1.18x |
| Jigglypuff | 0.0% (0.0–0.2) | 0.1% (0.0–0.3) | 3,663 → 2,959 | 1.28x |
| Nidorino | 22.9% (21.1–24.8) | 23.6% (21.8–25.6) | 5,019 → 4,141 | 1.15x |

Each turbo win rate lies inside the normal mode's 95% interval, the plan's condition for
shipping it; it stays opt-in. Fixed delays are about a fifth of a battle's frames; the rest is
mostly HP-bar animation and the text the driver pages through.

Calibration (`calibrate`) runs about 2.3x slower than `run` because of the per-instruction
callback; ideal mode about 20% slower because of the per-read callback.

## Pokémon Red, Blue and Yellow

Measured 2026-10-03 with the v1.0.1 ROMs and the `.sym` files of the stp builds that reproduce
them byte for byte (stp-pokered `make red blue`, stp-pokeyellow `make yellow`). States: fixtures
from a new game (`battlesim fixture --badges`), on Super Shuckie's "always Game Boy Color" model
unless noted.

### Damage calculator vs the game

Breakpoint at the entry of `RandomizeDamage`, where `wDamage` holds the whole formula but the
roll; the calculator, given the RAM at that instant, must give exactly that value. (For the
enemy's attacks the game swaps the two levels around `CalculateDamage`,
`SwapPlayerAndEnemyLevels`, so the comparison swaps them back.) 600 battles each against the
Champion, authentic mode:

| Game | Your Pokémon vs the Champion | Compared | Mismatches |
|---|---|---|---|
| Red | Nidoking L65 (Earthquake, Thunderbolt, Ice Beam, Body Slam), `43:1` | 6,874 | 0 |
| Blue | Starmie L62 (Psychic, Surf, Thunderbolt, Recover), `43:2` | 5,109 | 0 |
| Yellow | Lapras L65 (Blizzard, Surf, Thunderbolt, Body Slam), `43:1` | 6,070 | 0 |
| Yellow, ideal mode (another seed) | the same | 6,282 | 0 |
| Yellow, authentic (another seed) | the same | 6,138 | 0 |
| **Total** | | **30,473** | **0** |

Critical hits against each attacker's own threshold (out of 256; base Speed / 2, ×8 for Slash and
the like), the biggest rows:

| Run | Threshold | Crits / hits | Rate | Expected | z |
|---|---|---|---|---|---|
| Red (Nidoking) | 42 | 834 / 5,011 | 16.64% | 16.41% | +0.45 |
| Blue (Starmie) | 57 | 1,029 / 4,619 | 22.28% | 22.27% | +0.02 |
| Yellow (Lapras) | 30 | 564 / 4,804 | 11.74% | 11.72% | +0.05 |
| Yellow (Jolteon) | 65 | 227 / 881 | 25.77% | 25.39% | +0.26 |
| Yellow (Alakazam), first run | 60 | 82 / 242 | 33.88% | 23.44% | +3.84 |
| Yellow (Alakazam), ideal mode | 60 | 72 / 270 | 26.67% | 23.44% | +1.25 |
| Yellow (Alakazam), authentic, another seed | 60 | 59 / 256 | 23.05% | 23.44% | −0.15 |

The one row past 3 standard deviations did not come back with another seed or in ideal mode. In
authentic mode the crit rolls within one battle are not independent (the game's RNG runs on from
the state the battle starts in), so the binomial z overstates how surprising a deviation is; ideal
mode, where every roll is independent, matches the table everywhere.

The damage roll is not uniform in authentic mode, for the reason Crystal's is not (rejection
sampling from `Random` calls a nearly constant divider step apart): chi² 57.2, 24.9 and 37.2 on 9
df for Red, Blue and Yellow. Ideal mode is uniform.

### The divider's phase (why authentic mode sets it)

Generation 1 rolls the damage right before the accuracy check: `RandomizeDamage` calls `Random`
until it gets 217–255 (`Random` returns `hRandomAdd`, which accumulates `rDIV`), then
`MoveHitTest` calls it again. So the accuracy roll depends on where the divider is in its
4,096-frame cycle when the battle starts, and a save state fixes that. Before the fix, with only
`hRandomAdd`/`hRandomSub` seeded, the analytic battle (Thunder, 70%) was won this often depending
on the longest random wait at the menu (Crystal, whose damage roll comes after its accuracy
check, for comparison):

| Longest wait (frames) | 0 | 15 | 60 | 120 | 300 | 1,000 | 4,095 |
|---|---|---|---|---|---|---|---|
| Red | 96.8% | 94.6% | 81.4% | 76.5% | 73.5% | 71.4% | 69.8% |
| Crystal | 68.1% | 70.1% | | 69.3% | | 69.0% | |

Authentic mode now also sets the divider's phase uniformly at the snapshot (its low four bits
stay as they are at that point of the frame). Since then the rate no longer depends on the wait:

| Run | Battles | Win rate (95% CI) | Expected |
|---|---|---|---|
| Red, authentic (seed 77) | 20,000 | 71.2% (70.5–71.8) | about 71.2%: the game's own rate with every RNG state and divider phase equally likely |
| Red, ideal (seed 77) | 20,000 | 69.4% (68.7–70.0) | 178/256 = 69.53% |
| Earlier, authentic | 30,000 | 71.2% (70.7–71.7) | |
| `cargo test`, Red: authentic with waits up to 120 / 300 frames; ideal | 3,000 each | 72.3% / 72.6%; 68.0% | |
| `cargo test`, Blue | 3,000 each | 72.5% / 72.8%; 68.3% | |
| `cargo test`, Yellow | 3,000 each | 72.1% / 73.0%; 70.6% | |

(The test runs use the same seeds in every game, so their deviations move together; the test
holds authentic mode to 71.2% ± 3 points and to the same answer for both wait lengths.)

### Driver

- The Champion battles above (600 each in Red, Blue and Yellow, plus the emulator tests) had 0
  stalled battles, with the battle menu and the move list read from the tilemap and confirmed by
  `wCurrentMenuItem`/`wTopMenuItemX` before anything is pressed.
- Red runs on every Game Boy Super Shuckie offers: the emulator tests build the analytic battle on
  the DMG-B and SGB2 models too, and every run finishes.
- Determinism: a battle replays bit for bit on a second emulator instance (`cargo test`).

### Performance

Red, Nidoking vs the Champion, authentic mode: 8.64 battles/s on all cores (5,087 frames per
battle), 0.50 battles/s on one thread (about 2,500 frames/s): 17.3x.

## Pokémon Emerald and FireRed

Measured 2026-10-03 with the v1.6.0 ROMs and the symbol lists of the stp decomp builds that
reproduce them byte for byte (agbcc; `syms/emerald-v1.6.0.syms`, `syms/firered-v1.6.0.syms`).
States: fixtures from a new game (`battlesim fixture --badges`; your party and the trainer
replaced), plus states made in the overworld next to a trainer (below).

### Damage calculator vs the game

Hooks (a `BKPT` patched over the first instruction, which then runs as it would have, cycle for
cycle) at the entry of `Cmd_adjustnormaldamage`, where `gBattleMoveDamage` holds the whole formula
but the random roll, and of `Cmd_adjustsetdamage` (fixed damage); the calculator, given the RAM
at that instant and the power, type and multiplier the move's script set, must give exactly the
game's number, and must also work out that power, type and multiplier itself from the battle
(Hidden Power, Weather Ball, Facade, Flail, Eruption, Stomp on a Minimized target, ...). Where the
game says the move did nothing (an immunity, Levitate, Wonder Guard), the calculator must say so
too. 120 battles per trainer (Wallace 200), authentic mode, every badge:

| Game | Trainer | Your Pokémon | Compared | Mismatches |
|---|---|---|---|---|
| Emerald | Champion Wallace (335) | Snorlax L60 (Body Slam, Earthquake, Shadow Ball, Brick Break; Leftovers) | 3,624 | 0 |
| Emerald | Sidney (261) | Heracross L50 (Megahorn, Brick Break, Facade, Rock Slide; Silver Powder) | 734 | 0 |
| Emerald | Phoebe (262) | Snorlax L55 (Body Slam, Earthquake, Shadow Ball, Brick Break) | 764 | 0 |
| Emerald | Glacia (263) | Blaziken L58 (Blaze Kick, Sky Uppercut, Brick Break, Overheat; Charcoal) | 763 | 0 |
| Emerald | Drake (264) | Gardevoir L58 (Psychic, Thunderbolt, Calm Mind, Hidden Power; TwistedSpoon) | 810 | 0 |
| Emerald | Brawly (266) | Kirlia L20 (Confusion, Magical Leaf, Shock Wave, Double Team) | 791 | 0 |
| Emerald | Flannery (268) | Swampert L30 (Surf, Mud Shot, Take Down, Protect) | 824 | 0 |
| Emerald | Norman (269) | Breloom L33 (Mach Punch, Headbutt, Sky Uppercut, Leech Seed) | 916 | 0 |
| Emerald | Winona (270) | Manectric L35 (Thunderbolt, Shock Wave, Bite, Quick Attack; Magnet) | 639 | 0 |
| Emerald | Juan (272) | Ludicolo L45 (Giga Drain, Surf, Ice Beam, Rain Dance; Miracle Seed) | 2,138 | 0 |
| FireRed | Bruno (411) | Alakazam L55 (Psychic, ThunderPunch, Fire Punch, Calm Mind; TwistedSpoon) | 872 | 0 |
| FireRed | Agatha (412) | Snorlax L55 (Body Slam, Earthquake, Shadow Ball, Rock Slide; Leftovers) | 3,630 | 0 |
| FireRed | Lance (413) | Lapras L58 (Ice Beam, Surf, Thunderbolt, Confuse Ray; NeverMeltIce) | 1,051 | 0 |
| FireRed | Brock (414) | Wartortle L20 (Water Gun, Bite, Rapid Spin, Withdraw) | 757 | 0 |
| FireRed | Misty (415) | Ivysaur L22 (Razor Leaf, Vine Whip, Leech Seed, Sleep Powder) | 767 | 0 |
| FireRed | Lt. Surge (416) | Dugtrio L30 (Dig, Slash, Magnitude, Sand-Attack) | 485 | 0 |
| FireRed | Erika (417) | Charizard L36 (Flamethrower, Wing Attack, Slash, Dragon Rage) | 727 | 0 |
| FireRed | Koga (418) | Nidoking L45 (Earthquake, Horn Drill, Thunderbolt, Double Kick) | 2,354 | 0 |
| FireRed | Blaine (419) | Gyarados L45 (Surf, Bite, Dragon Rage, Thrash; Mystic Water) | 1,386 | 0 |
| FireRed | Sabrina (420) | Gengar L45 (Shadow Ball, Thunderbolt, Night Shade, Hypnosis) | 850 | 0 |
| **Total** | | | **24,882** | **0** |

Both sides' attacks are compared. Your side covers the moves and items in the table (Hidden
Power, Overheat's drop, Brick Break, Facade, Thrash, Magnitude, Dig, Double Kick, Horn Drill,
Night Shade and Dragon Rage, Slash and Blaze Kick's high crit rate, Intimidate, the type-boosting
items, badge boosts). The enemy AI chose, among others: Swords Dance, Belly Drum, Bulk Up, Calm
Mind, Dragon Dance and Amnesia; Reflect and Light Screen; Rain Dance, Sunny Day and Hail;
Will-O-Wisp; Water Spout, Facade, Low Kick, Magnitude, Stomp (and Minimize), Gust, Outrage,
Bounce, Selfdestruct; Seismic Toss, SonicBoom and Dragon Rage; immunities, Levitate and 4x / 0.25x
matchups. Counter (84 times, against Norman) is refused by the calculator and not compared.
A further 5,428 + 5,527 hits from the mode comparisons below (Wallace) also matched.

### RNG

Critical hits over the 20 trainers (`sCriticalHitChance`: 1 in 16 at stage 0, 1 in 8 at stage 1):

| Stage | Crits / hits | Rate | Expected | z |
|---|---|---|---|---|
| 0 | 1,434 / 23,225 | 6.17% | 6.25% | −0.48 |
| 1 (Slash, Blaze Kick, ...) | 131 / 1,125 | 11.64% | 12.50% | −0.87 |

Damage rolls (`Random() % 16`, 85–100%), where each roll landed among the 16 values: uniform for
every trainer (p from 0.10 to 0.98), in both modes (Wallace: authentic p = 0.07, ideal p = 0.50).
Unlike the Game Boy games' rolls, these are uniform in the real game, so `calibrate` requires it
in both modes.

Authentic mode does not depend on the wait length (Wallace, 300 battles each, waits up to 120 vs
300 frames): rolls chi² 10.5 (9 df), p = 0.31; the enemy AI's first move per Pokémon chi² 16.2
(21 df), p = 0.76. Ideal vs authentic AI choices: chi² 23.1 (20 df), p = 0.29.

Analytic test (Raichu L100 at 1 HP and poisoned against a lone weak Pokémon; Thunder decides it,
`Random() % 100 + 1 <= 70`, so 45,886/65,536 = 70.02%):

| Run | Battles | Win rate (95% CI) |
|---|---|---|
| Emerald (Youngster Calvin), authentic, seed 77 | 20,000 | 70.2% (69.6–70.8) |
| Emerald, ideal, seed 77 | 20,000 | 70.2% (69.6–70.8) |
| `cargo test`, Emerald: authentic with waits up to 120 / 300; ideal | 3,000 each | 68.9% / 70.0%; 71.3% |
| `cargo test`, FireRed (Bug Catcher Sammy) | 3,000 each | 68.5% / 70.4%; 70.7% |

### Driver

- **Moves the game refuses.** The first stall check (300 battles per trainer with `run`) found 74
  of 300 battles against Sidney at the frame cap: his Shiftry uses Torment, after which the game
  refuses the same move twice in a row, and the strategy's last step (Megahorn, repeated) was
  chosen again and again. Now the moves `CheckMoveLimitations` would refuse (Taunt, Torment,
  Encore, Imprison, a Choice Band lock) are unusable to the strategy like a disabled move: 0 of 300
  stalled, and 0 in every other run here.
- **The end of the battle.** When the last enemy faints the run waits for the game's verdict
  (`gBattleOutcome`): the same attack can still knock you out, and the game calls that a defeat.
  (Golem's Explosion on a lone Poochyena: 48 of 48 losses.)
- **Switching in.** For a frame, a newly sent-out enemy's party index is set before its battle
  data; the enemies left are counted from the party's HP, which the game updates the same frame as
  any hit.
- **From the overworld.** `cargo test` saves in the game (START, SAVE) with the game's own
  continue warp set one step behind a trainer (Youngster Calvin on Route 102, Bug Catcher Sammy in
  Viridian Forest), continues the save, turns to face them and lets the opener talk to them: the
  battle starts and every run is won. The same test continues a battery save the game wrote
  itself, and refuses a blank one.
- **Pokémon data.** The stp builds store the party unencrypted and in a fixed substructure order;
  the tool reads which from the build's code (`DecryptBoxMon` is an empty function there), so
  party data reads and fixtures are right either way.
- **Replays.** A run's recorded inputs replay it from its start state on a fresh machine
  (`cargo test`). An exported Emerald replay (9,009 frames) parses in Super Shuckie's own replay
  reader, and played through Super Shuckie's own mGBA wrapper (`mgba-rs`, set up as Super Shuckie
  sets up a Game Boy Advance) it gives the same RAM, hashed every 1,000 frames to the end, as the
  simulator's mGBA.
- Determinism: a battle replays bit for bit on a second emulator instance (`cargo test`).

### Performance

| Battle (authentic) | Frames per battle | All cores | One thread |
|---|---|---|---|
| Emerald: Snorlax vs Wallace | 10,400 | 5.82 battles/s | 0.30 battles/s (about 3,200 frames/s) |
| Emerald: Snorlax vs Wallace, ideal mode | 10,200 | 5.88 battles/s | |
| Emerald: Heracross vs Sidney | 5,650 | 10.5 battles/s | |

`calibrate` (RAM copied at every hooked hit) ran 2.7 battles/s on the Wallace battle, about 2.2x
slower than `run`.
