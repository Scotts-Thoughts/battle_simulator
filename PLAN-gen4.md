# Generation 4 (Diamond, Pearl, Platinum, HeartGold, SoulSilver) — Implementation Plan

Written 2026-10-03, after Generation 1 and Generation 3 shipped. It follows the structure of
`PLAN.md` (the Crystal plan) and reuses everything built since: the `Backend` trait, the driver,
runner, statistics, strategy language, calibration and Super Shuckie replays. This document only
covers what Generation 4 adds or changes.

## 1. Scope and order

| Game | ROM on this PC | Matching build with symbols | Plan |
|---|---|---|---|
| Platinum (your patch) | `4-Platinum v6.nds` | `A:\decomps\stp-pokeplatinum\build` (byte-identical) | First: best-decompiled, your real states exist |
| HeartGold (your patch) | `4-HeartGold v6.nds` | `A:\decomps\stp-pokeheartgold\build\heartgold.us` (byte-identical) | Second: same engine, less decompiled |
| SoulSilver | `originals\4-SoulSilver.nds` (unpatched) | `A:\decomps\pokeheartgold\build\soulsilver.us` (pret target) | Third: unpatched, so encrypted party data |
| Platinum (unpatched) | `originals\4-Platinum.nds` (rev 0; matches neither pret hash) | `A:\decomps\pokeplatinum\build` is rev 1; the revisions differ only in the GTS overlay, so battle addresses are the same | Third |
| Diamond, Pearl | `originals\4-Diamond.nds`, `4-Pearl.nds` (rev 5) | **none on this PC** | Not yet (§9, decision 2) |

