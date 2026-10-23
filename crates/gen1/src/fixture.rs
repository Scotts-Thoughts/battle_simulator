//! Test fixtures without playing the game: start a new game, give the player a party built to
//! order, and queue a trainer battle the way the overworld loop starts one (`wCurOpponent` =
//! `OPP_ID_OFFSET` + class, `wTrainerNo`). The result is an overworld save state from which the
//! battle starts by itself, the same shape as a state saved next to a trainer.

use crate::addrs::Addrs;
use crate::rom::{OPP_ID_OFFSET, RomData};
use crate::screen::Tilemap;
use crate::state::{NAME_LENGTH, PARTYMON_STRUCT_LENGTH};
use anyhow::{Result, bail};
use crystal::charmap::encode;
use emu::{Buttons, Emulator, Mem};

/// One party member to build.
#[derive(Clone, Debug)]
pub struct MonSpec {
    /// Internal species id.
    pub species: u8,
    pub level: u8,
    pub moves: [u8; 4],
    /// Attack, Defense, Speed, Special DVs (0-15).
    pub dvs: [u8; 4],
    /// Stat experience for every stat.
    pub stat_exp: u16,
    /// Current HP (default: full).
    pub hp: Option<u16>,
    /// Status byte as the game stores it (default 0).
    pub status: u8,
}

impl MonSpec {
    /// Parse `SPECIES:LEVEL:Move1,Move2,...[:ITEM[:HP[:STATUS]]]` (Generation 1 has no held items, so
    /// ITEM must be empty), e.g. `Nidoking:40:Thunderbolt,Earthquake`. STATUS is psn, brn, par, frz
    /// or slp.
    pub fn parse(text: &str, rom: &RomData) -> Result<MonSpec> {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() < 3 {
            bail!("expected SPECIES:LEVEL:MOVE,MOVE,...[::HP[:STATUS]], got `{text}`");
        }
        let Some(species) = rom.find_species(parts[0]) else { bail!("unknown species `{}`", parts[0]) };
        let level: u8 = parts[1].trim().parse()?;
        if !(1..=100).contains(&level) {
            bail!("level must be 1-100");
        }
        let mut moves = [0u8; 4];
        for (i, m) in parts[2].split(',').filter(|s| !s.trim().is_empty()).enumerate() {
            if i >= 4 {
                bail!("at most four moves");
            }
            let Some(mv) = rom.find_move(m.trim()) else { bail!("unknown move `{}`", m.trim()) };
            moves[i] = mv.id;
        }
        if let Some(item) = parts.get(3)
            && !item.trim().is_empty()
        {
            bail!("Generation 1 has no held items (`{}`)", item.trim());
        }
        let hp = match parts.get(4).map(|s| s.trim()) {
            Some(s) if !s.is_empty() => Some(s.parse::<u16>()?),
            _ => None,
        };
        let status = match parts.get(5).map(|s| s.trim().to_ascii_lowercase()) {
            None => 0,
            Some(s) => match s.as_str() {
                "" | "none" => 0,
                "psn" => 1 << 3,
                "brn" => 1 << 4,
                "frz" => 1 << 5,
                "par" => 1 << 6,
                "slp" => 3,
                other => bail!("unknown status `{other}` (psn, brn, par, frz, slp)"),
            },
        };
        Ok(MonSpec { species, level, moves, dvs: [15; 4], stat_exp: 65535, hp, status })
    }
}

/// Generation 1 stat formula.
pub fn calc_stat(base: u8, dv: u8, stat_exp: u16, level: u8, is_hp: bool) -> u16 {
    let mut e = (stat_exp as f64).sqrt().ceil() as u32;
    if e > 255 {
        e = 255;
    }
    let core = ((base as u32 + dv as u32) * 2 + e / 4) * level as u32 / 100;
    (if is_hp { core + level as u32 + 10 } else { core + 5 }).min(999) as u16
}

