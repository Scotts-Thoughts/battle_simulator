//! `battlesim`: play a strategy against a trainer thousands of times in the real game.

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueEnum};
use emu::Buttons;
use sim::backend::{BattleInfo, FixtureSpec};
use sim::calibrate;
use sim::driver::{Driver, Outcome, RngMode, RunConfig, RunRecord};
use sim::game::{Game, GameKind, GamePaths};
use sim::prepare::{Prepared, SetupOptions, prepare};
use sim::runner::{Progress, Runner, StopRule};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

#[derive(Parser)]
#[command(
    name = "battlesim",
    version,
    about = "Simulate a Pokémon trainer battle (Red, Blue, Yellow, Crystal, Emerald, FireRed, Platinum, HeartGold) thousands of times with a fixed strategy"
)]
struct Cli {
    #[command(flatten)]
    game: GameArgs,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args)]
struct GameArgs {
    /// The game (red, blue, yellow, crystal, emerald, firered, platinum, heartgold, soulsilver).
    /// Normally detected from the save state; needed only for `fixture` or a state that does not
    /// say.
    #[arg(long, global = true)]
    game: Option<String>,
    /// The ROM (never modified). Default: the one the save state or replay was made on, out of
    /// the ROM folders.
    #[arg(long, global = true)]
    rom: Option<PathBuf>,
    /// The symbols of the build that made the ROM (.sym for Game Boy games; for the others the
    /// list `battlesim syms` makes from the .elf or .xMAP). Default: the ROM's own (built in,
    /// your hack's, or borrowed; see `battlesim roms`).
    #[arg(long, global = true)]
    sym: Option<PathBuf>,
    /// Game Boy Color boot ROM (Super Shuckie's).
    #[arg(long, global = true)]
    boot_rom: Option<PathBuf>,
    /// A folder of ROMs to find the save state's ROM in (subfolders included; repeat for
    /// several). Default: the folders set in the app (Settings → ROMs).
    #[arg(long, global = true)]
    roms: Vec<PathBuf>,
}

#[derive(Args, Clone)]
struct SetupArgs {
    /// Super Shuckie save state, standing next to (facing) the trainer.
    #[arg(long)]
    state: PathBuf,
    /// Keep the game's own text speed and animation settings (slower; same outcomes).
    #[arg(long)]
    no_fast: bool,
    /// Buttons pressed to start the battle, comma-separated (default: a).
    #[arg(long, default_value = "a")]
    opener: String,
    /// Your Pokémon's experience points (within its level; `inspect` shows the range).
    #[arg(long)]
    exp: Option<u32>,
}

#[derive(Copy, Clone, ValueEnum)]
enum Mode {
    Authentic,
    Ideal,
    /// Red, Blue, Yellow, Crystal: every battle `Random` call returns the next value of a host stream (what the native
    /// engine is checked against; otherwise the same as ideal).
    Parity,
}

#[derive(Args, Clone)]
struct RunArgs {
    #[command(flatten)]
    setup: SetupArgs,
    /// The strategy file (.strat).
    #[arg(long)]
    strategy: PathBuf,
    /// Master seed; any run can be replayed from (seed, run index).
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// How randomness is injected (see README). Giving one plays `run` and `replay` on the
    /// emulator; without one they use the native engine (authentic on the emulator with
    /// --emulator or --accurate-time).
    #[arg(long, value_enum)]
    mode: Option<Mode>,
    /// Per-run frame cap; a run that hits it is reported as stalled.
    #[arg(long, default_value_t = 200_000)]
    max_frames: u64,
    /// Per-run turn cap.
    #[arg(long, default_value_t = 300)]
    max_turns: u32,
    /// Experimental: cut the game's fixed delays to one frame (faster; see README).
    #[arg(long)]
    turbo: bool,
    /// Longest random wait at each menu in authentic mode, in frames (default 120; none in Generation 4, whose battle RNG ignores time).
    #[arg(long)]
    max_delay: Option<u16>,
    /// Accurate time accounting: time battles as played (the game's own text speed, wins until
    /// the "defeated" message, no turbo) and report the expected time to win, resets included.
    #[arg(long)]
    accurate_time: bool,
    /// With --accurate-time: seconds a reset takes (power on to the battle's first turn), for a
    /// state saved in battle; a state in front of the trainer has it measured.
    #[arg(long)]
    reset_seconds: Option<f64>,
    /// Play battles on the native engine instead of the emulator (much faster; parity RNG mode,
    /// which is ideal mode's statistics). Battles it does not cover yet are played on the
    /// emulator, the same battles. The default for `run` and `replay` unless --mode,
    /// --emulator or --accurate-time is given.
    #[arg(long, conflicts_with = "emulator")]
    native: bool,
    /// `run` and `replay`: play on the emulator (authentic mode unless --mode says otherwise)
    /// instead of the native engine.
    #[arg(long)]
    emulator: bool,
}

impl RunArgs {
    /// `run` and `replay` play on the native engine unless told otherwise: a mode named, the
    /// emulator asked for, or accurate time accounting (which times the emulator's frames).
    fn default_to_native(&mut self) {
        if self.mode.is_none() && !self.emulator && !self.accurate_time {
            self.native = true;
        }
    }
}

