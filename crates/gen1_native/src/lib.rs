//! Pokémon Red, Blue and Yellow's battle engine in Rust, ported routine by routine from the pret
//! pokered/pokeyellow assembly the cartridges and the stp builds are made from
//! (PLAN-native-gen1-4.md, after PLAN-native-gen2.md).
//!
//! The battle lives in a byte image of the game's own memory: work RAM at `C000-DFFF` and high RAM
//! at `FF80-FFFE`, at the addresses the build's `.sym` file gives. A battle starts from the RAM of
//! the emulator's snapshot (the top of turn 1, `MainInBattleLoop`), so everything the game set up
//! comes with it, and two battles can be compared with the emulator byte for byte. Data (moves,
//! types, base stats, the effect lists, the AI's tables) is read from the ROM.
//!
//! Randomness: every battle call of the game's `Random` takes the next value of the "parity"
//! stream ([`emu::parity_draw`]), as the emulator's parity mode makes the real game do.
//!
//! What the engine does not do: draw anything, play sound, wait for frames, or run the menus. The
//! player's choices come from a [`Controller`]; anything the port does not cover stops the battle
//! with [`Stop::Unsupported`], and the simulator plays that battle on the emulator instead.
//!
//! One engine serves every build: the differences (Red/Blue against Yellow, cartridge against
//! stp) are switches found from the ROM and its symbols ([`Variant`]).

#![allow(dead_code)]

pub mod consts;
#[macro_use]
mod syms;
mod ai;
mod core;
mod effects;
mod faint;
mod home;

use anyhow::{Context, Result, bail};
use crystal::{Sym, Symbols};
pub use native_core::{Choice, Controller, Event, Stop};
pub use syms::{Ram, RomSyms};

/// What differs between the builds, each found from the ROM or its symbols.
#[derive(Clone, Debug, Default)]
pub struct Variant {
    /// The Yellow engine (`IsThisPartyMonStarterPikachu` exists): the PP mask in the no-PP check,
    /// no move reordering while transformed, an `xor a` in the faint code, the AI differences.
    pub yellow: bool,
    /// Lorelei's Dewgong ignores type matchups 40% of the time: `AIGetTypeEffectiveness` calls
    /// `BattleRandom` (Yellow).
    pub dewgong_roll: bool,
    /// Vanilla Red/Blue keep Mew's base stats apart (`MewBaseStats`).
    pub mew_base_stats: Option<Sym>,
    /// The stp builds' game statistics (`wStatsData`..): memory the battle writes that the
    /// cartridges do not have.
    pub game_stats: bool,
    /// Yellow's `wUnknownSerialFlag_d499` (Stadium/link paths in `SleepEffect` and
    /// `FreezeBurnParalyzeEffect` read it); only Yellow's symbols have it.
    pub stadium_flag: Option<u16>,
}

/// Move and species ids the engine needs, by name from the ROM (ids before Struggle are the same
/// in every build; Struggle moves in Yellow v2).
#[derive(Clone, Debug)]
#[allow(non_snake_case)]
pub struct Ids {
    pub STRUGGLE: u8,
    pub QUICK_ATTACK: u8,
    pub COUNTER: u8,
    pub BIDE: u8,
    pub THRASH: u8,
    pub RAGE: u8,
    pub METRONOME: u8,
    pub MIRROR_MOVE: u8,
    pub SEISMIC_TOSS: u8,
    pub NIGHT_SHADE: u8,
    pub SONICBOOM: u8,
    pub DRAGON_RAGE: u8,
    pub POUND: u8,
    pub TOXIC: u8,
    pub MINIMIZE: u8,
    pub DIG: u8,
    pub REST: u8,
    pub MEW: u8,
    pub DEWGONG: u8,
    /// Trainer class LORELEI.
    pub LORELEI: u8,
}