/// Frames [`FixtureBuilder::continue_game`] waits with the player free to act before it stops.
pub const CONTINUE_QUIET_FRAMES: u64 = 90;

pub struct FixtureBuilder<'a> {
    pub emu: &'a mut Emulator,
    pub addrs: &'a Addrs,
    pub rom: &'a RomData,
    pub verbose: bool,
}

impl FixtureBuilder<'_> {
    fn screen_text(&self) -> String {
        Tilemap::read(self.emu, self.addrs).to_text()
    }

    /// In the overworld: not in battle, the player's sprite loaded, no text box on screen.
    fn in_overworld(&self) -> bool {
        let a = self.addrs;
        let r = |s: crystal::Sym| self.emu.read(s.bank, s.addr);
        r(a.wIsInBattle) == 0 && r(a.wSpritePlayerStateData1PictureID) != 0 && !Tilemap::read(self.emu, a).has_box()
    }

    /// From power-on, play through the new-game intro (picking the first preset names) until the
    /// player stands in their room.
    pub fn new_game(&mut self, max_frames: u64) -> Result<()> {
        let mut quiet = 0u32;
        let mut f = 0u64;
        while f < max_frames {
            let text = self.screen_text();
            if text.contains("NEW NAME") {
                // Preset name list: move off NEW NAME to the first preset name.
                for b in [Buttons::DOWN, Buttons::NONE, Buttons::NONE, Buttons::A, Buttons::NONE, Buttons::NONE] {
                    for _ in 0..4 {
                        self.emu.run_frame(b);
                        f += 1;
                    }
                }
                continue;
            }
            if f > 1200 && self.in_overworld() {
                quiet += 1;
                self.emu.run_frame(Buttons::NONE);
                f += 1;
                if quiet > 120 {
                    if self.verbose {
                        eprintln!("overworld reached after {f} frames");
                    }
                    return Ok(());
                }
                continue;
            }
            quiet = 0;
            let b = if f < 600 { if f % 20 < 6 { Buttons::START } else { Buttons::NONE } } else if f % 12 < 6 { Buttons::A } else { Buttons::NONE };
            self.emu.run_frame(b);
            f += 1;
            if self.verbose && f.is_multiple_of(500) {
                eprintln!("frame {f}\n{text}\n");
            }
        }
        bail!("did not reach the overworld within {max_frames} frames:\n{}", self.screen_text())
    }

    /// From power-on with battery save data loaded, choose CONTINUE and stop as soon as the
    /// player is standing in the overworld (without pressing anything there).
    pub fn continue_game(&mut self, max_frames: u64) -> Result<()> {
        let mut seen_menu = false;
        let mut quiet = 0u32;
        for f in 0..max_frames {
            let text = self.screen_text();
            let b = if text.contains("CONTINUE") || text.contains("BADGES") {
                seen_menu = true;
                quiet = 0;
                if f % 12 < 6 { Buttons::A } else { Buttons::NONE }
            } else if !seen_menu {
                if f % 20 < 6 { Buttons::START } else { Buttons::NONE }
            } else {
                if self.in_overworld() {
                    quiet += 1;
                    if quiet > CONTINUE_QUIET_FRAMES as u32 {
                        return Ok(());
                    }
                } else {
                    quiet = 0;
                }
                Buttons::NONE
            };
            self.emu.run_frame(b);
        }
        bail!("did not reach the overworld from CONTINUE within {max_frames} frames:\n{}", self.screen_text())
    }

    /// Replace the player's party with `mons`.
    pub fn set_party(&mut self, mons: &[MonSpec]) -> Result<()> {
        let a = self.addrs.clone();
        if mons.is_empty() || mons.len() > 6 {
            bail!("a party has one to six Pokémon");
        }
        self.emu.write(a.wPartyCount.bank, a.wPartyCount.addr, &[mons.len() as u8]);
        let mut species: Vec<u8> = mons.iter().map(|m| m.species).collect();
        species.push(0xff);
        self.emu.write(a.wPartySpecies.bank, a.wPartySpecies.addr, &species);
        let player_name = self.emu.read_bytes(a.wPlayerName.bank, a.wPlayerName.addr, NAME_LENGTH as usize);
        let player_id = self.emu.read_bytes(a.wPlayerID.bank, a.wPlayerID.addr, 2);
        for (i, m) in mons.iter().enumerate() {
            let Some(base) = self.rom.base_of(m.species) else { bail!("species {} has no base stats", m.species) };
            let dv_hp = ((m.dvs[0] & 1) << 3) | ((m.dvs[1] & 1) << 2) | ((m.dvs[2] & 1) << 1) | (m.dvs[3] & 1);
            let max_hp = calc_stat(base.stats[0], dv_hp, m.stat_exp, m.level, true);
            let stat = |bi: usize, dv: u8| calc_stat(base.stats[bi], dv, m.stat_exp, m.level, false);
            let stats = [stat(1, m.dvs[0]), stat(2, m.dvs[1]), stat(3, m.dvs[2]), stat(4, m.dvs[3])];
            let exp = self.rom.exp_at_level(base.growth_rate, m.level);
            let mut s = vec![0u8; PARTYMON_STRUCT_LENGTH as usize];
            s[0] = m.species;
            s[1..3].copy_from_slice(&m.hp.unwrap_or(max_hp).min(max_hp).to_be_bytes());
            s[3] = m.level;
            s[4] = m.status;
            s[5] = base.types[0];
            s[6] = base.types[1];
            s[7] = base.catch_rate;
            s[8..12].copy_from_slice(&m.moves);
            s[12..14].copy_from_slice(&player_id);
            s[14..17].copy_from_slice(&exp.to_be_bytes()[1..]);
            for k in 0..5 {
                s[17 + k * 2..19 + k * 2].copy_from_slice(&m.stat_exp.to_be_bytes());
            }
            s[27] = (m.dvs[0] << 4) | m.dvs[1];
            s[28] = (m.dvs[2] << 4) | m.dvs[3];
            for k in 0..4 {
                s[29 + k] = if m.moves[k] == 0 { 0 } else { self.rom.moves.get(m.moves[k] as usize).map(|mv| mv.pp).unwrap_or(0) };
            }
            s[33] = m.level;
            s[34..36].copy_from_slice(&max_hp.to_be_bytes());
            for k in 0..4 {
                s[36 + k * 2..38 + k * 2].copy_from_slice(&stats[k].to_be_bytes());
            }
            let at = a.wPartyMon1.offset(i as u16 * PARTYMON_STRUCT_LENGTH);
            self.emu.write(at.bank, at.addr, &s);
            let ot = a.wPartyMonOT.offset(i as u16 * NAME_LENGTH);
            self.emu.write(ot.bank, ot.addr, &player_name);
            let mut nick = encode(self.rom.species_name(m.species));
            nick.resize(NAME_LENGTH as usize, 0x50);
            let nk = a.wPartyMonNicks.offset(i as u16 * NAME_LENGTH);
            self.emu.write(nk.bank, nk.addr, &nick);
        }
        Ok(())
    }

    pub fn set_badges(&mut self, badges: u8) {
        let a = self.addrs;
        self.emu.write(a.wObtainedBadges.bank, a.wObtainedBadges.addr, &[badges]);
    }

    /// Start a battle with trainer `class`, number `no`, on the overworld loop's next pass.
    pub fn queue_trainer_battle(&mut self, class: u8, no: u8) {
        let a = self.addrs;
        self.emu.write(a.wCurOpponent.bank, a.wCurOpponent.addr, &[OPP_ID_OFFSET + class]);
        self.emu.write(a.wTrainerNo.bank, a.wTrainerNo.addr, &[no]);
    }
}
