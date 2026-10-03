//! Play the opening once: from a state next to the trainer, talk to them, let the battle start,
//! and stop at the very top of the first turn (`BattleTurn`, before the enemy AI picks its move).
//! Every run starts from that snapshot, so nothing random has happened yet.

use crate::game::Game;
use anyhow::{Result, bail};
use crystal::charmap::decode_name;
use crystal::screen::Tilemap;
use crystal::state::{BattleMon, PARTYMON_STRUCT_LENGTH, PartyMon};
use emu::{Buttons, Emulator, Mem};
use serde::Serialize;

/// `wOptions` bits.
pub const NO_TEXT_SCROLL: u8 = 1 << 4;
pub const BATTLE_SHIFT_SET: u8 = 1 << 6;
pub const BATTLE_SCENE_OFF: u8 = 1 << 7;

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

#[derive(Clone, Debug, Serialize)]
pub struct MonInfo {
    pub species: u8,
    pub species_name: String,
    pub level: u8,
    pub item: u8,
    pub moves: [u8; 4],
    pub pp: [u8; 4],
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub stats: [u16; 5],
}

#[derive(Clone, Debug, Serialize)]
pub struct BattleInfo {
    pub trainer_class: u8,
    pub trainer_id: u8,
    pub class_name: String,
    pub trainer_name: String,
    pub foe_party: Vec<MonInfo>,
    pub me: MonInfo,
    pub my_nickname: String,
    pub my_party_size: u8,
    pub johto_badges: u8,
    pub kanto_badges: u8,
    pub options: u8,
}

pub struct Prepared {
    /// SameBoy state at the top of turn 1.
    pub snapshot: Vec<u8>,
    pub info: BattleInfo,
    /// Frames the opening took (not part of any run).
    pub opening_frames: u64,
    /// The state was saved mid-battle, so the first turn's AI choice is fixed (see the report).
    pub started_mid_battle: bool,
}

fn mon_info(game: &Game, m: &PartyMon) -> MonInfo {
    MonInfo {
        species: m.species,
        species_name: game.data.species_name(m.species).to_string(),
        level: m.level,
        item: m.item,
        moves: m.moves,
        pp: m.pp.map(|p| p & 0x3f),
        hp: m.hp,
        max_hp: m.max_hp,
        stats: m.stats,
    }
}

fn battle_mon_info(game: &Game, m: &BattleMon) -> MonInfo {
    MonInfo {
        species: m.species,
        species_name: game.data.species_name(m.species).to_string(),
        level: m.level,
        item: m.item,
        moves: m.moves,
        pp: m.pp.map(|p| p & 0x3f),
        hp: m.hp,
        max_hp: m.max_hp,
        stats: m.stats,
    }
}

pub fn read_battle_info(game: &Game, emu: &impl Mem) -> BattleInfo {
    let a = &game.addrs;
    let r = |s: crystal::Sym| emu.read(s.bank, s.addr);
    let count = r(a.wOTPartyCount).min(6);
    let foe_party = (0..count as u16)
        .map(|i| mon_info(game, &PartyMon::read(emu, a.wOTPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH))))
        .collect();
    let me = BattleMon::read(emu, a.wBattleMon);
    let class = r(a.wOtherTrainerClass);
    BattleInfo {
        trainer_class: class,
        trainer_id: r(a.wOtherTrainerID),
        class_name: game.data.trainer_class_name(class).to_string(),
        trainer_name: game
            .data
            .trainers
            .iter()
            .find(|t| t.class == class && t.id == emu.read(a.wOtherTrainerID.bank, a.wOtherTrainerID.addr))
            .map(|t| t.name.clone())
            .unwrap_or_else(|| decode_name(&emu.read_bytes(a.wOTPlayerName.bank, a.wOTPlayerName.addr, 11))),
        foe_party,
        me: battle_mon_info(game, &me),
        my_nickname: decode_name(&emu.read_bytes(a.wBattleMonNickname.bank, a.wBattleMonNickname.addr, 11)),
        my_party_size: r(a.wPartyCount),
        johto_badges: r(a.wJohtoBadges),
        kanto_badges: r(a.wKantoBadges),
        options: r(a.wOptions),
    }
}