#[derive(Subcommand)]
enum Cmd {
    /// Show what the tool sees in a save state: your Pokémon, the trainer and their party.
    Inspect {
        #[command(flatten)]
        setup: SetupArgs,
    },
    /// Check a strategy against a save state without running it.
    Check {
        #[command(flatten)]
        setup: SetupArgs,
        #[arg(long)]
        strategy: PathBuf,
    },
    /// Simulate many battles and report the win rate.
    Run {
        #[command(flatten)]
        run: RunArgs,
        /// Number of battles (with --until-ci: the most to run).
        #[arg(long, default_value_t = 1000)]
        runs: u64,
        /// Stop once the 95% interval is narrower than ± this many percentage points.
        #[arg(long)]
        until_ci: Option<f64>,
        /// Worker threads (default: all logical cores).
        #[arg(long)]
        threads: Option<usize>,
        /// Write every run record as JSON here.
        #[arg(long)]
        json: Option<PathBuf>,
        /// Write one line per run as CSV here.
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Keep per-turn logs in the JSON output.
        #[arg(long)]
        logs: bool,
    },
    /// Re-run one battle exactly and print its turn log.
    Replay {
        #[command(flatten)]
        run: RunArgs,
        /// Run index to replay (as listed by `run --json`).
        #[arg(long)]
        index: u64,
        /// Open a window and watch it (needs battlesim-gui next to this program).
        #[arg(long)]
        watch: bool,
        /// With --watch: fill in this turn in the window's Turn box (Go jumps there). Playback
        /// always starts at the battle's first frame.
        #[arg(long)]
        turn: Option<u32>,
        /// Write the battle as a Super Shuckie replay file (authentic RNG, turbo off).
        #[arg(long)]
        export_shuckie: Option<PathBuf>,
        /// Write the battle as an MP4 (needs ffmpeg; any game and RNG mode, no sound).
        #[arg(long)]
        export_video: Option<PathBuf>,
        /// With --export-video: the video's speed.
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=16))]
        video_speed: u32,
        /// With --export-video: only the turns from A to B.
        #[arg(long, num_args = 2, value_names = ["A", "B"])]
        video_turns: Option<Vec<u32>>,
    },
    /// Red, Blue, Yellow, Crystal (and Generation 4): play battles both on the emulator (parity mode) and on the native engine from the
    /// same random stream, and report where they differ (PLAN-native-gen2.md).
    NativeCheck {
        #[command(flatten)]
        run: RunArgs,
        #[arg(long, default_value_t = 100)]
        runs: u64,
        /// The first run index.
        #[arg(long, default_value_t = 0)]
        first: u64,
        #[arg(long)]
        threads: Option<usize>,
    },
    /// Check the damage calculator against the game hit by hit, and the RNG modes statistically.
    Calibrate {
        #[command(flatten)]
        run: RunArgs,
        #[arg(long, default_value_t = 500)]
        runs: u64,
        #[arg(long)]
        threads: Option<usize>,
        /// Also run ideal mode and compare the enemy AI's choices between the modes.
        #[arg(long)]
        compare_modes: bool,
    },
    /// Make a test save state without playing (development and testing). Pick the game with --game.
    Fixture {
        /// Battery save to continue from (otherwise a new game is started).
        #[arg(long)]
        sav: Option<PathBuf>,
        /// An overworld save state to start from instead (skips the new game).
        #[arg(long)]
        base: Option<PathBuf>,
        /// Replace the party: SPECIES:LEVEL:MOVE,MOVE,...[:ITEM[:HP[:STATUS]]]; repeat for more.
        #[arg(long)]
        mon: Vec<String>,
        /// Queue a battle with this trainer: by name (RED, ROXANNE), CLASS:ID (Game Boy games) or number (Game Boy Advance and Nintendo DS games).
        #[arg(long)]
        trainer: Option<String>,
        /// Give every badge.
        #[arg(long)]
        badges: bool,
        /// Give the first N badges and no others (Crystal, HeartGold, SoulSilver: 9-16 adds Kanto's).
        #[arg(long, value_name = "N")]
        badge_count: Option<u8>,
        /// The machine for a new game: cgb (Super Shuckie's "always Game Boy Color"), dmg or sgb2.
        #[arg(long, default_value = "cgb")]
        model: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// List the trainers in the ROM's party data (CLASS:ID for `fixture --trainer`). Pick the game
    /// with --game.
    Trainers {
        /// Only trainers whose class or party mentions this.
        filter: Option<String>,
    },
    /// List the trainer battles in a Super Shuckie replay, for `from-replay` (major battles
    /// marked as the router colours them).
    Battles {
        /// The replay file.
        #[arg(long)]
        replay: PathBuf,
        /// Also save every battle's start state into this folder (trainer-ID[-N].save_state).
        #[arg(long)]
        save: Option<PathBuf>,
    },
    /// Set a battle up from an XP router route: find the route's battle for this save state, put
    /// your Pokémon as the route has it there, and write a strategy from the route's plan (setup
    /// moves, highlighted moves in order, then `best`). With --runs, also run it.
    Route {
        #[command(flatten)]
        setup: SetupArgs,
        /// The route file (the router's saved_routes folder).
        #[arg(long)]
        route: PathBuf,
        /// Which of the route's battles with this party (1 = the first), for rematches.
        #[arg(long, default_value_t = 1)]
        nth: usize,
        /// Write the strategy here.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Run this many battles with it.
        #[arg(long)]
        runs: Option<u64>,
        #[arg(long)]
        threads: Option<usize>,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Make a save state at the start of a trainer battle in a Super Shuckie replay, exactly as
    /// you played up to it: your party, your items, the trainer's real party.
    FromReplay {
        /// The trainer, as `battles` lists it (a number, or CLASS:ID on the Game Boy).
        #[arg(long)]
        trainer: String,
        /// The replay file.
        #[arg(long)]
        replay: PathBuf,
        /// Which battle against that trainer, if the replay has several (1 = the first).
        #[arg(long, default_value_t = 1)]
        nth: usize,
        /// Where to write the save state.
        #[arg(long)]
        out: PathBuf,
    },
    /// Make the symbol list of a decomp build: from a Game Boy Advance build's .elf, or a
    /// Nintendo DS build's linker map (main.nef.xMAP / main.elf.xMAP).
    Syms {
        /// The .elf or .xMAP.
        input: PathBuf,
        /// Where to write the symbol list (.syms).
        out: PathBuf,
    },
    /// List the ROMs in the ROM folders, and where each one's symbols come from.
    Roms,
    /// Add a build of your own hack: its ROM and, from the same build, the .sym (Game Boy), the
    /// .elf (Game Boy Advance) or the linker map main.nef.xMAP / main.elf.xMAP (Nintendo DS).
    AddHack {
        /// The ROM the build made.
        rom: PathBuf,
        /// The .sym, .elf or .xMAP from the same build.
        build: PathBuf,
        /// A name for it (default: the ROM's file name).
        #[arg(long, default_value = "")]
        name: String,
    },
    /// Remake syms/fingerprints.txt from the shipped ROMs in the ROM folders (after adding a
    /// ROM to KNOWN_ROMS).
    Fingerprints,
}

fn main() {
    if let Err(e) = real_main() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn game_kind(g: &GameArgs) -> Result<Option<GameKind>> {
    g.game
        .as_deref()
        .map(|n| {
            GameKind::parse(n)
                .ok_or_else(|| anyhow::anyhow!("unknown game `{n}` (red, blue, yellow, crystal, emerald, firered, platinum, heartgold, soulsilver)"))
        })
        .transpose()
}

/// Work out the ROM and symbols (from the arguments, else from the save state) and load the game.
fn load_game(g: &GameArgs, state: Option<&[u8]>) -> Result<Game> {
    let paths = GamePaths::resolve(game_kind(g)?, g.rom.clone(), g.sym.clone(), g.boot_rom.clone(), state)?;
    let game = Game::load(&paths)?;
    if let Some(state) = state
        && let Some(kind) = GameKind::of_state(state)
        && kind != game.kind
    {
        bail!("the save state is for {}, but {} is {}", kind.title(), paths.rom.display(), game.kind.title());
    }
    Ok(game)
}

fn setup_options(s: &SetupArgs) -> Result<SetupOptions> {
    let opener = s
        .opener
        .split(',')
        .map(|b| Buttons::parse(b.trim()).ok_or_else(|| anyhow::anyhow!("unknown button `{b}` in --opener")))
        .collect::<Result<Vec<_>>>()?;
    Ok(SetupOptions { fast: !s.no_fast, opener, ..Default::default() })
}

fn load_prepared(game: &Game, s: &SetupArgs) -> Result<Prepared> {
    let state = sim::read_state(&s.state)?;
    let mut opts = setup_options(s)?;
    let mut p = prepare(game, &state, &opts).with_context(|| format!("preparing {}", s.state.display()))?;
    if let Some(exp) = s.exp {
        let Some(mut cfg) = p.lead.clone() else { bail!("--exp: this state's Pokémon cannot be changed") };
        if let Some((lo, hi)) = game.backend.exp_range(cfg.species, cfg.form, cfg.level)
            && !(lo..=hi).contains(&exp)
        {
            bail!("--exp {exp}: a level {} {} has {lo} to {hi}", cfg.level, game.data.species_name(cfg.species));
        }
        cfg.exp = Some(exp);
        opts.mon = Some(cfg);
        p = prepare(game, &state, &opts).with_context(|| format!("preparing {}", s.state.display()))?;
    }
    if p.started_mid_battle {
        eprintln!(
            "note: this state was saved during the battle, so the enemy's first move is already chosen and \
             the same in every run. Save next to the trainer instead for a fair first turn."
        );
    }
    Ok(p)
}

fn mv(game: &Game, id: u16) -> &str {
    if id == 0 { "-" } else { game.data.move_name(id) }
}

fn print_battle(game: &Game, info: &BattleInfo) {
    println!("Game: {} ({})", info.game, game.paths.rom.display());
    println!(
        "Trainer: {} {} (class {}, id {})",
        info.class_name, info.trainer_name, info.trainer_class, info.trainer_id
    );
    for (i, m) in info.foe_party.iter().enumerate() {
        let moves: Vec<&str> = m.moves.iter().filter(|&&x| x != 0).map(|&x| mv(game, x)).collect();
        println!(
            "  #{} {:<10} L{:<3} HP {:>3}  {}{}",
            i + 1,
            m.species_name,
            m.level,
            m.max_hp,
            moves.join(", "),
            if m.item != 0 { format!("  @ {}", game.data.item_name(m.item)) } else { String::new() }
        );
    }
    let slots = |o: &[u8]| o.iter().map(|&i| format!("#{}", i + 1)).collect::<Vec<_>>().join(" ");
    let (fixed, rest) = info.foe_order.split_at(info.foe_order_fixed.min(info.foe_order.len()));
    println!("Send-in order: {}{}", slots(fixed), if rest.is_empty() { String::new() } else { format!(", then {} in an order the battle decides", slots(rest)) });
    let me = &info.me;
    println!(
        "You: {} ({}) L{}  HP {}/{}  Atk {} Def {} Spe {} SpA {} SpD {}{}",
        info.my_nickname,
        me.species_name,
        me.level,
        me.hp,
        me.max_hp,
        me.stats[0],
        me.stats[1],
        me.stats[2],
        me.stats[3],
        me.stats[4],
        if me.item != 0 { format!("  @ {}", game.data.item_name(me.item)) } else { String::new() }
    );
    for s in 0..4 {
        if me.moves[s] != 0 {
            let d = &game.data.moves[me.moves[s] as usize];
            let power = if d.variable_power {
                "varies".to_string()
            } else if d.power == 0 {
                "-".to_string()
            } else {
                d.power.to_string()
            };
            println!(
                "  {:<13} PP {:>2}   {:<8} power {:>6}  acc {:>3}%",
                d.name,
                me.pp[s],
                game.data.type_name(d.kind),
                power,
                d.accuracy
            );
        }
    }
    let learns: Vec<String> =
        game.backend.learnset(me.species, 0).iter().filter(|&&(l, _)| l > me.level).map(|&(l, m)| format!("L{l} {}", mv(game, m))).collect();
    if !learns.is_empty() {
        println!("  learns next: {}", learns.join(", "));
    }
    println!("Party size {}; badges: {}", info.my_party_size, info.badges);
}

fn run_config(r: &RunArgs, keep_log: bool) -> RunConfig {
    RunConfig {
        rng: match r.mode.unwrap_or(Mode::Authentic) {
            _ if r.native => RngMode::Parity,
            Mode::Authentic => RngMode::Authentic,
            Mode::Ideal => RngMode::Ideal,
            Mode::Parity => RngMode::Parity,
        },
        max_frames: r.max_frames,
        max_turns: r.max_turns,
        keep_log,
        turbo: r.turbo && !r.accurate_time,
        max_delay: r.max_delay,
        keep_inputs: false,
        accurate_time: r.accurate_time,
        native: r.native,
    }
}

/// Accurate time accounting's answer: how long the battle takes to win, resets included.
fn print_time_to_win(game: &Game, run: &RunArgs, p: &Prepared, records: &[RunRecord], state: &[u8]) -> Result<()> {
    let fps = sim::reset::frame_rate(p.machine);
    let secs = |frames: f64| frames / fps / sim::reset::PLAY_SPEED;
    let reset = match run.reset_seconds {
        Some(r) => r,
        None => {
            let opener = setup_options(&run.setup)?.opener;
            let cancel = AtomicBool::new(false);
            match sim::reset::measure(game, state, &opener, &|step| eprintln!("  reset: {step}"), &cancel) {
                Ok(t) => {
                    println!(
                        "\nReset (measured): {:.1} s at {}x = power on to CONTINUE {:.1} s + talking to the trainer to turn 1 {:.1} s",
                        secs(t.reset_frames as f64),
                        sim::reset::PLAY_SPEED,
                        secs(t.continue_frames as f64),
                        secs(t.talk_frames as f64)
                    );
                    secs(t.reset_frames as f64)
                }
                Err(e) => {
                    println!("\nNo expected time to win: the reset could not be measured ({e:#}); give it with --reset-seconds.");
                    return Ok(());
                }
            }
        }
    };
    let mean = |o: Outcome| sim::stats::mean_frames(records, o).map(secs);
    let (win, loss) = (mean(Outcome::Win).unwrap_or(0.0), mean(Outcome::Loss).unwrap_or(0.0));
    let opening = secs(p.opening_frames as f64);
    match sim::reset::expected_time(sim::stats::win_rate(records), opening, win, loss, reset) {
        Some(t) => println!(
            "Expected time to win: {} ({:.1} attempts on average; half the time within {}, 9 in 10 within {})\n  opening {:.1} s, win {:.1} s, loss {:.1} s, reset {:.1} s, at {}x",
            clock(t.mean),
            t.attempts,
            clock(t.median),
            clock(t.p90),
            opening,
            win,
            loss,
            reset,
            sim::reset::PLAY_SPEED
        ),
        None => println!("Expected time to win: never (no battle was won)"),
    }
    Ok(())
}

/// "45 s", "3:07", "1:02:05".
fn clock(secs: f64) -> String {
    let s = secs.round() as u64;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{}:{:02}", s / 60, s % 60),
        _ => format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60),
    }
}