/// The engine for one ROM build: its ROM, its symbols resolved, its tables.
pub struct Engine {
    pub rom: Vec<u8>,
    pub syms: Symbols,
    pub data: gen1::RomData,
    pub(crate) ram: Ram,
    pub(crate) romsym: RomSyms,
    pub variant: Variant,
    pub ids: Ids,
    // Each porting module's own symbols.
    pub(crate) effects_syms: effects::EffectSyms,
    pub(crate) ai_syms: ai::AiSyms,
    pub(crate) faint_syms: faint::FaintSyms,
    /// The effect lists `ExecutePlayerMove` checks with `IsInArray` (each up to its `$ff`).
    pub(crate) residual1: Vec<u8>,
    pub(crate) set_damage: Vec<u8>,
    pub(crate) residual2: Vec<u8>,
    pub(crate) always_happen: Vec<u8>,
    pub(crate) special: Vec<u8>,
    pub(crate) special_cont: Vec<u8>,
    /// Move effect id -> handler, from the ROM's `MoveEffectPointerTable` by the routines' names.
    pub(crate) effect_handlers: Vec<Option<effects::Handler>>,
    /// The handler names, by effect id (for the `Unsupported` reason).
    pub effect_names: Vec<String>,
}

impl Engine {
    pub fn new(rom: &[u8], syms: &Symbols) -> Result<Engine> {
        let need = "the native engine needs a symbol this build does not have";
        let ram = Ram::resolve(syms).context(need)?;
        let romsym = RomSyms::resolve(syms).context(need)?;
        let data = gen1::RomData::load(rom, syms)?;
        let mv = |name: &str| -> Result<u8> { data.find_move(name).map(|m| m.id).with_context(|| format!("no move {name} in the ROM")) };
        let sp = |name: &str| -> Result<u8> { data.find_species(name).with_context(|| format!("no species {name} in the ROM")) };
        let lorelei = data.trainer_classes.iter().position(|c| c == "LORELEI").context("no trainer class LORELEI")? as u8;
        // DecrementPP starts `ld a, [de] / cp STRUGGLE`.
        let dp = romsym.DecrementPP.rom_offset();
        if rom.get(dp..dp + 2) != Some(&[0x1a, 0xfe][..]) {
            bail!("DecrementPP is not the expected code");
        }
        let ids = Ids {
            STRUGGLE: rom[dp + 2],
            QUICK_ATTACK: mv("QUICK ATTACK")?,
            COUNTER: mv("COUNTER")?,
            BIDE: mv("BIDE")?,
            THRASH: mv("THRASH")?,
            RAGE: mv("RAGE")?,
            METRONOME: mv("METRONOME")?,
            MIRROR_MOVE: mv("MIRROR MOVE")?,
            SEISMIC_TOSS: mv("SEISMIC TOSS")?,
            NIGHT_SHADE: mv("NIGHT SHADE")?,
            SONICBOOM: mv("SONICBOOM")?,
            DRAGON_RAGE: mv("DRAGON RAGE")?,
            POUND: mv("POUND")?,
            TOXIC: mv("TOXIC")?,
            MINIMIZE: mv("MINIMIZE")?,
            DIG: mv("DIG")?,
            REST: mv("REST")?,
            MEW: sp("MEW")?,
            DEWGONG: sp("DEWGONG")?,
            LORELEI: lorelei,
        };
        if data.find_move("STRUGGLE").map(|m| m.id) != Some(ids.STRUGGLE) {
            bail!("Struggle's id in DecrementPP is not the move named STRUGGLE");
        }
        // AIGetTypeEffectiveness: Yellow's version calls BattleRandom for Lorelei's Dewgong.
        let br = romsym.BattleRandom.addr.to_le_bytes();
        let at = romsym.AIGetTypeEffectiveness.rom_offset();
        // (The routine is under 0x50 bytes; the type chart follows it, whose bytes are all small.)
        let dewgong_roll = rom.get(at..at + 0x50).is_some_and(|c| c.windows(3).any(|w| w == [0xcd, br[0], br[1]]));
        let variant = Variant {
            yellow: syms.get("IsThisPartyMonStarterPikachu").is_some(),
            dewgong_roll,
            mew_base_stats: syms.get("MewBaseStats"),
            game_stats: syms.get("wStatsData").is_some(),
            stadium_flag: syms.get("wUnknownSerialFlag_d499").map(|s| s.addr),
        };
        let list = |s: Sym| -> Vec<u8> { rom[s.rom_offset()..].iter().take_while(|&&b| b != 0xff).copied().collect() };
        let mut e = Engine {
            rom: rom.to_vec(),
            syms: syms.clone(),
            effects_syms: effects::EffectSyms::resolve(syms).context(need)?,
            ai_syms: ai::AiSyms::resolve(syms).context(need)?,
            faint_syms: faint::FaintSyms::resolve(syms).context(need)?,
            residual1: list(romsym.ResidualEffects1),
            set_damage: list(romsym.SetDamageEffects),
            residual2: list(romsym.ResidualEffects2),
            always_happen: list(romsym.AlwaysHappenSideEffects),
            special: list(romsym.SpecialEffects),
            special_cont: list(romsym.SpecialEffectsCont),
            data,
            ram,
            romsym,
            variant,
            ids,
            effect_handlers: Vec::new(),
            effect_names: Vec::new(),
        };
        e.build_effect_table();
        Ok(e)
    }

