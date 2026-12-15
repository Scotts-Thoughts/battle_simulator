//! Play the opening once: from a state next to the trainer, talk to them, let the battle start,
//! and stop at the very top of the first turn (before the enemy AI picks its move). Every run
//! starts from that snapshot, so nothing random has happened yet.

use crate::backend::{BattleInfo, MachineKind, MonInfo, PATCHED_NOTE, PartyMember, lead_slot};
use crate::edit::MonConfig;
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
    /// Your Pokémon as it should be (see [`crate::edit`]): written into the state first.
    pub mon: Option<MonConfig>,
}

impl Default for SetupOptions {
    fn default() -> Self {
        SetupOptions { fast: true, opener: vec![Buttons::A], opener_frames: 3600, mon: None }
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
    /// Your Pokémon as the state has it, before any change (`None` where the game cannot say).
    pub lead: Option<MonConfig>,
    /// The change made to it ([`SetupOptions::mon`]), and how it went where it was not simple.
    pub mon: Option<MonConfig>,
    pub mon_note: Option<String>,
    /// Your party as the state has it, before any of it was left out ([`MonConfig::benched`]);
    /// empty where the game cannot say.
    pub party: Vec<PartyMember>,
}

/// The player's lead party mon as stored before the battle (for `inspect` on an overworld state).
pub fn read_lead(game: &Game, emu: &dyn Machine) -> (MonInfo, u8) {
    game.backend.lead(emu)
}

pub fn apply_speed_flags(game: &Game, emu: &mut dyn Machine) {
    game.backend.apply_speed_flags(emu)
}

/// Fewer frames than any battle intro with its send-outs takes, even with instant text.
const MIN_INTRO_FRAMES: u64 = 120;

/// Run the opening on `emu` (already holding the user's state) and snapshot the top of turn 1.
pub fn prepare_loaded(game: &Game, emu: &mut dyn Machine, machine: MachineKind, opts: &SetupOptions) -> Result<Prepared> {
    let b = &*game.backend;
    let start = emu.frames();
    if opts.fast {
        b.apply_speed_flags(emu);
    }
    let lead = b.lead_config(emu);
    let party = b.party(emu);
    // A change saved before the experience was kept has the experience the game would write.
    let mut wanted = opts.mon.clone().map(|mut cfg| {
        if cfg.exp.is_none()
            && let Some(l) = lead.as_ref().filter(|l| l.species == cfg.species)
        {
            let range = b.exp_range(cfg.species, cfg.form, cfg.level);
            cfg.exp = l.exp.map(|old| crate::edit::exp_to_write(&cfg, l.level, old, range));
        }
        cfg
    });
    // Party members left out: their HP goes to 0 before anything else (the lead stays the lead).
    let benched = wanted.as_mut().map(|c| std::mem::take(&mut c.benched)).unwrap_or_default();
    if !benched.is_empty() {
        if let Some(&s) = benched.iter().find(|&&s| s as usize >= party.len()) {
            bail!("party slot {} cannot be left out: this state's party has {} Pokémon", s + 1, party.len());
        }
        if let Some(l) = lead_slot(&party)
            && benched.contains(&(l as u8))
        {
            bail!("{} leads the party, so it cannot be left out", game.data.species_name(party[l].species));
        }
        b.bench_party(emu, &benched)?;
    }
    let mon = match (&wanted, &lead) {
        (Some(cfg), _) if lead.as_ref() == Some(cfg) => None,
        (Some(cfg), Some(l)) => {
            // Another species: the lead becomes one first, then takes the rest of the change.
            if cfg.species != l.species {
                b.write_lead_species(emu, cfg.species)?;
            }
            b.write_lead_config(emu, cfg)?;
            Some(cfg.clone())
        }
        (Some(_), None) => bail!("this state has no Pokémon whose settings could be changed"),
        (None, _) => None,
    };
    // Saved in a battle that already built your Pokémon's data: change that too, before the rest
    // of the intro plays (its send-out then acts on the change: Intimidate, weather, ...).
    let patched_early = match (&mon, &lead) {
        (Some(cfg), Some(original)) if b.in_battle(emu) => b.patch_battle_lead(emu, cfg, original)?,
        _ => false,
    };
    let intro_start = emu.frames();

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
    // Built during the intro from data the change missed (should not happen), or changed with
    // hardly any intro left: the send-out did not see the change.
    let patched_late = match (&mon, &lead) {
        (Some(cfg), Some(original)) => b.patch_battle_lead(emu, cfg, original)?,
        _ => false,
    };
    // Another species only takes where the battle builds your Pokémon from the party after the
    // change: not in a state saved once it was sent out.
    if let (Some(cfg), Some(l)) = (&mon, &lead)
        && cfg.species != l.species
        && b.state(emu).me.species != cfg.species
    {
        bail!(
            "{} was already sent out in this state, so it cannot become {}: use a state saved in the overworld facing the trainer, \
             or one made from a replay (Load replay)",
            game.data.species_name(l.species),
            game.data.species_name(cfg.species)
        );
    }
    let mon_note = (patched_late || patched_early && emu.frames() - intro_start < MIN_INTRO_FRAMES).then(|| PATCHED_NOTE.to_string());
    let info = b.battle_info(emu);
    // The change as asked for, the party members left out with it.
    let mon = if benched.is_empty() { mon } else { mon.or(wanted).map(|c| MonConfig { benched, ..c }) };
    Ok(Prepared { snapshot: emu.save_state(), machine, info, opening_frames: emu.frames() - start, started_mid_battle, lead, mon, mon_note, party })
}

pub fn prepare(game: &Game, state: &[u8], opts: &SetupOptions) -> Result<Prepared> {
    let machine = game.backend.machine_kind_for_state(state)?;
    let mut emu = game.machine(machine)?;
    game.backend.load_state(emu.as_mut(), state)?;
    prepare_loaded(game, emu.as_mut(), machine, opts)
}
