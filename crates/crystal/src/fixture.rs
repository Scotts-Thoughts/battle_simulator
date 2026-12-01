//! Test fixtures without playing the game: start a new game, give the player a party built to
//! order, and queue a trainer battle through the game's own script engine. The result is an
//! overworld save state from which the battle starts by itself, the same shape as a state saved
//! next to a trainer (the opener's A presses are harmless).

use crate::addrs::Addrs;
use crate::charmap::{decode_screen_row, encode};
use crate::rom::RomData;
use crate::state::PARTYMON_STRUCT_LENGTH;
use crate::symbols::Symbols;
use anyhow::{Result, bail};
use emu::{Buttons, Emulator, Mem};

/// One party member to build.
#[derive(Clone, Debug)]
pub struct MonSpec {
    pub species: u8,
    pub level: u8,
    pub moves: [u8; 4],
    pub item: u8,
    /// Attack, Defense, Speed, Special DVs (0-15).
    pub dvs: [u8; 4],
    /// Stat experience for every stat.
    pub stat_exp: u16,
    pub happiness: u8,
    /// Current HP (default: full).
    pub hp: Option<u16>,
    /// Status byte as the game stores it (default 0).
    pub status: u8,
}

impl MonSpec {
    /// Parse `SPECIES:LEVEL:Move1,Move2,...[:ITEM[:HP[:STATUS]]]`, e.g.
    /// `Jigglypuff:62:Curse,Return,Rest,Attract:Leftovers`. STATUS is psn, brn, par, frz or slp.
    pub fn parse(text: &str, rom: &RomData) -> Result<MonSpec> {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() < 3 {
            bail!("expected SPECIES:LEVEL:MOVE,MOVE,...[:ITEM[:HP[:STATUS]]], got `{text}`");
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
        let item = match parts.get(3) {
            Some(name) if !name.trim().is_empty() => match rom.find_item(name.trim()) {
                Some(it) => it.id,
                None => bail!("unknown item `{}`", name.trim()),
            },
            _ => 0,
        };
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
        Ok(MonSpec { species: species.species, level, moves, item, dvs: [15; 4], stat_exp: 65535, happiness: 255, hp, status })
    }
}

/// Gen 2 stat formula.
pub fn calc_stat(base: u8, dv: u8, stat_exp: u16, level: u8, is_hp: bool) -> u16 {
    let mut e = (stat_exp as f64).sqrt().ceil() as u32;
    if e > 255 {
        e = 255;
    }
    let core = ((base as u32 + dv as u32) * 2 + e / 4) * level as u32 / 100;
    (if is_hp { core + level as u32 + 10 } else { core + 5 }) as u16
}

/// Experience needed for `level` under a growth rate (`GrowthRates` row from the ROM).
pub fn exp_at_level(rom: &[u8], syms: &Symbols, growth_rate: u8, level: u8) -> Result<u32> {
    let t = syms.require("GrowthRates")?.rom_offset() + growth_rate as usize * 4;
    let (num, den) = ((rom[t] >> 4) as i64, (rom[t] & 0xf) as i64);
    let b = rom[t + 1];
    let quad = if b & 0x80 != 0 { -((b & 0x7f) as i64) } else { b as i64 };
    let (lin, sub) = (rom[t + 2] as i64, rom[t + 3] as i64);
    let n = level as i64;
    let v = num * n * n * n / den + quad * n * n + lin * n - sub;
    Ok(v.max(0) as u32)
}

/// Frames [`FixtureBuilder::continue_game`] waits with the player free to act before it stops.
pub const CONTINUE_QUIET_FRAMES: u64 = 90;

pub struct FixtureBuilder<'a> {
    pub emu: &'a mut Emulator,
    pub addrs: &'a Addrs,
    pub rom: &'a RomData,
    pub syms: &'a Symbols,
    pub verbose: bool,
}