    /// A byte of the ROM at a bank and address (`0000-3FFF` is bank 0 whatever `bank` says).
    #[inline]
    pub(crate) fn rom_byte(&self, bank: u8, addr: u16) -> u8 {
        let off = if addr < 0x4000 { addr as usize } else { bank as usize * 0x4000 + (addr as usize - 0x4000) };
        self.rom.get(off).copied().unwrap_or(0xff)
    }

    #[inline]
    pub(crate) fn rom_word(&self, bank: u8, addr: u16) -> u16 {
        u16::from_le_bytes([self.rom_byte(bank, addr), self.rom_byte(bank, addr.wrapping_add(1))])
    }

    /// A ROM symbol's byte at `offset`.
    #[inline]
    pub(crate) fn rom_at(&self, s: Sym, offset: u16) -> u8 {
        self.rom_byte(s.bank, s.addr.wrapping_add(offset))
    }
}

/// One battle in progress.
pub struct Battle<'e> {
    pub(crate) e: &'e Engine,
    /// `0000-FFFF`; only `C000-DFFF` and `FF80-FFFE` are used.
    pub(crate) m: Box<[u8; 0x10000]>,
    /// The parity stream's state.
    rng: u64,
    /// The values `Random` returns are passed through this (the boundary-roll test streams).
    pub roll_map: Option<fn(u8, u8) -> u8>,
    /// `Random` calls so far.
    pub random_calls: u64,
    /// Where each `Random` call came from (with [`Battle::log_random`]).
    pub random_log: Option<Vec<&'static str>>,
    pub(crate) stop: Option<Stop>,
    pub(crate) events: Vec<Event>,
    ctl: Option<Box<dyn Controller<Battle<'e>> + 'e>>,
    /// Turns begun (the top of `MainInBattleLoop` reached).
    pub turns: u32,
    pub max_turns: u32,
    /// Called at the top of every turn with the battle's memory (for `native-check`).
    pub on_turn: Option<Box<dyn FnMut(&Battle) + 'e>>,
    /// The memory when the controller stopped the battle.
    frozen: Option<Box<[u8; 0x10000]>>,
}

impl<'e> Battle<'e> {
    /// A battle from the emulator's RAM at the top of turn 1: work RAM (`C000-DFFF`) and high
    /// RAM, and the parity stream's seed.
    pub fn new(e: &'e Engine, wram: &[u8], hram: &[u8], seed: u64) -> Battle<'e> {
        let mut m = Box::new([0u8; 0x10000]);
        let n = wram.len().min(0x2000);
        m[0xC000..0xC000 + n].copy_from_slice(&wram[..n]);
        let h = hram.len().min(0x7f);
        m[0xFF80..0xFF80 + h].copy_from_slice(&hram[..h]);
        Battle {
            e,
            m,
            rng: seed,
            roll_map: None,
            random_calls: 0,
            random_log: None,
            stop: None,
            events: Vec::new(),
            ctl: None,
            turns: 0,
            max_turns: 300,
            on_turn: None,
            frozen: None,
        }
    }

    /// Keep the caller of every `Random` call in [`Battle::random_log`].
    pub fn log_random(&mut self) {
        self.random_log = Some(Vec::new());
    }

    pub fn engine(&self) -> &'e Engine {
        self.e
    }

    pub fn stopped(&self) -> Option<&Stop> {
        self.stop.as_ref()
    }

    /// The battle's memory: `C000-DFFF` and `FF80-FFFE` as the game has them.
    pub fn memory(&self) -> &[u8; 0x10000] {
        &self.m
    }

