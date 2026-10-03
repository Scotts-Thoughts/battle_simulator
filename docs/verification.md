# Verification results

Measured 2026-10-02 on this PC (Intel Core Ultra 9 285K, 24 cores: 8 P + 16 E) with the
v2.2.1 ROM and its `pokecrystal.sym`. States: your Nidorina L78 save next to Red on Mt. Silver
(`supershuckie 2/UserData/2-Crystal v2.2.1.gbc-data/save data/default.sav`, continued with
`battlesim fixture`), and the same spot with the party replaced by a Jigglypuff L78 or Nidorino
L78 (see `tests/fixtures/README.md`). Strategies: `strategies/*.strat`. Raw output is in `runs/`
(git-ignored).

## Damage calculator vs the game (Phase 5)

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

## RNG

### Critical hits (rate per hit vs the game's own table, stage 0 = 17/256 = 6.64%)

| Run | Crits / hits | Rate | z |
|---|---|---|---|
| Nidorina 8,000 (re-seeding) | 4,050 / 59,644 | 6.79% | +1.47 |
| Nidorina 2,500 (timing-only) | 1,252 / 18,402 | 6.80% | +0.89 |
| Nidorino 4,000 (re-seeding) | 1,652 / 24,915 | 6.63% | −0.06 |
| Jigglypuff 5,000 (re-seeding) | 2,169 / 33,095 | 6.55% | −0.63 |
| Nidorino 3,000 (timing-only, 300-frame waits) | 1,226 / 18,674 | 6.57% | −0.41 |

### Analytic test

Raichu L100 at 1 HP and poisoned, against Youngster Joey's Rattata: it wins exactly when Thunder
hits, so the win rate must be 178/256 = 69.53%. (`cargo test --release -p sim`.)

| Mode | Wins / 3,000 | Rate | z |
|---|---|---|---|
| authentic (timing-only) | 2,084 | 69.47% | −0.08 |
| ideal | 2,086 | 69.53% | 0.00 |
| authentic, old re-seeding version | 2,120 | 70.67% | +1.35 |

### Damage roll (217–255): not uniform on real hardware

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

### Enemy AI choice: why re-seeding was dropped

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

### Win rates by mode (same strategies)

| | authentic (timing-only) | ideal | re-seeding (old) |
|---|---|---|---|
| Nidorino | 22.9% (21.1–24.8), 2,000; 24.9% (23.4–26.5), 3,000 | 25.2% (23.9–26.5), 4,000 | 23.5% (22.3–24.9), 4,000 |

## Driver

- 0 stalled battles in every run above (more than 60,000 battles across the three strategies and
  all modes), with the battle menu and the move list detected by the tilemap and confirmed by
  the game's cursor variables (`wMenuCursorY`/`wMenuCursorX`) before anything is pressed.
- A 2-frame button press can be missed by Crystal's menus (found while building the fixture
  tool); the driver holds buttons 4 frames and releases 4.
- Determinism: `cargo test` replays a battle on a second emulator instance after other battles
  and compares the full JSON record; different battle indices give different battles.

## Performance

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