/// The player's lead party mon as stored before the battle (for `inspect` on an overworld state).
pub fn read_lead(game: &Game, emu: &impl Mem) -> (MonInfo, u8) {
    let a = &game.addrs;
    let m = PartyMon::read(emu, a.wPartyMon1);
    (mon_info(game, &m), emu.read(a.wPartyCount.bank, a.wPartyCount.addr))
}

pub fn apply_speed_flags(game: &Game, emu: &mut Emulator) {
    let a = &game.addrs;
    let o = emu.read(a.wOptions.bank, a.wOptions.addr);
    let o = (o & !0x07) | 0x01 | NO_TEXT_SCROLL | BATTLE_SHIFT_SET | BATTLE_SCENE_OFF;
    emu.write(a.wOptions.bank, a.wOptions.addr, &[o]);
}

fn at_battle_turn(game: &Game, emu: &Emulator) -> bool {
    let bt = game.addrs.BattleTurn;
    emu.registers().pc == bt.addr && emu.read(game.addrs.hROMBank.bank, game.addrs.hROMBank.addr) == bt.bank
}

/// Run the opening on `emu` (already holding the user's state) and snapshot the top of turn 1.
pub fn prepare_loaded(game: &Game, emu: &mut Emulator, opts: &SetupOptions) -> Result<Prepared> {
    let a = &game.addrs;
    let start = emu.frames();
    if opts.fast {
        apply_speed_flags(game, emu);
    }
    let in_battle = |emu: &Emulator| emu.read(a.wBattleMode.bank, a.wBattleMode.addr) != 0;

    let mut started_mid_battle = false;
    if in_battle(emu) {
        // Saved during a battle. If it is sitting at a menu, the first turn is already set up.
        if !matches!(Tilemap::read(emu, a).screen(), crystal::screen::Screen::Other) {
            started_mid_battle = true;
        }
    } else {
        let opener = if opts.opener.is_empty() { vec![Buttons::A] } else { opts.opener.clone() };
        let mut f = 0u64;
        while !in_battle(emu) {
            if f >= opts.opener_frames {
                bail!(
                    "the battle did not start after {} frames of pressing {:?}; save the state facing the trainer \
                     (or pass a different --opener)",
                    opts.opener_frames,
                    opener
                );
            }
            // Hold each button 6 frames, release 6 (shorter presses can be missed).
            let b = if f % 12 < 6 { opener[(f / 12) as usize % opener.len()] } else { Buttons::NONE };
            emu.run_frame(b);
            f += 1;
        }
    }

    if !started_mid_battle {
        // Advance through the intro (B only answers text) until the first turn begins.
        let mut f = 0u64;
        loop {
            if f > 4000 {
                bail!("the battle started but turn 1 never began (is this a trainer battle?)");
            }
            emu.set_buttons(if f % 12 < 6 { Buttons::B } else { Buttons::NONE });
            if emu.run_until(1, |e| at_battle_turn(game, e)) {
                break;
            }
            f += 1;
        }
        emu.set_buttons(Buttons::NONE);
    }
    if emu.read(a.wBattleMode.bank, a.wBattleMode.addr) != 2 {
        bail!("this is a wild battle; the simulator handles trainer battles");
    }
    if emu.read(a.wLinkMode.bank, a.wLinkMode.addr) != 0 {
        bail!("link battles are not supported");
    }
    let info = read_battle_info(game, emu);
    Ok(Prepared { snapshot: emu.save_state(), info, opening_frames: emu.frames() - start, started_mid_battle })
}

pub fn prepare(game: &Game, state: &[u8], opts: &SetupOptions) -> Result<Prepared> {
    let mut emu = game.emulator();
    emu.load_state(state)?;
    prepare_loaded(game, &mut emu, opts)
}