fn load_strategy(game: &Game, info: &BattleInfo, path: &PathBuf) -> Result<strategy::Strategy> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let (s, problems) = sim::load_strategy(&text, game, info).with_context(|| format!("in {}", path.display()))?;
    for p in problems {
        eprintln!("{}: {p}", path.display());
    }
    Ok(s)
}

fn pct(x: f64) -> String {
    format!("{:.1}%", x * 100.0)
}

fn print_summary(game: &Game, strat: &strategy::Strategy, records: &[RunRecord], elapsed: f64, run: &RunArgs) {
    let mode = run_config(run, false).rng;
    let s = sim::stats::summarize(game, strat, records);
    println!();
    println!(
        "Win rate: {}  (95% CI {} – {})  over {} decided battles",
        pct(s.win_rate),
        pct(s.ci_low),
        pct(s.ci_high),
        s.wins + s.losses + s.draws
    );
    println!("  wins {}  losses {}  draws {}  stalled {}", s.wins, s.losses, s.draws, s.stalled);
    let frames = if records.iter().all(|r| r.native) { "native engine: no frames".to_string() } else { format!("{:.0} frames per battle", s.mean_frames) };
    println!(
        "  RNG mode: {:?}   {:.2} battles/s   {frames}   ({:.1} s)",
        mode,
        records.len() as f64 / elapsed.max(1e-9),
        elapsed
    );
    if run.native {
        let native = records.iter().filter(|r| r.native).count();
        let mut why: std::collections::BTreeMap<&str, usize> = Default::default();
        for r in records {
            if let Some(h) = &r.handover {
                *why.entry(h.as_str()).or_default() += 1;
            }
        }
        println!("  native engine: {native} of {} battles; the rest on the emulator (the same battles)", records.len());
        let mut why: Vec<_> = why.into_iter().collect();
        why.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for (w, n) in why.iter().take(5) {
            println!("    {n:>6}  not covered yet: {w}");
        }
    }
    if !s.losses_by_foe.is_empty() {
        println!("\nLosses by enemy Pokémon:");
        for c in &s.losses_by_foe {
            println!("  {:<22} {:>6}  ({} of losses)", c.label, c.count, pct(c.count as f64 / s.losses.max(1) as f64));
        }
        println!("\nLosses by cause (the move that landed the KO):");
        for c in s.losses_by_cause.iter().take(12) {
            println!("  {:<40} {:>6}", c.label, c.count);
        }
    }
    if !s.examples.is_empty() {
        println!("\nExample replays (watch one with the command shown; with --turn, Go in the window jumps to the moment that matters):");
        let mut base = format!("battlesim replay --state \"{}\" --strategy \"{}\" --seed {}", run.setup.state.display(), run.strategy.display(), run.seed);
        // Replay plays the native engine's battles by default (the same battles, on the
        // emulator in parity mode); an emulator run names its mode.
        if !run.native {
            base += match run.mode.unwrap_or(Mode::Authentic) {
                Mode::Authentic => " --mode authentic",
                Mode::Ideal => " --mode ideal",
                Mode::Parity => " --mode parity",
            };
        }
        if run.turbo {
            base += " --turbo";
        }
        if let Some(exp) = run.setup.exp {
            base += &format!(" --exp {exp}");
        }
        for e in &s.examples {
            println!("  {:<48} run {:>6}, turn {}", e.label, e.run, e.key_turn);
            println!("      {base} --index {} --watch --turn {}", e.run, e.key_turn);
        }
    }
    if !s.interrupts.is_empty() {
        println!("\nInterrupts fired (total over all runs):");
        for c in &s.interrupts {
            println!("  {:<40} {:>6}", c.label, c.count);
        }
    }
    if s.runs_with_fallbacks > 0 {
        println!("\nRuns where a planned move was unusable and another was used: {}", s.runs_with_fallbacks);
    }
    if s.out_of_attacks_losses > 0 {
        println!("Losses after running out of damaging moves, before using Struggle: {}", s.out_of_attacks_losses);
    }
    if s.struggle_wins + s.struggle_losses > 0 {
        println!("Battles that came to Struggle: {} won, {} lost", s.struggle_wins, s.struggle_losses);
    }
    if !s.level_ups.is_empty() {
        println!("\nLevel-ups (in how many battles; the turn of the knockout):");
        for c in &s.level_ups {
            let turns = if c.turns.0 == c.turns.1 { format!("turn {}", c.turns.0) } else { format!("turns {}-{}", c.turns.0, c.turns.1) };
            println!("  {:<64} {:>6}  ({turns}; {} won, {} lost)", c.label, c.count, c.wins, c.losses);
        }
    }
    if !s.hp_left_histogram.is_empty() {
        println!("\nHP left after wins:");
        let max = s.hp_left_histogram.iter().map(|x| x.1).max().unwrap_or(1);
        for (b, n) in &s.hp_left_histogram {
            println!("  {:>3}-{:<3}% {:>6} {}", b, b + 9, n, "█".repeat((n * 40 / max) as usize));
        }
    }
    if !s.turns_histogram.is_empty() {
        let n: u64 = s.turns_histogram.iter().map(|x| x.1).sum();
        let mean: f64 = s.turns_histogram.iter().map(|&(t, c)| t as f64 * c as f64).sum::<f64>() / n.max(1) as f64;
        let min = s.turns_histogram.first().map(|x| x.0).unwrap_or(0);
        let max = s.turns_histogram.last().map(|x| x.0).unwrap_or(0);
        println!("\nTurns per battle: mean {mean:.1}, min {min}, max {max}");
    }
    if s.stalled > 0 {
        println!("\nStalled runs (replay them with `battlesim replay --index N`):");
        for c in &s.stall_reasons {
            println!("  {:<40} {:>6}", c.label, c.count);
        }
        let first: Vec<String> = records.iter().filter(|r| r.outcome == Outcome::Stalled).take(10).map(|r| r.run.to_string()).collect();
        println!("  first: {}", first.join(", "));
    }
}