impl FixtureBuilder<'_> {
    fn screen_text(&self) -> String {
        let t = self.addrs.wTilemap;
        (0..18u16)
            .map(|row| decode_screen_row(&self.emu.read_bytes(t.bank, t.addr + row * 20, 20)))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn map(&self) -> (u8, u8) {
        let a = self.addrs;
        (self.emu.read(a.wMapGroup.bank, a.wMapGroup.addr), self.emu.read(a.wMapNumber.bank, a.wMapNumber.addr))
    }

    /// From power-on, play through the new-game intro (picking the first preset name) until the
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
            let has_box = text.contains('┌') || text.contains('│');
            let (group, number) = self.map();
            if group != 0 && number != 0 && !has_box {
                quiet += 1;
                self.emu.run_frame(Buttons::NONE);
                f += 1;
                if quiet > 120 {
                    if self.verbose {
                        eprintln!("overworld reached after {f} frames (map {group}.{number})");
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
                eprintln!("frame {f} map {group}.{number}\n{text}\n");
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
                let (group, number) = self.map();
                let has_box = text.contains('┌') || text.contains('│');
                if group != 0 && number != 0 && !has_box {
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
    pub fn set_party(&mut self, mons: &[MonSpec], rom_bytes: &[u8]) -> Result<()> {
        let a = self.addrs.clone();
        if mons.is_empty() || mons.len() > 6 {
            bail!("a party has one to six Pokémon");
        }
        let (b, base_addr) = (a.wPartyCount.bank, a.wPartyCount.addr);
        self.emu.write(b, base_addr, &[mons.len() as u8]);
        let mut species: Vec<u8> = mons.iter().map(|m| m.species).collect();
        species.push(0xff);
        self.emu.write(a.wPartySpecies.bank, a.wPartySpecies.addr, &species);
        let player_name = self.emu.read_bytes(a.wPlayerName.bank, a.wPlayerName.addr, 11);
        // The player's own trainer ID, so the Pokémon obey whatever the badges (a traded one obeys
        // only up to the level the badges allow).
        let player_id = self.syms.get("wPlayerID").map(|s| self.emu.read_bytes(s.bank, s.addr, 2)).unwrap_or_else(|| vec![0x12, 0x34]);
        for (i, m) in mons.iter().enumerate() {
            let base = &self.rom.species[m.species as usize];
            let dv_hp = ((m.dvs[0] & 1) << 3) | ((m.dvs[1] & 1) << 2) | ((m.dvs[2] & 1) << 1) | (m.dvs[3] & 1);
            let max_hp = calc_stat(base.stats[0], dv_hp, m.stat_exp, m.level, true);
            let stat = |bi: usize, dv: u8| calc_stat(base.stats[bi], dv, m.stat_exp, m.level, false);
            let stats = [stat(1, m.dvs[0]), stat(2, m.dvs[1]), stat(3, m.dvs[2]), stat(4, m.dvs[3]), stat(5, m.dvs[3])];
            let exp = exp_at_level(rom_bytes, self.syms, base.growth_rate, m.level)?;
            let mut s = vec![0u8; PARTYMON_STRUCT_LENGTH as usize];
            s[0] = m.species;
            s[1] = m.item;
            s[2..6].copy_from_slice(&m.moves);
            s[6..8].copy_from_slice(&player_id);
            s[8..11].copy_from_slice(&exp.to_be_bytes()[1..]);
            for k in 0..5 {
                s[11 + k * 2..13 + k * 2].copy_from_slice(&m.stat_exp.to_be_bytes());
            }
            s[21] = (m.dvs[0] << 4) | m.dvs[1];
            s[22] = (m.dvs[2] << 4) | m.dvs[3];
            for k in 0..4 {
                s[23 + k] = self.rom.moves.get(m.moves[k] as usize).map(|mv| if m.moves[k] == 0 { 0 } else { mv.pp }).unwrap_or(0);
            }
            s[27] = m.happiness;
            s[31] = m.level;
            s[32] = m.status;
            s[34..36].copy_from_slice(&m.hp.unwrap_or(max_hp).min(max_hp).to_be_bytes());
            s[36..38].copy_from_slice(&max_hp.to_be_bytes());
            for k in 0..5 {
                s[38 + k * 2..40 + k * 2].copy_from_slice(&stats[k].to_be_bytes());
            }
            let at = a.wPartyMon1.offset(i as u16 * PARTYMON_STRUCT_LENGTH);
            self.emu.write(at.bank, at.addr, &s);
            let ot = a.wPartyMonOTs.offset(i as u16 * 11);
            self.emu.write(ot.bank, ot.addr, &player_name);
            let mut nick = encode(&base.name);
            nick.resize(11, 0x50);
            let nk = a.wPartyMonNicknames.offset(i as u16 * 11);
            self.emu.write(nk.bank, nk.addr, &nick);
        }
        Ok(())
    }

    pub fn set_badges(&mut self, johto: u8, kanto: u8) {
        let a = self.addrs;
        self.emu.write(a.wJohtoBadges.bank, a.wJohtoBadges.addr, &[johto]);
        self.emu.write(a.wKantoBadges.bank, a.wKantoBadges.addr, &[kanto]);
    }

    /// Queue `loadtrainer class, id / startbattle / reloadmapafterbattle / end` as a map
    /// re-entry script; the overworld loop runs it on its next pass.
    pub fn queue_trainer_battle(&mut self, class: u8, id: u8) {
        let a = self.addrs;
        let script = [0x5e, class, id, 0x5f, 0x60, 0x91];
        let at = a.wLinkBattleRNs;
        self.emu.write(at.bank, at.addr, &script);
        let bank = self.emu.read(a.hROMBank.bank, a.hROMBank.addr);
        self.emu.write(a.wMapReentryScriptQueueFlag.bank, a.wMapReentryScriptQueueFlag.addr, &[1]);
        self.emu.write(a.wMapReentryScriptBank.bank, a.wMapReentryScriptBank.addr, &[bank.max(1)]);
        self.emu.write(a.wMapReentryScriptAddress.bank, a.wMapReentryScriptAddress.addr, &at.addr.to_le_bytes());
    }
}
