//! Play the opening once: from a state next to the trainer, talk to them, let the battle start,
//! and stop at the very top of the first turn (before the enemy AI picks its move). Every run
//! starts from that snapshot, so nothing random has happened yet.

use crate::backend::{BattleInfo, MachineKind, MonInfo};
use crate::game::Game;
use anyhow::{Result, bail};
use emu::{Buttons, Machine};

#[derive(Clone, Debug)]
pub struct SetupOptions {
    /// Instant text, battle animations off, SET battle style. Changes timing only.
    pub fast: bool,
    /// Buttons pressed (one after another, repeating) until the battle starts.
    pub opener: Vec<Buttons>,
    /// Give up on the opener after this many frames.
    pub opener_frames: u64,
}

impl Default for SetupOptions {
    fn default() -> Self {
        SetupOptions { fast: true, opener: vec![Buttons::A], opener_frames: 3600 }
    }
}

pub struct Prepared {
    /// Emulator state at the top of turn 1.
    pub snapshot: Vec<u8>,
    /// The machine the snapshot belongs to.
    pub machine: MachineKind,
    pub info: BattleInfo,
    /// Frames the opening took (not part of any run).
    pub opening_frames: u64,
    /// The state was saved mid-battle, so the first turn's AI choice is fixed (see the report).
    pub started_mid_battle: bool,
}

/// The player's lead party mon as stored before the battle (for `inspect` on an overworld state).
pub fn read_lead(game: &Game, emu: &dyn Machine) -> (MonInfo, u8) {
    game.backend.lead(emu)
}

pub fn apply_speed_flags(game: &Game, emu: &mut dyn Machine) {
    game.backend.apply_speed_flags(emu)
}

/// Run the opening on `emu` (already holding the user's state) and snapshot the top of turn 1.
pub fn prepare_loaded(game: &Game, emu: &mut dyn Machine, machine: MachineKind, opts: &SetupOptions) -> Result<Prepared> {
    let b = &*game.backend;
    let start = emu.frames();
    if opts.fast {
        b.apply_speed_flags(emu);
    }

    let mut started_mid_battle = false;
    if b.in_battle(emu) {
        // Saved during a battle. If it is sitting at a menu, the first turn is already set up.
        if b.at_menu(emu) {
            started_mid_battle = true;
        }
    } else {
        let opener = if opts.opener.is_empty() { vec![Buttons::A] } else { opts.opener.clone() };
        let mut f = 0u64;
        while !b.in_battle(emu) {
            if f >= opts.opener_frames {
                bail!(
                    "the battle did not start after {} frames of pressing {:?}; save the state facing the trainer \
                     (or pass a different --opener)",
                    opts.opener_frames,
                    opener
                );
            }
            // Hold each button 6 frames, release 6 (shorter presses can be missed).
            let button = if f % 12 < 6 { opener[(f / 12) as usize % opener.len()] } else { Buttons::NONE };
            emu.run_frame(button);
            f += 1;
        }
    }

    if !started_mid_battle {
        b.reach_first_turn(emu)?;
    }
    b.check_battle(emu)?;
    let info = b.battle_info(emu);
    Ok(Prepared { snapshot: emu.save_state(), machine, info, opening_frames: emu.frames() - start, started_mid_battle })
}

pub fn prepare(game: &Game, state: &[u8], opts: &SetupOptions) -> Result<Prepared> {
    let machine = game.backend.machine_kind_for_state(state)?;
    let mut emu = game.machine(machine)?;
    game.backend.load_state(emu.as_mut(), state)?;
    prepare_loaded(game, emu.as_mut(), machine, opts)
}