fn print_log(game: &Game, rec: &RunRecord) {
    for t in &rec.log {
        // A level-up shows before the first turn after the knockout that brought it.
        for l in rec.level_ups.iter().filter(|l| l.turn + 1 == t.turn) {
            println!("           ** {}", sim::stats::level_up_text(game, l));
        }
        let st = |s: &str| if s == "none" { String::new() } else { format!(" {s}") };
        println!(
            "Turn {:>3} vs #{} {:<10} me {:>3} HP{:<4} foe {:>3} HP{:<4} | me: {:<13} foe: {:<13} {}",
            t.turn,
            t.foe_slot + 1,
            game.data.species_name(t.foe_species),
            t.my_hp,
            st(&t.my_status),
            t.foe_hp,
            st(&t.foe_status),
            if t.my_move == 0 { "(forced)" } else { mv(game, t.my_move) },
            mv(game, t.foe_move),
            t.reason.as_deref().unwrap_or("")
        );
        for h in &t.hits {
            println!(
                "           {} {} for {}{} -> {} HP",
                if h.on_me { "you took" } else { "foe took" },
                if h.move_id == 0 { "residual/other".to_string() } else { mv(game, h.move_id).to_string() },
                h.damage,
                if h.crit { " (crit)" } else { "" },
                h.hp_after
            );
        }
    }
    println!(
        "Result: {:?}{}{} after {} turns, {} frames; your HP {}/{}",
        rec.outcome,
        rec.stall_reason.as_ref().map(|s| format!(" ({s})")).unwrap_or_default(),
        rec.gave_up.as_ref().map(|s| format!(" (counted as lost: {s})")).unwrap_or_default(),
        rec.turns,
        rec.frames,
        rec.my_hp,
        rec.my_max_hp
    );
}

