//! Test fixtures without playing the game: start a new game (or continue a battery save), give the
//! player a party built to order, and start a trainer battle the way the overworld does once its
//! transition is over (`gTrainerBattleOpponent_A`, `gBattleTypeFlags`, then `CB2_InitBattle` as
//! the main callback). The result is a save state from which the battle starts by itself.

use crate::addrs::*;
use crate::charmap::{EOS, encode};
use crate::mon::{MON_SIZE, NewMon, build};
use crate::rom::RomData;
use crate::state::status1;
use crate::syms::Syms;
use anyhow::{Result, bail};
use emu::Buttons;
use emu::gba::{Gba, GbaMem};

/// `CONTEXT_SHUTDOWN`: no field script running.
const SCRIPT_CONTEXT_SHUTDOWN: u8 = 2;
/// `LANGUAGE_ENGLISH`.
const LANGUAGE_ENGLISH: u8 = 2;

/// One party member to build.
#[derive(Clone, Debug)]
pub struct MonSpec {
    pub species: u16,
    pub level: u8,
    pub moves: [u16; 4],
    pub item: u16,
    /// Current HP (default: full).
    pub hp: Option<u16>,
    /// `STATUS1_*` bits (default 0).
    pub status: u32,
}

impl MonSpec {
    /// Parse `SPECIES:LEVEL:Move1,Move2,...[:ITEM[:HP[:STATUS]]]`, e.g.
    /// `Swampert:40:Surf,Earthquake:Leftovers`. STATUS is psn, tox, brn, par, frz or slp.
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
        let mut moves = [0u16; 4];
        for (i, m) in parts[2].split(',').filter(|s| !s.trim().is_empty()).enumerate() {
            if i >= 4 {
                bail!("at most four moves");
            }
            let Some(mv) = rom.find_move(m.trim()) else { bail!("unknown move `{}`", m.trim()) };
            moves[i] = mv.id;
        }
        let item = match parts.get(3).map(|s| s.trim()) {
            Some(s) if !s.is_empty() => match rom.find_item(s) {
                Some(i) => i.id,
                None => bail!("unknown item `{s}`"),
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
                "psn" => status1::POISON,
                "tox" => status1::TOXIC_POISON,
                "brn" => status1::BURN,
                "frz" => status1::FREEZE,
                "par" => status1::PARALYSIS,
                "slp" => 3,
                other => bail!("unknown status `{other}` (psn, tox, brn, par, frz, slp)"),
            },
        };
        Ok(MonSpec { species, level, moves, item, hp, status })
    }
}

/// Frames in a row the player must be free to act before [`FixtureBuilder::continue_game`] stops.
pub const CONTINUE_STEADY_FRAMES: u64 = 120;

pub struct FixtureBuilder<'a> {
    pub gba: &'a mut Gba,
    pub addrs: &'a Addrs,
    pub rom: &'a RomData,
    pub syms: &'a Syms,
    pub verbose: bool,
}

