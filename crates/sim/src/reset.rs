//! Accurate time accounting's reset: after a loss the player turns the console off and on (Super
//! Shuckie's reset), continues the game they saved in front of the trainer, talks to the trainer
//! and sits through the battle's opening again. Measured once per battle, in the game itself:
//!
//! 1. From the user's state (in the overworld, facing the trainer), save the game the way a
//!    player does: open the start menu, pick SAVE, say yes. Which entry is SAVE is found by trying
//!    each one until the cartridge's save memory changes, so nothing game-specific is needed.
//! 2. Power on with that save, press through the title screen and CONTINUE until the player can
//!    act ([`Backend::continue_timed`]).
//! 3. Talk to the trainer and play the opening to the top of turn 1, as [`crate::prepare`] does,
//!    at the game's own text speed and animations.
//!
//! The first attempt has only the third part, from the state itself.

use crate::backend::{Backend, BattleInfo, MachineKind};
use crate::game::Game;
use crate::prepare::{SetupOptions, prepare_loaded};
use anyhow::{Context, Result, anyhow, bail};
use emu::{Buttons, Machine};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

/// The speed the game is played at (Super Shuckie's fast-forward), for turning frames into time.
pub const PLAY_SPEED: f64 = 4.0;

/// The console's frame rate (frames per second of emulated time).
pub fn frame_rate(kind: MachineKind) -> f64 {
    match kind {
        // 4 194 304 Hz / 70 224 dots a frame; the GBA's 16 777 216 Hz / 280 896 is the same.
        MachineKind::Cgb | MachineKind::Dmg | MachineKind::Sgb2 | MachineKind::Gba => 59.727_500_569_605_83,
        MachineKind::Nds => 59.826_098_288_609_4,
    }
}

/// What resetting a battle takes, in the console's frames.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResetTiming {
    /// From power-on to the top of turn 1 again: `continue_frames` + `talk_frames`.
    pub reset_frames: u64,
    /// From power-on through the title screen and CONTINUE until the player can act.
    pub continue_frames: u64,
    /// From the player able to act after CONTINUE, talking to the trainer, to the top of turn 1.
    pub talk_frames: u64,
    /// From the user's state to the top of turn 1: the first attempt's opening.
    pub opening_frames: u64,
    pub fps: f64,
}

/// Why measuring cannot start: the state is not in the overworld.
pub const IN_BATTLE: &str = "the save state was made in a battle, so there is nowhere to save the game in front of the trainer";

/// Measure the reset for the battle in `state` (in the overworld, facing the trainer). `opener`
/// is the button(s) that start the battle (see [`SetupOptions::opener`]). `progress` gets a line
/// at each step.
pub fn measure(game: &Game, state: &[u8], opener: &[Buttons], progress: &dyn Fn(&str), cancel: &AtomicBool) -> Result<ResetTiming> {
    let b = &*game.backend;
    let kind = b.machine_kind_for_state(state)?;
    let mut emu = game.machine(kind)?;
    b.load_state(emu.as_mut(), state)?;
    if b.in_battle(emu.as_ref()) {
        bail!("{IN_BATTLE}");
    }
    let base = emu.save_state();
    let opts = SetupOptions { fast: false, opener: opener.to_vec(), mon: None, ..SetupOptions::default() };

    progress("playing the opening from the save state");
    let first = prepare_loaded(game, emu.as_mut(), kind, &opts)?;

    // Each start menu entry that changes the save memory is tried until continuing it gets back
    // to the battle (a change that was not a save, such as a Game Boy game's scratch space, fails).
    emu.restore(&base);
    let before = b.battery(emu.as_ref());
    let mut failed = anyhow!("could not save the game from the start menu (no entry changed the save memory)");
    // A menu in two columns (HeartGold and SoulSilver's) needs a step right as well.
    let tries = b.start_menu_buttons().iter().flat_map(|&open| [false, true].into_iter().flat_map(move |right| (0..MENU_ENTRIES).map(move |downs| (open, right, downs))));
    for (open, right, downs) in tries {
        if cancel.load(Ordering::Relaxed) {
            bail!("cancelled");
        }
        progress("saving the game in front of the trainer");
        let Some(sav) = try_save(b, emu.as_mut(), kind, &base, &before, open, right, downs)? else { continue };
        progress("resetting and continuing");
        match reset_from(game, kind, &sav, &opts, &first.info) {
            Ok((continue_frames, talk_frames)) => {
                return Ok(ResetTiming {
                    reset_frames: continue_frames + talk_frames,
                    continue_frames,
                    talk_frames,
                    opening_frames: first.opening_frames,
                    fps: frame_rate(kind),
                });
            }
            Err(e) => failed = e,
        }
    }
    Err(failed)
}