fn write_csv(game: &Game, path: &PathBuf, records: &[RunRecord]) -> Result<()> {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    writeln!(f, "run,outcome,turns,frames,my_hp,my_max_hp,foe_slot,foe_species,foes_left,ko_move,ko_crit,interrupts,fallbacks,lost_when")?;
    for r in records {
        writeln!(
            f,
            "{},{:?},{},{},{},{},{},{},{},{},{},{},{},{}",
            r.run,
            r.outcome,
            r.turns,
            r.frames,
            r.my_hp,
            r.my_max_hp,
            r.foe_slot + 1,
            game.data.species_name(r.foe_species),
            r.foes_left,
            r.ko.as_ref().map(|k| mv(game, k.move_id).to_string()).unwrap_or_default(),
            r.ko.as_ref().map(|k| k.crit).unwrap_or(false),
            r.interrupts.len(),
            r.fallbacks,
            r.gave_up.as_ref().map(|g| format!("\"{}\"", g.replace('"', "\"\""))).unwrap_or_default()
        )?;
    }
    Ok(())
}

/// The save state a command works on, read once (also to tell which game it is).
fn state_of(cmd: &Cmd) -> Option<&PathBuf> {
    match cmd {
        Cmd::Inspect { setup } | Cmd::Check { setup, .. } | Cmd::Route { setup, .. } => Some(&setup.state),
        Cmd::Run { run, .. } | Cmd::Replay { run, .. } | Cmd::Calibrate { run, .. } | Cmd::NativeCheck { run, .. } => Some(&run.setup.state),
        Cmd::Fixture { .. } | Cmd::Trainers { .. } | Cmd::Battles { .. } | Cmd::FromReplay { .. } | Cmd::Syms { .. } | Cmd::Roms | Cmd::AddHack { .. } | Cmd::Fingerprints => None,
    }
}