The tool surface stays the same for every game: `inspect`, `check`, `run`, `replay`, `calibrate`,
`fixture`, `trainers`, the GUI, and Super Shuckie replays. Trainer battles only, single battles
only, one Pokémon of yours fighting. Double, multi and tag battles are refused with a clear message.
Generation 4 has more of these than earlier games (Platinum's tag battles, HGSS doubles).

## 2. What I verified before writing this

All of this comes from reading the decomps, Super Shuckie's source and docs, and the files on
disk. Nothing was built and no emulator was run.

| Fact | Evidence |
|---|---|
| Your two ROMs are exact decomp builds. `4-Platinum v6.nds` = SHA-1 `0f9af207…`, the same file as `stp-pokeplatinum\build\pokeplatinum.us.nds`. `4-HeartGold v6.nds` = `bcff2568…`, the same as `stp-pokeheartgold\build\heartgold.us\pokeheartgold.us.nds`. | `sha1sum` on all four files |
| Both builds have an ELF and a linker map next to them, which is enough for an overlay-aware symbol list. | `build\main.nef` + `main.nef.xMAP` (Pt, 2026-05-23); `build\heartgold.us\main.elf` + `main.elf.xMAP` (HG, 2026-05-30) |
| The Platinum v6 ROM embeds patch version **5**. It was built at 12:58 and the version bump was committed at 13:02. Building HEAD gives a different ROM; commit `fe8acf6fe` reproduces the release. | `gPatchVersion` ("PLTP", 5) in the ROM; stp-pokeplatinum git log |
| Both stp builds turn off Pokémon data encryption, fix the block order to A,B,C,D and stop enforcing the checksum, just as the stp Emerald build did. | `stp-pokeplatinum\src\pokemon.c:4549-4557` (empty `Pokemon_EncryptData`/`DecryptData`); `stp-pokeheartgold\src\pokemon.c:3937-3990` |
| Both stp builds default to text FAST, battle style SET and battle scene OFF. The battle RNG is untouched. The only battle change is the catch-rate option, which runs after the shake rolls, so RNG use is unchanged. There is no battle-turn statistic. | `game_options.c:25-45` / `options.c:16-26`; `battle_script.c:11243` / `overlay_12_battle_command.s:2232` |
| The battle uses its own LCG (×0x41C64E6D + 0x6073, returns the high 16 bits), stored at **BattleSystem+0x2448** in both games. It is seeded from the RTC plus the VBlank counter when the battle is set up. **It does not advance per frame**, only on battle logic. The global LCG is saved and restored around the battle and used only for cosmetics. | `pokeplatinum\src\battle\battle_system.c:1308`; `field_battle_data_transfer.c:115`; `battle_main.c:1033-1035, 774`; literal pools in the built `.sbin` |
| Quick Claw's rolls for turn 1 (`speedRand[4]`, ctx+0x310C) are drawn before the turn starts. This is the Generation 4 counterpart of Emerald's `gRandomTurnNumber`. | `battle_lib.c:2024` (`BattleContext_InitCounters`) |
| The enemy AI picks its turn 1 move **before the battle menu appears**: the player's slot waits until every AI battler is done. So the snapshot must come before the AI runs, or reseeding cannot change that choice. | `battle_controller_player.c:342` (HG `:293`) |
| The battle structures are on the heap, but a fixed pointer chain reaches them: `sFieldSystem` → +0 → +4 (the child application) → +0x1C = BattleSystem*. The child's +0x0C overlay ID (16 in Pt, 12 in HG) confirms it is the battle. BattleSystem+0x30 → BattleContext. Battlers are at ctx+0x2D40, stride 0xC0. The layout is identical in both games. | struct headers; disassembly of the built `.o` files; PokeAByte's ST mappers agree |
| Turn counter: `totalTurns` (ctx+0x150), incremented at turn end. Result: `resultMask` (BattleSystem+0x2420): 1 win, 2 loss, 3 draw. Experience, level-ups and learn-move prompts come **before** the result is set. | `battle_controller_player.c:1852, 3968` |
| The battle engine is in overlay 16 in Platinum and overlay 12 in HGSS. It stays loaded for the whole battle, and all its code is Thumb. The trainer AI overlay (14 / 10) shares its address range with the animation and bag/party overlays and is swapped in and out. Your builds load overlays higher than vanilla: +0x420 (Pt) and +0x580 (HG). HGSS's overlays and ARM9 are compressed in the ROM. | `main.lsf`; `battle_main.c:472`; the xMAPs |
| Game logic runs at 30 Hz: two VBlanks per main-loop pass, and input is read once per pass. | `pokeplatinum\src\main.c` |
| The battle menus accept the D-pad and buttons, but the first key press only wakes the cursor. Touch rectangles are fixed (FIGHT, the four moves, YES/NO) and need no cursor state. Battle text advances by itself in single-player battles. | `battle_subscreen.c:266-393`; the BattleInput tasks |
| Damage: the random roll (85–100) comes **before** STAB and the type chart, and the type chart truncates row by row in table order. The arithmetic and order are identical in Platinum and HGSS; only the names differ. | `battle_lib.c:6601-7084, 2560`; `battle_script.c:1323-1380`; HG `overlay_12_0224E4FC.c:5535-5949` |
| Accuracy is `RandNext() % 100 + 1 > hitRate`, as in Generation 3. So the analytic Thunder test has the same expected value: 45,886/65,536 = 70.02%. | `battle_controller_player.c:2976` |
| Tables are files in the ROM's NitroFS: moves (16-byte records), species (0x2C), items (0x24, with an item → file table in the ARM9), and trainers (`trdata`/`trpoke`). Text is in encrypted message banks with 16-bit characters. Your builds put new items in unused slots (Link Cable = 113 in both, Ice Stone = 114 in HeartGold). Item IDs do not change, but in Platinum every later item's data record moves up by one, so the item → record table must be read from the ROM, not hard-coded. | `pokeplatinum\src\narc.c`, `message.c:10-38`; `stp-pokeplatinum\src\item.c` |
| Super Shuckie's DS core is a patched **melonDS 1.1** (commit `8fa251f4`; the two patches change no emulation). It uses FreeBIOS, generated firmware, direct boot, a plain DS console, JIT off, the RTC set from a settings date (yours gives 2000-01-01; the clock is saved in states), and software 3D on its own thread. | `melonds-rs\interface.cpp:81-141`; `melonds-rs\patches\README.md` |
| The JIT cannot be used: a core loaded from a JIT core's own state diverges within 120 frames. The interpreter runs about **450–525 frames/s** per thread on this PC. SameBoy does 2,000–2,500 and mGBA 3,200. | `nds-performance-report.md` §0, §3.1, §3.5, §5; the SameBoy and mGBA figures are this project's own runs |
| States are melonDS v13, about 19.8 MB. They do not hold the buttons being pressed; Super Shuckie re-applies the input after every load. Super Shuckie writes no header of its own. The game is identified by the copy of the ROM header that direct boot leaves at 0x027FFE00 (game code `CPUE`, `IPKE`, `IPGE`, `ADAE`, `APAE`). | `Savestate.cpp`; `supershuckie-core\src\lib.rs:2721`; checked on your Platinum `quick-1.save_state` |
| Several DS cores per process are supported: there is no global state, and the current core is thread-local. Many cores on many threads at once is untested in Super Shuckie's repo. Each core is estimated (not measured) at 200 MiB or more even with the JIT off: zero-filled JIT lookup tables, memory maps and a private ROM copy. This PC has 63 GiB and 24 threads, so 24 cores would use about 5 GiB. | `NDS.h:558`; `ARMJIT.h:115-127` |
| After a load into a core that already ran something, **9 bytes of HeartGold RAM depend on that earlier run**: state melonDS does not save. A fresh core is exactly reproducible. | `nds-performance-report.md` §0 |
| melonDS has no hook or breakpoint facility in this build (the GDB stub is compiled out). But RAM writes, code included, take effect at once: 1.1 does not read the instruction cache's contents when fetching (that lookup is commented out) and does not emulate the data cache. | `CP15.cpp:784-813`; `ARM.h` |
| NDS replays: console type 5; core name `melonDS 1.1 [SUPERSHUCKIE-EXPERIMENTAL-0]`; BIOS checksum 32 zero bytes; input as 32-bit words (packet 0x83). Bits 0–9 are the GBA's order, 10 = X, 11 = Y, 12 = pen down, 16–23 = touch x, 24–31 = touch y. | `supershuckie-replay-recorder`; `nintendo_ds.rs:233-292`; checked on a real HeartGold replay |
| Your real Generation 4 play data is in `A:\Dropbox\stp-projects\programs\supershuckie 2\UserData`. `4-Platinum v6` has two save states, 26 replays and a save with data. `4-HeartGold v6` has 4 replays and a save with data. | directory listing |

## 3. The main design decisions

### 3.1 The emulator: Super Shuckie's own melonDS wrapper, linked the way it links

Depend on `A:\Programs\supershuckie\melonds-rs` by path, with its `link-cores` feature and
`SUPERSHUCKIE_BUILD_DIR=A:\Programs\supershuckie\build`. That gives the same `interface.cpp`
(core creation as in §2) and the same `libcore.a` / `libteakra.a`, so a Super Shuckie
`.save_state` loads as it is and emulation is identical by construction. I proved the pattern
during the Generation 3 work: a scratch program on `mgba-rs` by path built cleanly and left Super
Shuckie's repo untouched.

A new `emu::nds::Nds` wraps it and implements `Machine`:
- JIT always off.
- `set_skip_drawing(true)` except in the viewer. This only affects presentation (Super Shuckie
  verified it bit-exact) and skips compositing, which Super Shuckie measured at about a quarter
  of each frame.
- Re-apply the held input after every state load.
- Set the date the way Super Shuckie does on a fresh boot.
- Report the frame size as the two 256×192 screens stacked (256×384).

An own copy of `interface.cpp` (as the GBA shim is for mGBA) is kept as the fallback in case we
ever need something the crate does not expose. Nothing in this plan needs that.

### 3.2 Determinism: fresh cores, until measured otherwise

The interpreter is reproducible; the warm-core leak in §2 is the open question. The simulator
restores the snapshot into a reused core for every run, as it does on the Game Boy and GBA. If
those 9 bytes ever reach battle logic, a run's result would depend on which run came before it on
that thread, which breaks "same seed + index = same battle".

Phase 0 measures this:
- Play the same run on a fresh core and on a core that played other battles first.
- Compare the full run records and RAM.

If anything that matters differs, create a fresh core per run. Core creation copies the ROM and
clears the JIT tables; I expect tens of milliseconds against a battle of 10 seconds or more, and
Phase 0 measures it. The same question applies to exported replays, because Super Shuckie plays
them on its already-running core. Phase 7 checks an export on a warm core.

### 3.3 Randomness

Generation 4 is the simplest case so far, because the battle RNG ignores time.

- **Authentic** (default): at the snapshot, write a uniform 32-bit seed to BattleSystem+0x2448
  and four uniform 16-bit values to `speedRand` (Quick Claw, turn 1). The real game seeds from
  the clock plus a frame counter, which the player does not control, so a uniform seed models it.
  The snapshot comes before the enemy AI makes its turn 1 choice, so the new seed covers that
  too. A state saved at the battle menu already holds that choice. The backend detects this (the
  enemy's command state is already 13 or 14) and warns, rather than silently fixing the enemy's
  first move.
- **Waits:** timing cannot change outcomes (the LCG only moves on logic), so the random waits at
  menus buy nothing here. Generation 4 defaults to no waits (decision 4). This also allows a
  stronger test than `calibrate --compare-modes`: the same seed played with different waits must
  give the same battle, roll for roll.
- **Ideal**: reseed BattleSystem+0x2448 with fresh host randomness before every frame (the
  existing `before_frame` hook). Calls within one frame then follow the game's own LCG, and every
  frame is independent. No code patch is needed. If the statistical gate ever asks for one fresh
  value per call, a RAM patch of `BattleSystem_RandNext` is possible (§2: code writes take effect
  at once), but it needs a few hundred bytes of RAM the game never touches, and I would only build
  it if the gate demands it.

### 3.4 Calibration without hooks

On the GBA, calibration hooks the damage function and reads the value before the roll at that
instant. Here there is no hook facility. `BtlCmd_CalcDamage` computes the formula and applies the
roll in the same command, so the value before the roll never sits in RAM at a frame boundary.
The accuracy check and the type chart follow in the next controller steps. The plan is to check
each hit from frame-boundary readings instead:

1. At every frame boundary, keep a copy of the battle state (battlers, context, side and field
   conditions: a few KB).
2. When a new damage computation appears (from the context's move and damage fields; Phase 4
   settles the exact signal), the calculator works from the copy taken before that frame. Variable
   power, counters such as Fury Cutter's, and the crit stage are worked out from that copy, as the
   strategy's own predictions must be anyway.
3. Exact check: the game's damage after the type chart (`damage`, or `hpCalcTemp` once HP
   changes) must be one of the 16 values the calculator gives, one per roll. Confusion and
   disobedience self-hits, which use the same function, are recognized and left out.
4. Pin the roll. The seed at the start of the frame is known, and the crit roll and the damage
   roll are consecutive LCG calls. So search the outputs from that seed for a position where the
   crit result matches `criticalMul` and the next output's roll reproduces the damage. If exactly
   one position fits, the comparison is exact for that roll and counts toward the uniformity test.
   If several fit, the hit only counts toward step 3.

If this proves too weak, there are two fallbacks:
- **A logging patch in RAM.** The battle overlay stays loaded for the whole battle, and code
  writes take effect at once (§2). So a few instructions at `BattleSystem_CalcDamageVariance` can
  copy its input (the damage before the roll) and its return address to unused RAM, which is what
  the GBA hook reads. Calibration runs are never exported, so changing code there is harmless.
- **An execute hook in our own melonDS build,** verified against Super Shuckie's library by the
  replay hash cross-check used for mGBA. I would rather not need this: it means building and
  maintaining our own melonDS.

### 3.5 Symbols, overlays and identifying the ROM

- **Symbols.** Overlay-aware symbol lists come from the ELF (the section index names the overlay;
  `readelf` already reads them) or the xMAP: `syms/platinum-v6.syms`, `syms/heartgold-v6.syms`,
  and later the vanilla SoulSilver and Platinum builds. `syms/elf_syms.py` gains an overlay
  column. A code address is used only while its overlay is loaded, which the overlay tables tell
  (`Unk_021BF370` in Pt, `sOverlayRegions` in HG). ARM9 data (`sFieldSystem`, HG's
  `sFieldSysPtr`, `sSaveDataPtr`, `gPatchVersion`) is at fixed addresses. Symbols come from the
  `build` folders; the `main.nef.xMAP` at stp-pokeplatinum's repo root is a stale copy.
- **Identity.** By SHA-1 for your v6 ROMs, through `KNOWN_ROMS`, with the Platinum note that the
  release is commit `fe8acf6fe` and embeds version 5. A startup check reads `gPatchVersion`
  ("PLTP"/"HGTP" + version) and the table sanity checks used for the other games. Your unpatched
  HeartGold and SoulSilver dumps differ from No-Intro in 188 header bytes, so unpatched ROMs are
  matched by hashing the ARM9 binary and the overlays instead of the whole file.

### 3.6 Reading the battle

- **Every frame:** follow the pointer chain from §2 and check the overlay ID and process state.
  Then read the battlers (species, stats, stages, moves, PP, HP, status, volatile status, ability,
  item, weight), the context (damage, crit multiplier, current move, attacker and defender,
  `totalTurns`), and `resultMask`.
- **Enemies left:** from the active battler's HP plus the battle's own party copies for the rest.
  When the game updates those copies is checked in Phase 1; the Generation 3 lesson about
  switch-in frames applies. Party data is plaintext in your builds.
  For unpatched ROMs the party fields are encrypted with the PID and decrypted on read. Which
  case applies is detected from the build's code, as for Emerald.
- **Turns:** counted the Generation 3 way (`totalTurns` counts finished turns, so `turn_base`
  reads the raw value).
- **End of battle:** waits for the game's verdict (`waits_for_verdict`), since experience and
  learn-move prompts run before the result is set.
- **Enemy's choice:** read from `battlerActions[1]` / `moveSelected[1]` once the enemy's command
  state reaches 13 or 14.
- **Locked moves:** the strategy treats as unusable the moves `BattleSystem_CheckInvalidMoves`
  forbids: Disable, Torment, Taunt, Imprison, Gravity, Heal Block, Encore, Choice lock. This
  reuses the Generation 3 mechanism that fixed the Torment stall.
- **Strategy flags:** Stealth Rock, Toxic Spikes, Tailwind, Lucky Chant, Gravity, Trick Room,
  Heal Block, Embargo, Magnet Rise, Aqua Ring, Ingrain, and `weather == fog`.

### 3.7 Driving the menus: touch for choices, wait for text

Touch is the safest way to pick: the rectangles are fixed and there is no cursor state to track.
- FIGHT, then the move's rectangle.
- YES/NO at learn-move prompts:
  - "Forget a move?" → keep the old moves.
  - "Give up on the new move?" → yes.
- Text advances by itself in single-player battles. Otherwise a tap at y≈2 (no button there) or B
  advances it.

A menu is ready when all of these hold:
- the menu ID in the battle input struct says so: 1–4 for the action menu, 11 for moves, 14/15
  for learn-move;
- the controller is in the matching command state;
- the panel is not sliding;
- no button-press animation is running.

Game logic is 30 Hz, so presses are held at least 2 frames and released at least 2. The driver's
4-on/4-off taps already do this.

This needs one shared change: `emu::Buttons` (16 bits) becomes a 32-bit input word laid out the
way Super Shuckie lays out DS input. Game Boy and GBA keep their encodings through the existing
conversions; `RunRecord.inputs` becomes `u32`. The backend's menu presses return an input, which
may be a touch, instead of a button.

### 3.8 The damage calculator

Port Platinum's chain step for step. HGSS reuses it unchanged, since its arithmetic is identical:
- `BattleSystem_CalcMoveDamage`: power modifiers; the stat, item and ability modifiers in their
  exact order; stages through `sStatStageBoosts`; crits skipping the attacker's drops and the
  defender's boosts and both screens; burn; spread reduction; weather; Flash Fire; +2.
- Then crit ×2 (×3 with Sniper), Life Orb, Metronome (item), Me First.
- The roll.
- `BattleSystem_ApplyTypeChart`: STAB or Adaptability; the chart row by row with
  `BattleSystem_Divide`; Foresight/Scrappy at the 0xFE row; Iron Ball, Roost, Gravity and Miracle
  Eye; Filter/Solid Rock, Expert Belt, Tinted Lens.
- The resist berries applied when HP changes.

Because the roll comes before the chart, `DamageRange` takes each of the 16 rolled values through
the chart separately.

**Variable power, all from battle state** (the battler struct carries weight; effective speeds
include stages, items and abilities): Flail/Reversal, Return/Frustration, Hidden Power,
Eruption/Water Spout, Wring Out/Crush Grip, Gyro Ball, Low Kick/Grass Knot, Punishment, Trump
Card, Brine, Facade (still halved by burn), Weather Ball (including fog), Rollout/Ice Ball, Fury
Cutter, Natural Gift and Fling (item data), Smelling Salt/Wake-Up Slap, the doubled hits on Fly,
Dig, Dive and Minimize targets, and Reckless.

**Ranges:** Magnitude, Present, Psywave, Revenge/Avalanche/Payback/Assurance (×1 or ×2 depending
on turn order), and Pursuit (×2 if the target switches out).

**Fixed damage:** Dragon Rage, SonicBoom, Seismic Toss, Night Shade, Super Fang, Endeavor.

**No roll:** Spit Up (power 100 × Stockpile count, then the type chart).

**OHKO:** level difference, Sturdy, Lock-On/No Guard.

**Refused**, as in Generation 3: Counter, Mirror Coat and Metal Burst (damage taken this turn),
Bide (damage taken over two turns), Future Sight/Doom Desire (delayed), Beat Up (the whole party).

**Data from the ROM:** moves, species, items (through the ARM9 item table), trainers, and the type
chart, stage and crit tables from the battle overlay. HGSS's compressed overlays need the standard
backwards-LZ decompression.

### 3.9 Fixtures

Generation 4 cannot start a battle the way the Emerald fixture does (`CB2_InitBattle`): the field
must be torn down first, through the encounter task.

- **Bases:** your Platinum save states and saves (copied, read-only, into the git-ignored
  `tests\fixtures`; decision 3), `fixture --sav`, and a new game if mashing through the intro works
  as it did in Generation 3. Your patch already shortens the intro (title-screen and info-menu
  changes, Rowan's Poké Ball on any key, default names "Scott").
- **States from your replays:** a Super Shuckie replay holds keyframes (full states) and every
  input. Super Shuckie's own `supershuckie-replay-recorder` crate (by path, like `melonds-rs`)
  reads them, so playing a replay's inputs from the keyframe before a battle up to the battle's
  first turn gives a state at that battle with your real party. Your 26 Platinum and 4 HeartGold
  replays cover the gym leaders and other bosses of your solo runs. That is the best source for
  the calibration sweep and for real-battle tests.
- **Party writer:** Generation 4's 236-byte party format. Plaintext A,B,C,D in your builds,
  encrypted for unpatched ROMs, with the checksum and the stats (nature included) computed. Badges
  are bitmasks at known save offsets (Platinum one byte; HGSS Johto and Kanto).
- **Starting a trainer battle**, two ways:
  1. **Next to a real trainer:** put the player there through a proper warp path, then let the
     opener talk to them. This is the test Generation 3 ended with. Generation 4's counterpart of
     Generation 3's continue warp is investigated in Phase 5. Editing only the saved map position
     is not enough: Platinum's save also holds the current map's people (`MapObjectMan_SaveAll`).
  2. **Any trainer:** rewrite the battle's setup data on the first frame of any trainer battle
     (the battle reads it in its second state): trainer IDs, the trainer record and the enemy
     party. This needs our own copy of the game's party builder (PID from the trainer data and
     the LCG; IVs from `ivScale`; HGSS's gender and ability override), checked against parties
     the game built.

### 3.10 Speed

Estimated throughput, to be measured in Phase 0:
- melonDS at about 450–525 frames/s per thread, perhaps 550 with drawing skipped.
- 24 cores at about 17× one thread (Crystal's measured scaling) gives roughly 8,000–9,500
  frames/s. Each DS core also runs its own 3D render thread, so the scaling may be lower.
- A six-Pokémon battle at 30 Hz logic with fast text (one character per logic frame) is perhaps
  10,000–20,000 frames.
- So roughly 0.4–1 battle/s, or 20–40 minutes per 1,000 battles.

The levers, all timing-only:
- **Random waits:** none (§3.3).
- **Turbo (opt-in):** instant text and faster HP bars as in-memory patches. In Generation 4 timing
  cannot touch the RNG, so this is safer than on the Game Boy. It still must keep the win rate
  inside normal mode's interval, and replays need it off. Built only if it comes out clean
  (decision 5).
- **Threads:** as many as memory allows.

Long runs that use every core happen only between 2am and 6am (decision 6).

### 3.11 Replays and the viewer

- **Export:**
  - header: console 5, the melonDS core name, `rom_name` and `rom_filename` both with the
    extension (as Super Shuckie writes them), BIOS checksum zeros;
  - 32-bit input packets (0x83), with the keyframe's 4-byte input field.
- **Size:** a raw keyframe makes each replay about 20 MB. Writing it as a zstd blob, as Super
  Shuckie does, gives about 2 MB (optional).
- **Verification:** the Generation 3 cross-check again: play the export through Super Shuckie's
  own `melonds-rs` and compare RAM to the end, on a fresh core and on a warm one.
- **Viewer:** both screens stacked, scaled up.

## 4. Architecture changes

```
crates/
  emu/       + nds.rs: melonds-rs behind Machine; wider input word; state identification
             (MELN sections → main RAM → ROM header copy → game code)
  gen4/      new: nitro (NitroFS, NARC, overlay table, backwards LZ), msg (bank decryption,
             charmap), syms (overlay-aware), rom (tables), mon (Gen 4 party format, codec
             detection), addrs, state (pointer chain, battlers, context), screen (menu IDs,
             touch rectangles), damage, fixture
  sim/       + gen4.rs backend; MachineKind::Nds; GameKind gains Diamond, Pearl, Platinum,
             HeartGold, SoulSilver (detected from the NDS header's game code); input word in
             runs and replays; ReplayFormat with 4-byte input
  strategy/  new flags and fog
  cli, gui/  NDS paths (no boot ROM), viewer with two screens
syms/        platinum-v6.syms, heartgold-v6.syms (+ unpatched builds later)
```

Shared-code changes keep Crystal, Generation 1 and Generation 3 bit-identical, checked as in the
Generation 3 work: Crystal against its 960-battle baseline, Generations 1 and 3 against baselines
recorded before the change.

## 5. Phases

Each phase ends with something runnable and an acceptance check. Checks that need long all-core
runs (Phase 2's 1,000 runs, Phase 4's sweep, Phase 8's comparisons, the full test suite) run
between 2am and 6am.

**Phase 0 — Spike and measurements (Platinum).**
Link `melonds-rs`, boot `4-Platinum v6.nds` headless, load your `quick-1.save_state`, play
frames. Measure:
- frames/s with drawing on and off;
- state save and load time;
- core creation time and memory per core;
- many cores on many threads at once, which Super Shuckie has not tested (results must match
  single-core runs);
- the fresh-vs-warm question (§3.2);
- frames per battle with your options.

Read the BattleSystem through the pointer chain in a real battle.
*Accept:* the state loads and plays; the numbers above recorded; the per-run core decision made
on data; the throughput estimate in §3.10 replaced with a measured one.

*Results so far (2026-10-03, scratch program `nds_spike` on `melonds-rs` + Super Shuckie's
replay crate, built offline in 9 s with MSYS2's toolchain):*
- Your `quick-1`/`quick-2` states load; the header copy reads `POKEMON PL`/`CPUE`, and
  `gPatchVersion` reads version 5. Both states are on the overworld (`sFieldSystem` → no child
  application). Both screens render headlessly to PNG.
- Per core: created in about 110 ms, 221 MiB private memory. Saving a state takes 4 ms, loading
  one 13 ms.
- Determinism on Platinum: two fresh cores, and a fresh and a warm core (one that played 2,000
  other frames first), are identical over 3,000 frames. No byte of main RAM, shared WRAM or ARM7
  WRAM differs right after the load. 4 cores on 4 threads match the single run. HeartGold's
  9-byte leak is still to be checked in Phase 6. **Decision: reuse cores, as on the GBA.**
- Your replays play back exactly. Playing the recorded inputs from a keyframe matched each later
  keyframe's 4 MiB of main RAM byte for byte (5 of 5). Replays also contain `WriteMemory` packets:
  your tooling writes `stpVars.starterSpecies` (0x021C3E58) every frame, applied as Super Shuckie
  does.
- Battle-start states come straight out of replays: `p-wormadam-line-roark` yields the Rival
  battle (trainer 248) at the first turn's command selection, with Burmy L12 vs Starly L7. That
  battle took you 19,300 frames for 11 turns.
- Speed (daytime, PC in use): 340 frames/s on the overworld, 440–480 in battle, one thread.
- Speed (2026-10-04, 2:05am, PC idle; 19,440 frames of your Rival battle per thread from your
  replay, both screens drawn as in Super Shuckie, the end state identical on every thread):

  | Threads | EcoQoS opt-out | Per thread (frames/s) | Total (frames/s) |
  |---|---|---|---|
  | 1 | no | 460 | 458 |
  | 1 | yes | 482 | 480 |
  | 12 | yes | 427–443 | 5,090 |
  | 24 | no | 303–342 | 7,064 |
  | 24 | yes | 297–345 | 7,063 |

  All 24 threads give 15.4 times one thread (the 16 efficiency cores run each core at about 70%
  of a performance core's speed). The opt-out helps one thread by 5% and makes no difference
  when every core is busy, so the simulator does without it. The simulator draws nothing, which
  is faster: one thread played your Rival battle at 0.18 battles/s (4,015 frames each, about 720
  frames/s) and Bugsy at 0.34 battles/s (2,013 frames each, about 680 frames/s), while the night's
  tests had the other cores busy. The all-core battle speed was not measured (the job was
  stopped with the others).

**Phase 1 — Game knowledge (Platinum).**
Overlay-aware symbols, NitroFS/NARC/message readers, ROM tables, the party format, the battle
state reader, `inspect`.
*Accept:* `inspect` on your state matches the screen (both parties, moves, PP, stats); table
sanity checks (POUND, BULBASAUR's base stats, MASTER BALL, NORMAL) pass.

**Phase 2 — Driver.**
Snapshot rule (`totalTurns == 0` and the controller at command selection before the AI runs),
touch menus, learn-move prompts, verdict wait, turn counter, enemy choice, locked moves.
*Accept:* 1,000 consecutive runs of a real battle end in a win or loss with zero stalls.

**Phase 3 — Randomness.**
Authentic seeding (LCG + Quick Claw rolls), ideal per-frame reseeding, the analytic Thunder test,
`--compare-modes`, determinism by seed (including fresh vs warm cores).
*Accept:* Thunder's hit rate is 70.02% within its interval in both modes; same seed and index
replay bit for bit on another core; the same seed gives the same battle whatever the waits.

**Phase 4 — Damage calculator and calibration.**
The port in §3.8; frame-boundary calibration with roll matching (§3.4).
*Accept:* zero mismatches over a trainer sweep like Generation 3's (gym leaders, the Elite Four,
Cynthia, Galactic bosses), covering both sides' moves, items, abilities, weather and screens;
crit rates and roll uniformity pass.

**Phase 5 — Fixtures.**
Party writer, badges, battle starter (§3.9), `fixture --sav/--base/--mon/--trainer/--badges`.
*Accept:* the emulator tests build their own battles; a state next to a trainer starts the battle
through the opener; `--trainer` reaches an arbitrary trainer with a party identical to the one
the game builds.

**Phase 6 — HeartGold.**
Symbols, ROM reading through its compressed ARM9 and overlays, the shared offsets checked in RAM,
and the HGSS differences:
- controller enum +1 from 21;
- Bug Contest menus 19–20;
- the party builder's gender and ability override and friendship;
- the AI overlay swap;
- two badge sets.

Then the whole Phase 1–5 test battery.
*Accept:* the same acceptance checks as Platinum.

**Phase 7 — Replays, viewer, GUI, docs.**
NDS replay export and its cross-check against Super Shuckie's `melonds-rs` (warm core included),
the two-screen viewer, README and `docs/verification.md`.
*Accept:* an exported battle plays to identical RAM in Super Shuckie's wrapper.

**Phase 8 — Speed.**
Turbo patches (opt-in), thread count against memory.
*Accept:* measured speed-up; turbo's win rate inside normal mode's 95% interval on three
battles, or it is not shipped.

**Phase 9 — More ROMs.**
SoulSilver and unpatched Platinum (encrypted parties, symbols from the pret builds on disk,
identity by code hashes). Diamond and Pearl wait until you want them (decision 2).

The largest phases are 1 (file formats), 4 (the calculator has many more modifiers than Generation
3) and 5 (starting battles).

## 6. Testing

- **Unit:** NARC, message decryption, backwards LZ, the party codec (encrypted and plain),
  charmap, overlay-aware symbols, menu rectangles, input encoding.
- **Emulator tests** for each game, as in Generation 3; fixtures built by the tests, skipped if a
  ROM is missing:
  - the analytic test in both modes;
  - determinism, with fresh and warm cores;
  - 96 battles without a stall and zero calculator mismatches;
  - `inspect`/validation;
  - a run replayed from its inputs alone;
  - the overworld opener;
  - continuing a battery save.
- **Cross-checks:** exported replays through Super Shuckie's own `melonds-rs`; PokeAByte's mapper
  offsets compared with what the tool reads.
- **Regression:** the Crystal, Generation 1 and Generation 3 suites and baselines.

## 7. Risks

| Risk | Mitigation |
|---|---|
| Throughput about 5× lower than the GBA | Zero waits, skipped drawing, opt-in turbo; Phase 0 measures first |
| Warm-core state makes runs depend on their predecessor | Phase 0 test; fresh core per run if needed |
| Frame-boundary calibration misses state that changes within the frame | Roll matching against the LCG; fallbacks: a logging patch in RAM, then an execute hook in our own melonDS build cross-checked against Super Shuckie's |
| HeartGold's controllers and AI are still mostly assembly | Platinum first; offsets confirmed by disassembly (already done for the key ones) and by reading RAM |
| The heap pointer chain differs in some state (sub-menus swap overlays) | Check overlay ID and process state every read; fail with a clear message rather than read garbage |
| Starting arbitrary trainer battles is harder than on the GBA | Real states first; a real trainer next to the player; setup-data rewrite verified against game-built parties |
| Doubles and tag battles are common in Generation 4 | Refused clearly, as in Generation 3 |
| Diamond/Pearl have no decomp here | Deferred (decision 2) |
| 24 cores × an estimated 200 MiB | Fits easily in 63 GiB; thread count configurable |
| Many DS cores on many threads is untested in Super Shuckie | Phase 0 runs them all at once and compares with single-core results |

## 8. Things found along the way (for your other tools)

- `stp-pokeheartgold\docs\battle_flags_ram_map.md` has two wrong offsets: FieldConditions starts
  at ctx+0x184 (not +0x18C), and the SideConditions timers at ctx+0x1C4 (not +0x1CC). The doc's
  own weather-count address implies +0x184.
- PokeAByte ST mappers:
  - the HGSS mapper reads `opponent_2`'s active Pokémon from a Platinum offset (`0x54598+576`);
  - Platinum's `opponent_2.enemy_bar_synced_hp` duplicates the ally's address;
  - the "turn_counter" at battle +0x7C is a times-damaged field, not a turn count;
  - Platinum's `testing_props` put `battleType`/`battleCtx` at 0x34/0x38 (the struct has 0x2C/0x30);
  - `ST\gen4\patch_versions.json` is shared by both export scripts, so the last one run wins (it
    currently holds HeartGold's).
- stp-pokeplatinum: the released v6 ROM embeds version 5 (built four minutes before the bump);
  rebuilding HEAD gives a different SHA-1. The struct field `unk_2444` in `battle_system.h` is
  really the RNG at +0x2448.
- The real play data is under `supershuckie 2\UserData`. The `A:\Programs\supershuckie\UserData`
  Generation 4 folders look like test copies; their v5 and v6 saves are blank.
- `data_objects`: the Platinum and Diamond/Pearl trainer files predate the HeartGold/SoulSilver
  regeneration, whose script says the old file had wrong natures, so they may have the same
  problem.

## 9. Decisions (answered 2026-10-03)

1. **Order:** Platinum, then HeartGold, then SoulSilver and unpatched Platinum. *Agreed.*
2. **Diamond/Pearl:** *not yet.* There is no decomp on this PC. The public pret `pokediamond` (both
   games) would have to be cloned and built to get symbols, and whether it matches your rev 5
   dumps is unchecked. Your PokeAByte mappers include an ST Diamond/Pearl mapper, but no matching
   ROM is on this PC.
3. **Test bases:** *yes.* Copy your Platinum states and saves into the git-ignored
   `tests\fixtures`, or make states from your replay files where needed (§3.9).
4. **Waits:** before each turn's menu press the simulator waits a random 0–120 frames
   (`--max-delay`), which on the Game Boy and GBA spreads presses over the RNG states real players
   hit. In Generation 4 timing cannot change the battle's random numbers, so the waits only make
   battles longer. *Recommended, and the default unless you say otherwise:* no waits for
   Generation 4, `--max-delay` still available, and a test that waits change nothing.
5. **Turbo:** *yes, if it comes out clean;* if it would be janky, it is not built (Phase 8).
6. **Long runs:** *only between 2am and 6am.* The rest of the time, work stays headless: builds,
   short checks and a few threads.

## 10. Progress

**2026-10-03, evening (built and checked by day; long runs scheduled for 2am-6am):**

- **Phase 0 (spike)** done; results under Phase 0.
- **Phase 1 (game knowledge)** done for Platinum and HeartGold:
  - `crates/gen4`: NitroFS, NARC, the ARM9 and overlays with backward-LZ decompression (HeartGold's
    are compressed), message banks with the 9-bit trainer names, an overlay-aware symbol list
    (`syms/nds_syms.py`, from the build's xMAP: `syms/platinum-v6.syms`, `syms/heartgold-v6.syms`),
    ROM tables, the party format (plain and encrypted), the battle state.
  - `emu::nds::Nds` on Super Shuckie's own `melonds-rs`. `emu::Buttons` is now 32 bits: X, Y and the
    touch screen in Super Shuckie's DS layout; Game Boy and GBA encodings are unchanged.
  - `inspect` works on both games.
- **States from your replays:** `battlesim battles --replay FILE [--save DIR]` lists (and saves)
  every trainer battle in a replay; `battlesim from-replay --replay FILE --trainer N --out FILE`
  saves one. Playback reproduces the recording exactly (checked against its keyframes).
- **Phase 2 (driver)** works on both games. Menus are answered on the touch screen; the snapshot
  comes before the enemy AI's turn-1 choice. A switch's half-done frame is read from the party,
  not the battler. Real battles run to a win or a loss.
- **Phase 3 (randomness):**
  - Authentic seeding: the battle LCG plus Quick Claw's rolls. Ideal mode: a fresh seed every
    frame.
  - Same seed and index give the same battle, across threads and reused cores.
  - The analytic Thunder test passes in both modes (400 battles each).
  - Waits of 0 or 300 frames give identical battles.
  - Generation 4 defaults to no menu waits (decision 4).
- **Phase 4 (calculator):** `gen4::damage` ports Platinum's formula, roll and type chart. It is
  calibrated frame by frame against the game: Platinum's Rival battle 354/354 hits, HeartGold's
  Bugsy 157/157, 0 mismatches. Crit rates per stage and the roll's uniformity pass.
- **Phase 7 (replays):** a simulated battle exported as a Super Shuckie replay reads back with
  Super Shuckie's own replay reader and plays to byte-identical RAM.

**Scheduled for 2:05am-6am:** speed with 1/12/24 threads (and the EcoQoS opt-out); the full
Generation 4 tests (analytic at 3,000 battles per mode); the calibration sweep over every trainer
battle of your Torterra and Meganium runs; 1,000 battles each without a stall; the Generation 1-3
suite (regression check for the shared changes). Then `fixture` against every single-battle
trainer of all four DS ROMs, and the Generation 1-3 suite once more on the 1:49am build. All
stop at 5:55am.

**Later that night (before 2am):**
- **Send-in order** after a knockout: `BattleAI_PostKOSwitchIn` ported. First the Pokémon with a
  super effective move on yours whose types score best (with the game's byte overflow), then a
  damage estimate that depends on the battle. Checked on real battles: Wake sends Floatzel (Ice
  Fang) after Gyarados, Gardenia sends Roserade (Poison Sting) after Turtwig, in every run.
- **Strategy conditions:** `stealth_rock`, `toxic_spikes`, `tailwind`, `lucky_chant`, `gravity`,
  `trick_room`, `heal_block`, `embargo`, `magnet_rise`, `aqua_ring`, `ingrain`, `taunted`, and
  `weather == fog`.
- **Reused cores:** a fresh core and one that played three other battles first end the same
  battle with identical main RAM, on HeartGold and Platinum. HeartGold's 9-byte leak does not
  show here.
- **Battle states for the sweep:** every trainer battle of your Torterra run (122, up to Cynthia)
  and your Meganium run (158), in the git-ignored `tests/fixtures/gen4`.
- **Viewer:** checkpoints every 600 frames for 20 MB states (every 120 before), about 3 GB less
  memory on a long battle.
- **Turbo (Phase 8): not built.** With instant battle text (the battle's text-speed function
  returning `TEXT_SPEED_INSTANT`) every battle hung in turn 1. The likely cause: an instant printer
  returns ID 8, one past the printer table, and the battle waits until `sTextPrinterTasks[8]` is
  empty. A clean turbo would need more patches (the printer and every wait on it); by decision 5
  it is left out.

**Phase 5 (fixtures), 2026-10-04 1-2am:** `fixture` works for Platinum and HeartGold.
- **Bases:** a new game from power-on (the intros are driven by their state: Platinum's info menu
  by DOWN to "No info needed", Rowan's Poké Ball by a touch, HeartGold's info menu by a touch on
  NO INFO NEEDED, the naming screens by A, START, A), your battery saves (CONTINUE; START closes
  Platinum's journal; a blank save is refused), or an overworld state.
- **Party writer:** the 236-byte format, plain for your builds and encrypted for the originals,
  with the checksum and stats. The stat formula matches all 730 trainer Pokémon in the 283 battle
  states (your own Pokémon differ only where EVs were gained since the last level-up, which the
  game does not recompute until then).
- **Trainer battles:** not by rewriting the battle's setup data (the plan's way 2), which would
  have needed our own copy of the party builder. Instead the field's trainer-sight check (called
  every frame the player is free) is replaced for one frame by a 112-byte Thumb routine making
  `Encounter_NewVsTrainer`'s calls (setup data, `Trainer_Encounter`, the encounter task) and
  returning TRUE as if a trainer had seen the player. So the game builds the trainer's party
  itself, and the original code is back before the state is saved. Double-battle trainers are
  refused.
- **Checked:** new game and battery save, both games: the trainer's party as in the ROM, ours as
  specified (stats from the formula), badges set, battles won to the end with the calculator
  matching every hit (Empoleon vs Roark, Quilava vs Falkner). Every single-battle trainer in the
  ROMs set up by `fixture` on a new game: Platinum 899 and HeartGold 712, all starting with the
  ROM's party (0 failures, 11 minutes on 4 threads).

**Phase 9 (more ROMs), 2026-10-04 1:30am:** SoulSilver and the original Platinum run.
- **Symbols:** `syms/soulsilver.syms` and `syms/platinum.syms` from the pret builds on this PC.
  Compared file by file: pret's SoulSilver has the same ARM9, ARM7, 129 overlays and 513 files as
  your cartridge (the ROM files differ only outside them); pret's Platinum (revision 1) differs
  from your revision 0 only in overlay 94 (the GTS), same size and address.
- **Which ROM:** both Platinums are `CPUE`, so a state picks the ROM whose cartridge header is the
  copy in its RAM; `--game platinum` without a state means v6, `--rom` the original.
- **Checked:** new games through the original intros (Rowan's touch-screen Poké Ball, both
  naming screens), fixtures with encrypted Pokémon data, the trainer's party as in the ROM, and
  the calculator against the game: SoulSilver 59/59 hits, original Platinum 48/48.
- The original HeartGold has no matching build on this PC; Diamond/Pearl wait (decision 2).

**Viewer (2026-10-04, 1:45am):** its player is now tested without a window (`cargo test -p
gui`): on your Rival battle, seeks (around checkpoints, back and forth) must show exactly the
frames of a straight playback. That found a bug: melonDS draws the 3D layer a frame late, so the
frame right after a restored checkpoint lacked the battle Pokémon (2,412 pixels off). Seeks now
restore a checkpoint at least two frames back, and every frame matches.

**The night of 2026-10-04:** the benchmark, the Generation 4 tests (analytic at 3,000 battles per
mode: authentic 69.40%, ideal 69.57%, expected 70.02%), the Generation 1-3 suite (27 of 27) and
2,000 battles without a stall all passed. Then the calibration sweep's process grew to 23 GB in
six minutes (27 battle states done, 7,640 hits, 0 mismatched), and Claude Code stopped the night
jobs for low memory; their scripts outlived the stop and were ended by hand.
- **Cause:** a melonDS bug. Each core takes one of four static 32 MB slices of JIT code memory
  (even with the JIT off); any further core gets a `VirtualAlloc`'d slice, which
  `ARMJIT_Global::FreeCodeMem` returns with `VirtualFree(ptr, size, MEM_RELEASE |
  MEM_DECOMMIT)`, a call Windows refuses. So every core destroyed while more than four exist
  leaks 32 MB: measured exactly 32 MB per round for each core beyond the fourth (5 cores 32 MB, 6
  64 MB, 8 128 MB), whether on plain threads or rayon, fresh or reused. Super Shuckie runs one core
  and never meets it; the simulator's runner made 24 cores per call.
- **Fix (ours; melonDS is Super Shuckie's and stays untouched):** the Generation 4 backend keeps
  its cores in a pool and hands them out again instead of destroying them (`PooledNds`). A state
  load replaces everything, the cartridge's save memory included, and reused cores were already
  shown to play like fresh ones. After the fix, repeated `calibrate` calls stay flat (6 threads:
  1,864 MB every round; before, +64 MB a round), and a walk through 20 battle states levels off
  at 2,024 MB.
- **To rerun when you say so:** the calibration sweep, `fixture` against every trainer of the
  four ROMs, the Generation 1-3 suite on the current build, and the all-core speed of two battles.

**Not done yet:**
- The viewer's window itself has not been looked at (no GUI runs while you use the PC).
- Diamond/Pearl (not yet, decision 2).