/// Power on with `sav`, continue, and talk to the trainer of `battle` again: the frames to the
/// player able to act, and from there to the top of turn 1.
fn reset_from(game: &Game, kind: MachineKind, sav: &[u8], opts: &SetupOptions, battle: &BattleInfo) -> Result<(u64, u64)> {
    let b = &*game.backend;
    let (continued, continue_frames) = b.continue_timed(kind, sav).context("continuing the saved game")?;
    let mut emu = game.machine(kind)?;
    b.load_state(emu.as_mut(), &continued)?;
    let again = prepare_loaded(game, emu.as_mut(), kind, opts)
        .context("after continuing the saved game, the battle did not start again (the player may face another way after loading)")?;
    if !same_trainer(battle, &again.info) {
        bail!(
            "after continuing the saved game, the battle is against {} {}, not {} {}",
            again.info.class_name,
            again.info.trainer_name,
            battle.class_name,
            battle.trainer_name
        );
    }
    Ok((continue_frames, again.opening_frames))
}

fn same_trainer(a: &BattleInfo, b: &BattleInfo) -> bool {
    a.trainer_class == b.trainer_class && a.trainer_id == b.trainer_id
}

/// The part of the battery save data that holds the saved game: on the Game Boy, banks 1 to 3 of
/// the cartridge RAM (bank 0 is the games' scratch space, and the clock that follows the RAM moves
/// on by itself).
fn saved_part(kind: MachineKind, battery: &[u8]) -> &[u8] {
    match kind {
        MachineKind::Cgb | MachineKind::Dmg | MachineKind::Sgb2 => &battery[battery.len().min(0x2000)..battery.len().min(0x8000)],
        MachineKind::Gba | MachineKind::Nds => battery,
    }
}

/// Start menu entries tried for SAVE (from where the cursor starts: the game remembers it).
const MENU_ENTRIES: u32 = 9;