impl FixtureBuilder<'_> {
    fn callback2(&self) -> u32 {
        self.gba.read_u32(self.addrs.gMain + MAIN_CALLBACK2)
    }

    /// The player stands in the overworld and can move: the overworld's main callback, no field
    /// script running, field controls unlocked, not in battle.
    pub fn controllable(&self) -> bool {
        let a = self.addrs;
        let g = &*self.gba;
        let script = self.syms.get_in("sGlobalScriptContextStatus", "script.o").map(|s| g.read_u8(s.addr));
        let locked = self.syms.get_in("sLockFieldControls", "script.o").map(|s| g.read_u8(s.addr));
        self.callback2() == a.CB2_Overworld
            && g.read_u8(a.gMain + MAIN_FLAGS) & MAIN_IN_BATTLE == 0
            && script.is_none_or(|s| s == SCRIPT_CONTEXT_SHUTDOWN)
            && locked.is_none_or(|l| l == 0)
    }

    fn log_callback(&self, f: u64, last: &mut u32) {
        let cb = self.callback2();
        if self.verbose && cb != *last {
            eprintln!("frame {f}: main callback {}", self.syms.name_at(cb).unwrap_or("?"));
        }
        *last = cb;
    }

    /// Press A (and nothing else) through the title screen, the menus, the professor's speech and
    /// the naming screens (A types letters until the name is full, then the cursor jumps to OK),
    /// then B once the overworld is up, until the player can move. Unless `new_game` is set, the
    /// game must not start a new game (a battery save with nothing saved in it).
    fn play_until_controllable(&mut self, max_frames: u64, new_game: bool) -> Result<()> {
        let new_game_cb = self.syms.get("CB2_NewGame").map(|s| s.addr);
        let mut last = 0u32;
        let mut steady = 0u32;
        let mut reached = false;
        for f in 0..max_frames {
            self.log_callback(f, &mut last);
            if !new_game && Some(self.callback2()) == new_game_cb {
                bail!("the battery save holds no saved game (the game offered only NEW GAME)");
            }
            if self.callback2() == self.addrs.CB2_Overworld {
                reached = true;
            }
            if self.controllable() {
                steady += 1;
                if steady >= CONTINUE_STEADY_FRAMES as u32 {
                    if self.verbose {
                        eprintln!("frame {f}: the player can move");
                    }
                    return Ok(());
                }
            } else {
                steady = 0;
            }
            // Once in the overworld, only B: A could talk to someone.
            let press = if reached { Buttons::B } else { Buttons::A };
            self.gba.run_frame(if f % 4 < 2 { press } else { Buttons::NONE });
        }
        bail!("the game did not reach the overworld in {max_frames} frames")
    }

    /// From power-on, play a new game's intro until the player stands in the overworld (Emerald:
    /// the moving truck; FireRed: the player's room).
    pub fn new_game(&mut self, max_frames: u64) -> Result<()> {
        self.play_until_controllable(max_frames, true)
    }

    /// From power-on with battery save data: CONTINUE until the player stands in the overworld.
    pub fn continue_game(&mut self, max_frames: u64) -> Result<()> {
        self.play_until_controllable(max_frames, false)
    }

    /// Save the game the way a player does (START, SAVE, yes), from the overworld; the battery save
    /// data then holds it (`Gba::savedata`). For tests of continuing a save.
    pub fn save_game(&mut self, max_frames: u64) -> Result<()> {
        if !self.controllable() {
            bail!("save from the overworld, with the player free to move");
        }
        // The start menu's actions and cursor, and SAVE's action number.
        let (actions, cursor, save) = match (self.syms.get_in("sCurrentStartMenuActions", "start_menu.o"), self.syms.get_in("sStartMenuOrder", "start_menu.o")) {
            (Some(a), _) => (a.addr, self.syms.require_in("sStartMenuCursorPos", "start_menu.o")?.addr, 5u8),
            (None, Some(o)) => (o.addr, self.syms.require_in("sStartMenuCursorPos", "start_menu.o")?.addr, 4u8),
            _ => bail!("the start menu's symbols are missing"),
        };
        let press = |g: &mut Gba, b: Buttons| {
            for k in 0..10 {
                g.run_frame(if k < 3 { b } else { Buttons::NONE });
            }
        };
        press(self.gba, Buttons::START);
        for _ in 0..30 {
            self.gba.run_frame(Buttons::NONE);
        }
        let mut f = 0u64;
        while self.gba.read_u8(actions + self.gba.read_u8(cursor) as u32) != save {
            press(self.gba, Buttons::DOWN);
            f += 10;
            if f > 400 {
                bail!("SAVE is not on the start menu");
            }
        }
        // SAVE, then yes to every question (save? overwrite?) and through the messages.
        let mut steady = 0u32;
        while f < max_frames {
            if self.controllable() {
                steady += 1;
                if steady >= 60 {
                    return Ok(());
                }
                self.gba.run_frame(Buttons::NONE);
                f += 1;
            } else {
                steady = 0;
                press(self.gba, Buttons::A);
                f += 10;
            }
        }
        bail!("saving did not finish in {max_frames} frames")
    }

    /// Have the next continue from this game's save start on map (`group`, `num`) at (`x`, `y`):
    /// the warp the game itself uses after the Hall of Fame (`continueGameWarp` and the
    /// `CONTINUE_GAME_WARP` flag), which loads the map with its people. Save afterwards.
    pub fn set_continue_warp(&mut self, group: u8, num: u8, x: i16, y: i16) -> Result<()> {
        let a = self.addrs;
        let sb1 = self.save_block(a.gSaveBlock1Ptr)?;
        let sb2 = self.save_block(a.gSaveBlock2Ptr)?;
        // struct WarpData: mapGroup, mapNum, warpId (-1: no warp tile), padding, x, y.
        let mut warp = vec![group, num, 0xff, 0];
        warp.extend_from_slice(&x.to_le_bytes());
        warp.extend_from_slice(&y.to_le_bytes());
        self.gba.write(sb1 + SB1_CONTINUE_GAME_WARP, &warp);
        let flags = self.gba.read_u8(sb2 + SB2_SPECIAL_SAVE_WARP_FLAGS);
        self.gba.write(sb2 + SB2_SPECIAL_SAVE_WARP_FLAGS, &[flags | CONTINUE_GAME_WARP]);
        Ok(())
    }

    fn save_block(&self, ptr: u32) -> Result<u32> {
        let p = self.gba.read_u32(ptr);
        if !(0x0200_0000..0x0204_0000).contains(&p) {
            bail!("the save blocks are not set up (not in the overworld?)");
        }
        Ok(p)
    }

    /// Replace the party.
    pub fn set_party(&mut self, mons: &[MonSpec]) -> Result<()> {
        if mons.is_empty() || mons.len() > 6 {
            bail!("a party has one to six Pokémon");
        }
        let a = self.addrs;
        let sb2 = self.save_block(a.gSaveBlock2Ptr)?;
        let mut ot_name = [EOS; 7];
        ot_name.copy_from_slice(&self.gba.read_bytes(sb2 + SB2_PLAYER_NAME, 7));
        let ot_id = self.gba.read_u32(sb2 + SB2_TRAINER_ID);
        for (i, m) in mons.iter().enumerate() {
            let info = &self.rom.species[m.species as usize];
            let mut nickname = [EOS; 10];
            for (d, s) in nickname.iter_mut().zip(encode(self.rom.species_name(m.species))) {
                *d = s;
            }
            let spec = NewMon {
                species: m.species,
                level: m.level,
                moves: m.moves,
                item: m.item,
                ivs: [31; 6],
                evs: [0; 6],
                friendship: info.friendship,
                ability_num: 0,
                hp: m.hp,
                status: m.status,
                ot_id,
                ot_name,
                nickname,
                language: LANGUAGE_ENGLISH,
                fateful_encounter: matches!(self.rom.species_name(m.species), "MEW" | "DEOXYS"),
            };
            // Neutral nature (personality divisible by 25), and not shiny.
            let personality = (0u32..)
                .map(|k| k * 25)
                .find(|&p| ((ot_id >> 16) ^ (ot_id & 0xffff) ^ (p >> 16) ^ (p & 0xffff)) >= 8)
                .unwrap();
            let bytes = build(self.rom, &spec, personality, a.mon_codec);
            self.gba.write(a.gPlayerParty + (i * MON_SIZE) as u32, &bytes);
        }
        for i in mons.len()..6 {
            self.gba.write(a.gPlayerParty + (i * MON_SIZE) as u32, &[0u8; MON_SIZE]);
        }
        self.gba.write(a.gPlayerPartyCount, &[mons.len() as u8]);
        Ok(())
    }

    /// Set the eight badge flags (bit 0 = the first badge).
    pub fn set_badges(&mut self, badges: u8) -> Result<()> {
        let a = self.addrs;
        let sb1 = self.save_block(a.gSaveBlock1Ptr)?;
        for k in 0..8u16 {
            let flag = a.flag_badge01 + k;
            let at = sb1 + a.sb1_flags + (flag / 8) as u32;
            let mut byte = self.gba.read_u8(at);
            if badges & (1 << k) != 0 {
                byte |= 1 << (flag % 8);
            } else {
                byte &= !(1 << (flag % 8));
            }
            self.gba.write(at, &[byte]);
        }
        Ok(())
    }

    /// Start a single battle against trainer `id`: what the overworld does once its battle
    /// transition is over. The battle begins on the next frame.
    pub fn start_trainer_battle(&mut self, id: u16) -> Result<()> {
        let a = self.addrs;
        if !self.controllable() {
            bail!("start the battle from the overworld, with the player free to move");
        }
        self.gba.write_u16(a.gTrainerBattleOpponent_A, id);
        if let Some(b) = a.gTrainerBattleOpponent_B {
            self.gba.write_u16(b, 0);
        }
        self.gba.write_u32(a.gBattleTypeFlags, BATTLE_TYPE_TRAINER);
        self.gba.write_u32(a.gMain + MAIN_SAVED_CALLBACK, a.CB2_ReturnToFieldContinueScriptPlayMapMusic);
        self.gba.write_u32(a.gMain + MAIN_CALLBACK2, a.CB2_InitBattle);
        self.gba.write(a.gMain + MAIN_STATE, &[0]);
        Ok(())
    }
}