    /// Play until the battle ends or stops; the controller comes back with the reason.
    pub fn run(&mut self, ctl: Box<dyn Controller<Battle<'e>> + 'e>) -> (Stop, Box<dyn Controller<Battle<'e>> + 'e>) {
        self.ctl = Some(ctl);
        self.main_loop();
        self.flush();
        // The battle as it was when the controller stopped it (the routine it stopped in ran on).
        if let Some(m) = self.frozen.take() {
            self.m = m;
        }
        let ctl = self.ctl.take().expect("the controller");
        (self.stop.clone().unwrap_or(Stop::Ended), ctl)
    }

    /// Stop with "not supported yet" (the first reason is kept).
    pub(crate) fn unsupported(&mut self, what: impl Into<String>) {
        if self.stop.is_none() {
            self.stop = Some(Stop::Unsupported(what.into()));
        }
    }

    #[inline]
    pub(crate) fn halted(&self) -> bool {
        self.stop.is_some()
    }

    /// Hand an event to the controller at once: the simulator decides a battle the moment an HP
    /// reaches 0 (as the emulator's driver does, frame by frame), nothing after that moment may
    /// draw from the stream, and the record reads the battle as it is when the event happens.
    pub(crate) fn emit(&mut self, ev: Event) {
        self.events.push(ev);
        self.flush();
    }

    /// Hand the events so far to the controller; it may stop the battle.
    pub(crate) fn flush(&mut self) {
        if self.events.is_empty() {
            return;
        }
        let Some(mut ctl) = self.ctl.take() else { return };
        let events = std::mem::take(&mut self.events);
        for ev in &events {
            // Once the battle is decided (or handed over), what the routine still does is not
            // part of it.
            if self.stop.is_some() {
                break;
            }
            if !ctl.event(self, ev) {
                self.stop = Some(Stop::Controller);
                self.frozen = Some(self.m.clone());
            }
        }
        self.ctl = Some(ctl);
    }

    /// Ask the controller for the move to use (the battle menu).
    pub(crate) fn ask_move(&mut self) -> Option<Choice> {
        self.flush();
        if self.halted() {
            return None;
        }
        let mut ctl = self.ctl.take()?;
        let c = ctl.choose_move(self);
        self.ctl = Some(ctl);
        c
    }

    /// Ask the controller which of the enemy's moves the player's Mimic copies (`None`: the
    /// menu's first).
    pub(crate) fn ask_mimic(&mut self) -> Option<u8> {
        self.flush();
        if self.halted() {
            return None;
        }
        let mut ctl = self.ctl.take()?;
        let c = ctl.mimic_pick(self);
        self.ctl = Some(ctl);
        c
    }

    /// Ask the controller which move to forget for `new_move` (`None`: do not learn it).
    pub(crate) fn ask_learn(&mut self, new_move: u8) -> Option<u8> {
        self.flush();
        let mut ctl = self.ctl.take()?;
        let c = ctl.learn_move(self, new_move as u16);
        self.ctl = Some(ctl);
        c
    }

    /// The game's `Random` (parity mode): the next value of the stream, returned (as `Random`
    /// returns `hRandomAdd`) and left in `hRandomAdd`; the second byte goes in `hRandomSub`.
    /// `from` names the routine that called it, for `native-check`.
    pub(crate) fn random(&mut self, from: &'static str) -> u8 {
        let (mut first, second) = emu::parity_draw(&mut self.rng);
        if let Some(f) = self.roll_map {
            first = f(first, second);
        }
        let r = &self.e.ram;
        self.m[r.hRandomAdd as usize] = first;
        self.m[r.hRandomSub as usize] = second;
        if self.stop.is_some() {
            // The battle is decided or handed over: what the routine still draws is not part of
            // it (the stream goes on, so reroll loops end).
            return first;
        }
        self.random_calls += 1;
        if let Some(log) = self.random_log.as_mut() {
            log.push(from);
        }
        first
    }

    /// `BattleRandom`: `Random` outside link battles.
    pub(crate) fn battle_random(&mut self, from: &'static str) -> u8 {
        if self.r(self.e.ram.wLinkState) == consts::LINK_STATE_BATTLING {
            self.unsupported("a link battle");
        }
        self.random(from)
    }
}

impl emu::Mem for Battle<'_> {
    fn read(&self, bank: u8, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.e.rom_byte(bank, addr),
            _ => self.m[addr as usize],
        }
    }
}