fn real_main() -> Result<()> {
    let cli = Cli::parse();
    let folders = if cli.game.roms.is_empty() { sim::roms::folders() } else { cli.game.roms.clone() };
    match &cli.cmd {
        Cmd::Syms { input, out } => {
            let is_map = input.extension().is_some_and(|e| e.eq_ignore_ascii_case("xmap"));
            if is_map { sim::symconv::convert_xmap(input, out)? } else { sim::symconv::convert_elf(input, out)? }
            println!("wrote {}", out.display());
            return Ok(());
        }
        Cmd::Roms => {
            let lib = sim::roms::Library::scan(&folders, |_, _, p| eprintln!("reading {}", p.display()));
            println!("ROM folders: {}", folders.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join(", "));
            for e in &lib.entries {
                println!("  {:<4} {:<11} {}  —  {}", if e.usable() { "ok" } else { "--" }, e.file.game.id(), e.file.path.display(), e.symbols.describe());
            }
            if lib.other_games > 0 {
                println!("  ({} ROMs of games the simulator does not play)", lib.other_games);
            }
            for err in &lib.errors {
                println!("  error: {err}");
            }
            return Ok(());
        }
        Cmd::AddHack { rom, build, name } => {
            let h = sim::roms::add_hack(rom, build, name)?;
            println!("Added {} ({}): symbols in {}", h.name, h.game.title(), h.symbols_path().display());
            return Ok(());
        }
        Cmd::Fingerprints => {
            let lib = sim::roms::Library::scan(&folders, |_, _, _| {});
            let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../syms/fingerprints.txt");
            let (done, missing) = sim::roms::write_shipped_fingerprints(&lib, &out)?;
            println!("wrote {} ({} symbol files; ROM not found for: {})", out.display(), done.len(), if missing.is_empty() { "none".into() } else { missing.join(", ") });
            return Ok(());
        }
        _ => {}
    }
    if cli.game.rom.is_none() {
        sim::roms::set_current(std::sync::Arc::new(sim::roms::Library::scan(&folders, |_, _, _| {})));
    }
    let mut replay = match &cli.cmd {
        Cmd::Battles { replay, .. } | Cmd::FromReplay { replay, .. } => Some(sim::from_replay::open_with_rom(replay, cli.game.rom.as_deref())?),
        _ => None,
    };
    let state_bytes = match (state_of(&cli.cmd), replay.as_mut()) {
        (Some(p), _) => Some(sim::read_state(p)?),
        // A replay's game: its first keyframe's.
        (None, Some(player)) => Some(sim::from_replay::first_state(player)?),
        _ => None,
    };
    let game = match (&replay, state_bytes.as_deref()) {
        // A replay: the ROM it was recorded on, if the ROM folders have it.
        (Some(player), Some(first)) if cli.game.game.is_none() => {
            Game::load(&sim::from_replay::replay_paths(player, first, cli.game.rom.clone(), cli.game.sym.clone(), cli.game.boot_rom.clone())?)?
        }
        _ => load_game(&cli.game, state_bytes.as_deref())?,
    };
    if let Some(player) = &replay {
        let (same, recorded) = sim::from_replay::recorded_rom(&game, player);
        if !same {
            eprintln!(
                "warning: the replay was recorded on another build of the ROM ({recorded}); its battles are played here on {}, and can play out differently from the recording",
                game.paths.rom.display()
            );
        }
    }
    if let Cmd::Run { run, .. } | Cmd::Replay { run, .. } | Cmd::Calibrate { run, .. } = &cli.cmd
        && run.turbo
        && !game.backend.turbo_supported()
    {
        bail!("--turbo is only available for the Game Boy games");
    }
    match cli.cmd {
        Cmd::Inspect { setup } => {
            let state = state_bytes.expect("state");
            let machine = game.backend.machine_kind_for_state(&state)?;
            let mut emu = game.machine(machine)?;
            game.backend.load_state(emu.as_mut(), &state)?;
            let (lead, size) = sim::prepare::read_lead(&game, emu.as_ref());
            println!("Lead Pokémon in the party: {} L{} ({} in party)", lead.species_name, lead.level, size);
            let p = sim::prepare::prepare_loaded(&game, emu.as_mut(), machine, &setup_options(&setup)?)?;
            println!("Battle started after {} frames of opening.\n", p.opening_frames);
            print_battle(&game, &p.info);
            if let Some(c) = &p.lead
                && let Some(exp) = c.exp
            {
                let range = game.backend.exp_range(c.species, c.form, c.level);
                let next = match range {
                    Some((lo, hi)) if c.level < 100 => format!(" (level {} has {lo} to {hi}; {} more to level {})", c.level, hi + 1 - exp, c.level + 1),
                    _ => String::new(),
                };
                println!("Experience: {exp}{next}");
            }
        }
        Cmd::Check { setup, strategy } => {
            let p = load_prepared(&game, &setup)?;
            let s = load_strategy(&game, &p.info, &strategy)?;
            println!("{}: OK ({} sections)", strategy.display(), s.sections.len());
        }
        Cmd::NativeCheck { mut run, runs, first, threads } => {
            run.mode = Some(Mode::Parity);
            let p = load_prepared(&game, &run.setup)?;
            let s = load_strategy(&game, &p.info, &run.strategy)?;
            let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: run_config(&run, true), master_seed: run.seed };
            let native = sim::native::Native::load(&game)?;
            let start = native.start(&driver);
            let threads = threads.unwrap_or(4);
            println!("Comparing {runs} battles (seed {}, from run {first}) on {threads} threads...", run.seed);
            let t = std::time::Instant::now();
            let results = native.check_many(&driver, &start, first..first + runs, threads)?;
            let mut same = 0;
            let mut unsupported: std::collections::BTreeMap<String, Vec<u64>> = Default::default();
            let mut differs = Vec::new();
            for (i, r) in results {
                match r {
                    sim::native::Checked::Same { .. } => same += 1,
                    // Group by the reason, not the call count after it.
                    sim::native::Checked::Unsupported(why) => unsupported.entry(why.split(" (after ").next().unwrap_or(&why).to_string()).or_default().push(i),
                    sim::native::Checked::Differs(d) => differs.push(d),
                }
            }
            println!("{same} the same, {} handed to the emulator, {} different ({:.1} s)", unsupported.values().map(|v| v.len()).sum::<usize>(), differs.len(), t.elapsed().as_secs_f64());
            let mut u: Vec<_> = unsupported.into_iter().collect();
            u.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
            for (why, v) in u {
                println!("  unsupported ({}x, e.g. run {}): {why}", v.len(), v[0]);
            }
            for d in differs.iter().take(20) {
                println!("  run {} differs: {}", d.run, d.what);
            }
            if !differs.is_empty() {
                std::process::exit(1);
            }
        }
        Cmd::Run { mut run, runs, until_ci, threads, json, csv, logs } => {
            run.default_to_native();
            // Accurate time accounting plays the opening at the game's own speed too.
            run.setup.no_fast |= run.accurate_time;
            let p = load_prepared(&game, &run.setup)?;
            print_battle(&game, &p.info);
            let s = load_strategy(&game, &p.info, &run.strategy)?;
            let config = run_config(&run, logs);
            let mode = config.rng;
            let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: run.seed };
            let threads = threads.unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
            let runner = Runner { driver: &driver, threads, stop: StopRule { max_runs: runs, until_ci, first: 0 } };
            println!("\nRunning up to {runs} battles on {threads} threads (seed {}, {:?} RNG)...", run.seed, mode);
            let cancel = AtomicBool::new(false);
            let t = std::time::Instant::now();
            let records = runner.run(&cancel, &|pr: &Progress| {
                let (lo, hi) = sim::stats::wilson(pr.wins, pr.decided);
                eprint!(
                    "\r  {:>6} done  win {:>5.1}%  (CI {:.1}–{:.1})  {:.1}/s   ",
                    pr.done,
                    pr.wins as f64 * 100.0 / pr.decided.max(1) as f64,
                    lo * 100.0,
                    hi * 100.0,
                    pr.done as f64 / pr.elapsed_s.max(1e-9)
                );
            });
            eprintln!();
            print_summary(&game, &s, &records, t.elapsed().as_secs_f64(), &run);
            if run.accurate_time {
                print_time_to_win(&game, &run, &p, &records, state_bytes.as_deref().expect("state"))?;
            }
            if let Some(path) = json {
                let out = serde_json::json!({
                    "seed": run.seed,
                    "mode": format!("{mode:?}"),
                    "battle": p.info,
                    "summary": sim::stats::summarize(&game, &s, &records),
                    "runs": records,
                });
                std::fs::write(&path, serde_json::to_vec_pretty(&out)?)?;
                println!("\nWrote {}", path.display());
            }
            if let Some(path) = csv {
                write_csv(&game, &path, &records)?;
                println!("Wrote {}", path.display());
            }
        }
        Cmd::Replay { mut run, index, watch, turn, export_shuckie, export_video, video_speed, video_turns } => {
            run.default_to_native();
            if let Some(out) = &export_video {
                let p = load_prepared(&game, &run.setup)?;
                let s = load_strategy(&game, &p.info, &run.strategy)?;
                let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: run_config(&run, false), master_seed: run.seed };
                let options = sim::video::Options { speed: video_speed, turns: video_turns.map(|t| (t[0], t[1])) };
                if let Some(rec) = sim::video::export_run(&driver, index, out, options, &mut |_| true)? {
                    println!("Wrote {}", out.display());
                    if options.turns.is_none() {
                        println!("{:?} after {} turns, {} HP left", rec.outcome, rec.turns, rec.my_hp);
                    }
                }
                if !watch && export_shuckie.is_none() {
                    return Ok(());
                }
            }
            if let Some(out) = &export_shuckie {
                let p = load_prepared(&game, &run.setup)?;
                let s = load_strategy(&game, &p.info, &run.strategy)?;
                let driver = Driver {
                    game: &game,
                    strategy: &s,
                    snapshot: &p.snapshot,
                    machine: p.machine,
                    config: run_config(&run, false),
                    master_seed: run.seed,
                };
                let note = sim::replay::export_run(&driver, index, &game.paths.rom, out)?;
                println!("Wrote {}", out.display());
                if !note.is_empty() {
                    println!("{note}");
                }
                println!("Put it in Super Shuckie's <UserData>/<rom file name>-data/replays folder, then use Replays > Play replay.");
                if !watch {
                    return Ok(());
                }
            }
            if watch {
                let exe = std::env::current_exe()?.with_file_name(if cfg!(windows) { "battlesim-gui.exe" } else { "battlesim-gui" });
                let mut cmd = std::process::Command::new(&exe);
                cmd.args(["watch", "--state"]).arg(&run.setup.state).arg("--strategy").arg(&run.strategy);
                cmd.args(["--seed", &run.seed.to_string(), "--index", &index.to_string()]);
                cmd.args([
                    "--mode",
                    match run.mode.unwrap_or(Mode::Authentic) {
                        _ if run.native => "parity",
                        Mode::Ideal => "ideal",
                        Mode::Parity => "parity",
                        Mode::Authentic => "authentic",
                    },
                ]);
                if run.turbo {
                    cmd.arg("--turbo");
                }
                if let Some(t) = turn {
                    cmd.args(["--turn", &t.to_string()]);
                }
                cmd.arg("--rom").arg(&game.paths.rom).arg("--sym").arg(&game.paths.sym).arg("--boot-rom").arg(&game.paths.boot_rom);
                let status = cmd.status().with_context(|| format!("starting {}", exe.display()))?;
                if !status.success() {
                    bail!("the viewer exited with {status}");
                }
                return Ok(());
            }
            let p = load_prepared(&game, &run.setup)?;
            let s = load_strategy(&game, &p.info, &run.strategy)?;
            let driver =
                Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: run_config(&run, true), master_seed: run.seed };
            let mut emu = driver.emulator();
            let rec = driver.run(emu.as_mut(), index, None);
            print_log(&game, &rec);
        }
        Cmd::Calibrate { run, runs, threads, compare_modes } => {
            let p = load_prepared(&game, &run.setup)?;
            let s = load_strategy(&game, &p.info, &run.strategy)?;
            let threads = threads.unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
            let config = run_config(&run, true);
            let mode = config.rng;
            let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: run.seed };
            println!("Calibrating with {runs} battles ({mode:?} RNG, watching every hit)...");
            let t = std::time::Instant::now();
            let (damage, gate, records) = calibrate::collect(&driver, runs, threads)?;
            println!("  done in {:.1}s", t.elapsed().as_secs_f64());
            println!("\nDamage calculator vs the game ({} hits):", damage.hits);
            println!(
                "  matched {}   mismatched {}   not compared: unsupported moves {}, already missed {}",
                damage.matched, damage.mismatched, damage.unsupported, damage.missed
            );
            for m in damage.mismatches.iter().take(20) {
                println!(
                    "  run {} {} {}{}: game {} calculator {:?}\n     {}",
                    m.run,
                    if m.attacker_is_me { "you" } else { "foe" },
                    m.move_name,
                    if m.crit { " (crit)" } else { "" },
                    m.game,
                    m.calculator,
                    m.detail
                );
            }
            println!("\nCritical hits by crit stage (expected = the game's own table):");
            let mut gate_ok = true;
            for r in &gate.crit {
                let ok = r.z.abs() < 3.0;
                gate_ok &= ok;
                println!(
                    "  stage {}: {:>6} of {:>7} = {:.2}%  expected {:.2}%  z {:+.2} {}",
                    r.stage,
                    r.crits,
                    r.trials,
                    r.crits as f64 * 100.0 / r.trials.max(1) as f64,
                    r.expected * 100.0,
                    r.z,
                    if ok { "ok" } else { "FAIL" }
                );
            }
            // The Game Boy games' damage roll is not uniform on real hardware: it is
            // rejection-sampled from consecutive `Random` calls that differ by an almost constant
            // `rDIV` step, which favors the high rolls. So there uniformity is required only of
            // ideal mode, and authentic mode must instead not depend on how long the random waits
            // are (--compare-modes). Generations 3 and 4 roll `% 16` from an LCG: uniform.
            let (roll_range, uniform_in_game) = if game.generation() >= 3 { ("85-100%", true) } else { ("217-255", false) };
            let roll_checked = mode == RngMode::Ideal || uniform_in_game;
            let roll_ok = !roll_checked || gate.roll_p > 0.001;
            gate_ok &= roll_ok;
            println!(
                "
Damage rolls ({roll_range}) against uniform over {} rolls: chi2 {:.1} (9 df), p = {:.4} {}",
                gate.rolls,
                gate.roll_chi2,
                gate.roll_p,
                match (roll_checked, roll_ok) {
                    (true, true) => "ok",
                    (true, false) => "FAIL",
                    _ => "(information: the real game's roll is not uniform; see README)",
                }
            );
            println!("  bins: {:?}", gate.roll_bins);
            println!("
Enemy AI first-move choices ({mode:?}):");
            for (k, n) in calibrate::ai_first_choices(&game, &records) {
                println!("  {k:<28} {n:>6}");
            }
            if compare_modes {
                // Authentic: the same mode with much longer waits must give the same results.
                // Ideal: compared with authentic, for information.
                let other = RngMode::Authentic;
                let mut cfg2 = run_config(&run, true);
                cfg2.rng = other;
                if mode == RngMode::Authentic {
                    cfg2.max_delay = Some((cfg2.max_delay.unwrap_or(game.backend.default_max_delay()) * 5 / 2).max(300));
                }
                let other_label = if mode == RngMode::Authentic {
                    format!("Authentic with waits up to {} frames", cfg2.max_delay.unwrap())
                } else {
                    "Authentic".to_string()
                };
                let driver2 =
                    Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: cfg2, master_seed: run.seed ^ 0x5555 };
                println!("
Running {runs} battles in {other_label} mode to compare...");
                let (_, gate2, records2) = calibrate::collect(&driver2, runs, threads)?;
                if mode == RngMode::Authentic {
                    let bins = |g: &calibrate::RngGate| -> std::collections::BTreeMap<String, u64> {
                        g.roll_bins.iter().enumerate().map(|(i, &n)| (format!("{i}"), n)).collect()
                    };
                    let (chi2, df, pv) = calibrate::homogeneity(&bins(&gate), &bins(&gate2));
                    let ok = pv > 0.001;
                    gate_ok &= ok;
                    println!(
                        "Damage rolls vs {other_label}: chi2 {chi2:.1} ({df} df), p = {pv:.4} {}
  other bins: {:?}",
                        if ok { "ok" } else { "FAIL" },
                        gate2.roll_bins
                    );
                }
                let a = calibrate::ai_first_choices(&game, &records);
                let b = calibrate::ai_first_choices(&game, &records2);
                let (chi2, df, pv) = calibrate::homogeneity(&a, &b);
                // Ideal mode is the textbook model, so its AI choices may differ from the game's.
                let ai_ok = pv > 0.001 || mode == RngMode::Ideal;
                gate_ok &= ai_ok;
                println!(
                    "Enemy AI first-move choices, {mode:?} vs {other_label}: chi2 {chi2:.1} ({df} df), p = {pv:.4} {}",
                    if mode == RngMode::Ideal { "(information)" } else if ai_ok { "ok" } else { "FAIL" }
                );
                for k in a.keys().chain(b.keys()).collect::<std::collections::BTreeSet<_>>() {
                    println!("  {:<28} {:>6} {:>6}", k, a.get(k).unwrap_or(&0), b.get(k).unwrap_or(&0));
                }
                let wins = |r: &[RunRecord]| r.iter().filter(|x| x.outcome == Outcome::Win).count() as u64;
                let dec = |r: &[RunRecord]| r.iter().filter(|x| x.outcome != Outcome::Stalled).count() as u64;
                let (l1, h1) = sim::stats::wilson(wins(&records), dec(&records));
                let (l2, h2) = sim::stats::wilson(wins(&records2), dec(&records2));
                println!(
                    "Win rate {mode:?}: {} ({}–{})   {other_label}: {} ({}–{})",
                    pct(wins(&records) as f64 / dec(&records).max(1) as f64),
                    pct(l1),
                    pct(h1),
                    pct(wins(&records2) as f64 / dec(&records2).max(1) as f64),
                    pct(l2),
                    pct(h2)
                );
            }
            println!("\nRNG gate for {mode:?} mode: {}", if gate_ok { "PASS" } else { "FAIL" });
            if damage.mismatched > 0 {
                bail!("{} calculator mismatches", damage.mismatched);
            }
        }
        Cmd::Fixture { sav, base, mon, trainer, badges, badge_count, model, out } => {
            let kind = match (model.to_ascii_lowercase().as_str(), game.kind.is_gba() || game.kind.is_nds()) {
                (_, true) => game.default_machine_kind(),
                ("cgb" | "gbc", false) => sim::backend::MachineKind::Cgb,
                ("dmg" | "gb", false) => sim::backend::MachineKind::Dmg,
                ("sgb2" | "sgb", false) => sim::backend::MachineKind::Sgb2,
                (m, false) => bail!("unknown model `{m}` (cgb, dmg, sgb2)"),
            };
            let base_state = match (&base, &sav) {
                (Some(path), _) => sim::read_state(path)?,
                (None, Some(path)) => game.backend.continue_save(&emu::read_file(path)?)?,
                (None, None) => game.backend.new_game(kind)?,
            };
            let spec = FixtureSpec { mons: mon, trainer, badges, badge_count };
            let state = game.backend.fixture(&base_state, &spec)?;
            std::fs::write(&out, state)?;
            println!("Wrote {} ({})", out.display(), game.kind.title());
        }
        Cmd::Battles { save, .. } => {
            let player = replay.as_mut().expect("replay");
            let found = sim::from_replay::battles(&game, player, &|p| eprint!("\r  reading keyframes {:>3.0}%", p * 100.0))?;
            eprintln!();
            if found.is_empty() {
                println!("No trainer battles found.");
            }
            let fps = sim::from_replay::frame_rate(&game);
            for b in sim::from_replay::describe(&game, &found) {
                let at = b.frame as f64 / fps;
                println!(
                    "  trainer {:>7}{}  {:<28} {:<11} at {}:{:02}:{:02}  {}",
                    b.key,
                    if b.nth > 1 { format!(" #{}", b.nth) } else { "   ".into() },
                    b.label,
                    b.major.map(|m| m.label()).unwrap_or(""),
                    (at / 3600.0) as u64,
                    (at / 60.0) as u64 % 60,
                    at as u64 % 60,
                    b.party
                );
                if let Some(dir) = &save {
                    std::fs::create_dir_all(dir)?;
                    match sim::from_replay::battle_state(&game, player, &b.battle_seen()) {
                        Ok(state) => std::fs::write(dir.join(b.file_name()), state)?,
                        Err(e) => println!("    (not saved: {e:#})"),
                    }
                }
            }
        }
        Cmd::FromReplay { trainer, nth, out, .. } => {
            let player = replay.as_mut().expect("replay");
            let found = sim::from_replay::battles(&game, player, &|p| eprint!("\r  reading keyframes {:>3.0}%", p * 100.0))?;
            eprintln!();
            let listed = sim::from_replay::describe(&game, &found);
            let Some(b) = listed.iter().find(|b| b.key == trainer.trim() && b.nth == nth.max(1)) else {
                bail!("the replay has no battle #{nth} against trainer {trainer} (see `battles`)");
            };
            let state = sim::from_replay::battle_state(&game, player, &b.battle_seen())?;
            std::fs::write(&out, &state).with_context(|| format!("writing {}", out.display()))?;
            println!("Wrote {} ({} bytes), at the start of the battle (frame {} of the replay).", out.display(), state.len(), b.frame);
            let p = prepare(&game, &state, &SetupOptions::default())?;
            print_battle(&game, &p.info);
        }
        Cmd::Syms { .. } | Cmd::Roms | Cmd::AddHack { .. } | Cmd::Fingerprints => unreachable!("handled before a game is loaded"),
        Cmd::Route { setup, route, nth, out, runs, threads, seed } => {
            let base = load_prepared(&game, &setup)?;
            let r = route::load(&route)?;
            println!("Route {} ({}, {} trainer battles)", r.name, r.version, r.battles.len());
            let lead = base.lead.clone().context("this state's Pokémon cannot be changed")?;
            let party: Vec<(String, u8)> = base.info.foe_party.iter().map(|m| (m.species_name.clone(), m.level)).collect();
            let found = route::apply::candidates(&r, &party).and_then(|(list, fit)| list.get(nth.max(1) - 1).map(|&i| (i, fit)));
            let (i, fit) = found
                .with_context(|| format!("the route has no battle against this party ({} {})", base.info.class_name, base.info.trainer_name))?;
            let b = &r.battles[i];
            println!(
                "Battle {} of the route: {}{}{}",
                b.index + 1,
                b.label(),
                if fit == route::apply::Fit::Species { " (same Pokémon, other levels)" } else { "" },
                if b.disabled { " (turned off in the route)" } else { "" }
            );
            let (cfg, notes) = route::apply::mon_config(&game, &lead, &b.mon)?;
            let name = |id: u16| game.data.move_name(id).to_string();
            let changes = cfg.changes(&lead, name, |i| game.data.item_name(i).to_string(), |a| game.data.ability_name(a).to_string());
            println!("Your Pokémon as the route has it: {}", if changes.is_empty() { "no changes".to_string() } else { changes.join(", ") });
            for n in &notes {
                println!("  note: {n}");
            }
            let (body, snotes) = route::apply::strategy_text(&game, &base.info, b, cfg.moves);
            let text = format!("# {} vs {}\n{body}", game.data.species_name(lead.species), base.info.trainer_name);
            println!("\n{text}");
            for n in &snotes {
                println!("  note: {n}");
            }
            if let Some(path) = &out {
                std::fs::write(path, &text)?;
                println!("Wrote {}", path.display());
            }
            if let Some(n) = runs {
                let state = sim::read_state(&setup.state)?;
                let opts = SetupOptions { mon: Some(cfg), ..setup_options(&setup)? };
                let p = prepare(&game, &state, &opts)?;
                let (s, warnings) = sim::load_strategy(&text, &game, &p.info)?;
                for w in warnings {
                    println!("  {w}");
                }
                let run = RunArgs {
                    setup: setup.clone(),
                    strategy: PathBuf::new(),
                    seed,
                    mode: Some(Mode::Authentic),
                    max_frames: 200_000,
                    max_turns: 300,
                    turbo: false,
                    max_delay: None,
                    accurate_time: false,
                    reset_seconds: None,
                    native: false,
                    emulator: true,
                };
                let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: run_config(&run, false), master_seed: seed };
                let threads = threads.unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
                let runner = Runner { driver: &driver, threads, stop: StopRule { max_runs: n, until_ci: None, first: 0 } };
                let t = std::time::Instant::now();
                let records = runner.run(&AtomicBool::new(false), &|_: &Progress| {});
                print_summary(&game, &s, &records, t.elapsed().as_secs_f64(), &run);
            }
        }
        Cmd::Trainers { filter } => {
            let f = filter.map(|f| f.to_ascii_uppercase());
            for (id, class, party) in game.backend.trainers() {
                if f.as_ref().is_some_and(|f| !class.to_ascii_uppercase().contains(f) && !party.to_ascii_uppercase().contains(f)) {
                    continue;
                }
                println!("{id:>7}  {class:<24} {party}");
            }
        }
    }
    Ok(())
}