/// From `base`, open the start menu with `open`, move right if `right`, then `downs` entries
/// down, and press A through whatever comes (SAVE: yes to every question). If that changes the
/// saved game, the battery save data once the game has finished writing it.
#[allow(clippy::too_many_arguments)]
fn try_save(b: &dyn Backend, emu: &mut dyn Machine, kind: MachineKind, base: &[u8], before: &[u8], open: Buttons, right: bool, downs: u32) -> Result<Option<Vec<u8>>> {
    // Frames to keep pressing A for the questions and messages, and the save memory has to stay
    // the same for before it counts as written.
    let (answer, settle) = match kind {
        MachineKind::Nds => (1800u64, 600u64),
        MachineKind::Gba => (1200, 300),
        _ => (900, 180),
    };
    emu.restore(base);
    // A moment first: a DS game ignores a press in the first frames after a state loads. Its
    // games read the buttons every other frame, so presses are held longer.
    let (on, off) = if kind == MachineKind::Nds { (8, 16) } else { (4, 8) };
    hold(emu, Buttons::NONE, 0, 30);
    hold(emu, open, on, 40);
    if right {
        hold(emu, Buttons::RIGHT, on, off);
    }
    for _ in 0..downs {
        hold(emu, Buttons::DOWN, on, off);
    }
    let mut changed = false;
    for f in 0..answer {
        emu.run_frame(if f % 12 < 6 { Buttons::A } else { Buttons::NONE });
        if f % 10 == 0 {
            if saved_part(kind, &b.battery(emu)) != saved_part(kind, before) {
                changed = true;
                break;
            }
            // Not the save: the menu closed and A talked to the trainer.
            if b.in_battle(emu) {
                break;
            }
        }
    }
    if !changed {
        return Ok(None);
    }
    // Let the game finish writing (some save in parts over many frames).
    let mut last = b.battery(emu);
    let mut quiet = 0u64;
    let mut waited = 0u64;
    while quiet < settle {
        for _ in 0..10 {
            emu.run_frame(Buttons::NONE);
        }
        waited += 10;
        let now = b.battery(emu);
        if saved_part(kind, &now) == saved_part(kind, &last) {
            quiet += 10;
        } else {
            quiet = 0;
            last = now;
        }
        if waited > 20 * settle {
            bail!("saving the game did not finish");
        }
    }
    Ok(Some(last))
}

/// Hold `button` for `on` frames, then nothing for `off`.
fn hold(emu: &mut dyn Machine, button: Buttons, on: u32, off: u32) {
    for _ in 0..on {
        emu.run_frame(button);
    }
    for _ in 0..off {
        emu.run_frame(Buttons::NONE);
    }
}

/// The expected time to win, and how it spreads, from a win rate and what each part takes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExpectedTime {
    /// Seconds, on average, from the first attempt's opening to the end of the winning battle.
    pub mean: f64,
    /// Seconds within which half the time / nine times in ten it is won.
    pub median: f64,
    pub p90: f64,
    /// Attempts, on average (1 / win rate).
    pub attempts: f64,
}

/// The expected time to win with win rate `p`, given (in seconds) the first attempt's opening,
/// the average won and lost battle, and each reset (power-on to the top of turn 1 again). Every
/// lost attempt costs a loss and a reset; `None` when the battle is never won.
pub fn expected_time(p: f64, opening: f64, win: f64, loss: f64, reset: f64) -> Option<ExpectedTime> {
    if p.is_nan() || p <= 0.0 {
        return None;
    }
    let p = p.min(1.0);
    let per_loss = loss + reset;
    // Attempts needed for a chance `q` of having won: the least k with 1 - (1 - p)^k >= q.
    let attempts_for = |q: f64| if p >= 1.0 { 1.0 } else { ((1.0 - q).ln() / (1.0 - p).ln()).ceil().max(1.0) };
    let time_for = |k: f64| opening + (k - 1.0) * per_loss + win;
    Some(ExpectedTime {
        mean: opening + (1.0 - p) / p * per_loss + win,
        median: time_for(attempts_for(0.5)),
        p90: time_for(attempts_for(0.9)),
        attempts: 1.0 / p,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_time_counts_losses_and_resets() {
        // Certain win: the opening and one battle.
        let t = expected_time(1.0, 5.0, 60.0, 40.0, 30.0).unwrap();
        assert_eq!((t.mean, t.median, t.p90, t.attempts), (65.0, 65.0, 65.0, 1.0));
        // Half the time: one loss and reset on average before the win.
        let t = expected_time(0.5, 5.0, 60.0, 40.0, 30.0).unwrap();
        assert_eq!(t.mean, 5.0 + 70.0 + 60.0);
        assert_eq!(t.median, 65.0);
        // 1 - 0.5^4 = 0.9375 >= 0.9 after four attempts, three of them lost.
        assert_eq!(t.p90, 5.0 + 3.0 * 70.0 + 60.0);
        assert!(expected_time(0.0, 5.0, 60.0, 40.0, 30.0).is_none());
    }
}
