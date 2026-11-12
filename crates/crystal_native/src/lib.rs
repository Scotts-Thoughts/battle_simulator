//! Pokémon Crystal's battle engine in Rust, ported routine by routine from the pokecrystal
//! assembly the stp builds are made from (PLAN-native-gen2.md).
//!
//! The battle lives in a byte image of the game's own memory: work RAM banks 0 and 1 at
//! `C000-DFFF` and high RAM at `FF80-FFFE`, at the addresses the build's `.sym` file gives. A
//! battle starts from the RAM of the emulator's snapshot (the top of turn 1), so everything the
//! game set up (parties, badge boosts, the trainer's AI) comes with it, and two battles can be
//! compared with the emulator's byte for byte. Data (moves, types, move scripts, the AI's tables)
//! is read from the ROM.
//!
//! Randomness: every call of the game's `Random` takes the next value of the "parity" stream
//! ([`emu::parity_draw`]), as the emulator's parity mode makes the real game do. A battle that
//! calls `Random` in the same places, in the same order, as the game is the same battle roll for
//! roll; `native-check` in the simulator checks exactly that.
//!
//! What the engine does not do: draw anything, play sound, wait for frames, or run the menus. The
//! player's choices come from a [`Controller`]; anything the port does not cover yet stops the
//! battle with [`Stop::Unsupported`], and the simulator plays that battle on the emulator instead.

// Routines are ported a file at a time; helpers wait for their callers.
#![allow(dead_code)]

pub mod consts;
#[macro_use]
mod syms;
mod ai;
mod core;
mod effects;
mod home;
mod items;

use anyhow::{Context, Result};
use crystal::Symbols;
pub use syms::{Ram, RomSyms};

/// The engine for one ROM build: its ROM, its symbols resolved, and the battle command table.
pub struct Engine {
    pub rom: Vec<u8>,
    pub syms: Symbols,
    pub(crate) ram: Ram,
    pub(crate) romsym: RomSyms,
    // Each porting module's own symbols.
    pub(crate) ai: ai::AiSyms,
    pub(crate) ai_items: ai::AiItemSyms,
    pub(crate) residual: core::ResidualSyms,
    pub(crate) faint: core::FaintSyms,
    pub(crate) commands2: effects::Commands2Syms,
    pub(crate) move_effects: effects::MoveEffectSyms,
    /// Battle command id (1-based, as in the scripts) -> handler, built from the ROM's own
    /// `BattleCommandPointers` by the routines' names.
    pub(crate) commands: Vec<Option<effects::Command>>,
    /// The names of commands with no handler yet, by id (for the `Unsupported` reason).
    pub(crate) command_names: Vec<String>,
    /// Where the builds differ in battle code, read from the ROM and its symbols.
    pub(crate) variant: Variant,
}

/// The battle code the stp builds change from the cartridge's (pret pokecrystal), detected from
/// the build itself rather than from its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    /// `wBattleTurnCounter`: the stp builds' turn counter, which `BattleTurn` increments
    /// (`__IncrementTurnCounter`). The cartridge's `BattleTurn` calls an empty stub instead.
    pub turn_counter: Option<u16>,
    /// How many party slots `AICheckLastPlayerMon` looks at: the stp builds' `ld a, 1` (the AI
    /// sees one Pokémon in the player's party), the cartridge's `ld a, [wPartyCount]`.
    pub last_mon_count: PartyCountSource,
    /// `ErraticExperience` and `FluctuatingExperience`: the stp builds' extra growth rates. The
    /// cartridge's `CalcExpAtLevel` has only the `GrowthRates` formulas.
    pub exp_tables: Option<(crystal::Sym, crystal::Sym)>,
}

/// The first instruction of `AICheckLastPlayerMon`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PartyCountSource {
    /// `ld a, n`
    Fixed(u8),
    /// `ld a, [addr]`
    Ram(u16),
}

impl Variant {
    pub fn detect(rom: &[u8], syms: &Symbols) -> Result<Variant> {
        let at = syms.require("AICheckLastPlayerMon")?;
        let b = |i: u16| rom.get(at.offset(i).rom_offset()).copied().unwrap_or(0xff);
        let last_mon_count = match b(0) {
            0x3e => PartyCountSource::Fixed(b(1)),
            0xfa => PartyCountSource::Ram(u16::from_le_bytes([b(1), b(2)])),
            op => anyhow::bail!("AICheckLastPlayerMon starts with opcode {op:02X}, which the native engine does not know"),
        };
        let exp_tables = match (syms.get("ErraticExperience"), syms.get("FluctuatingExperience")) {
            (Some(e), Some(f)) => Some((e, f)),
            _ => None,
        };
        Ok(Variant { turn_counter: syms.get("wBattleTurnCounter").map(|s| s.addr), last_mon_count, exp_tables })
    }
}

impl Engine {
    pub fn new(rom: &[u8], syms: &Symbols) -> Result<Engine> {
        let ram = Ram::resolve(syms).context("the native engine needs a RAM symbol this build does not have")?;
        let romsym = RomSyms::resolve(syms).context("the native engine needs a ROM symbol this build does not have")?;
        let need = "the native engine needs a symbol this build does not have";
        let mut e = Engine {
            rom: rom.to_vec(),
            syms: syms.clone(),
            ram,
            romsym,
            ai: ai::AiSyms::resolve(syms).context(need)?,
            ai_items: ai::AiItemSyms::resolve(syms).context(need)?,
            residual: core::ResidualSyms::resolve(syms).context(need)?,
            faint: core::FaintSyms::resolve(syms).context(need)?,
            commands2: effects::Commands2Syms::resolve(syms).context(need)?,
            move_effects: effects::MoveEffectSyms::resolve(syms).context(need)?,
            commands: Vec::new(),
            command_names: Vec::new(),
            variant: Variant::detect(rom, syms)?,
        };
        e.build_command_table()?;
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
}

pub use native_core::{Choice, Controller, Event, Stop};

/// Registers some routines leave for the next (`DoMove` keeps BC across battle commands, and
/// `BattleCommand_DamageStats` hands power, level, attack and defense to
/// `BattleCommand_DamageCalc` in D, E, B and C).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Regs {
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
}

/// One battle in progress.
pub struct Battle<'e> {
    pub(crate) e: &'e Engine,
    /// `0000-FFFF`; only `C000-DFFF` (WRAM bank 0, then bank 1) and `FF80-FFFE` are used.
    pub(crate) m: Box<[u8; 0x10000]>,
    pub(crate) regs: Regs,
    /// The parity stream's state.
    rng: u64,
    /// `Random` calls so far.
    pub random_calls: u64,
    /// Where each `Random` call came from (with [`Battle::log_random`]).
    pub random_log: Option<Vec<&'static str>>,
    pub(crate) stop: Option<Stop>,
    pub(crate) events: Vec<Event>,
    ctl: Option<Box<dyn Controller<Battle<'e>> + 'e>>,
    /// Turns begun (the top of `BattleTurn` reached).
    pub turns: u32,
    pub max_turns: u32,
    /// Pass each value `Random` returns through this, with the stream's second byte (test
    /// streams that favour boundary values; the emulator's `RandomOptions::roll_map` the same).
    pub roll_map: Option<fn(u8, u8) -> u8>,
    /// Called at the top of every turn with the battle's memory (for `native-check`).
    pub on_turn: Option<Box<dyn FnMut(&Battle) + 'e>>,
}

impl<'e> Battle<'e> {
    /// A battle from the emulator's RAM at the top of turn 1 (`BattleTurn`): all of work RAM
    /// (32 KiB, bank 0 first) and high RAM, and the parity stream's seed (what the emulator's
    /// parity mode was seeded with).
    pub fn new(e: &'e Engine, wram: &[u8], hram: &[u8], seed: u64) -> Battle<'e> {
        let mut m = Box::new([0u8; 0x10000]);
        let n = wram.len().min(0x2000);
        m[0xC000..0xC000 + n].copy_from_slice(&wram[..n]);
        let h = hram.len().min(0x7f);
        m[0xFF80..0xFF80 + h].copy_from_slice(&hram[..h]);
        Battle {
            e,
            m,
            regs: Regs::default(),
            rng: seed,
            random_calls: 0,
            random_log: None,
            stop: None,
            events: Vec::new(),
            ctl: None,
            turns: 0,
            max_turns: 300,
            roll_map: None,
            on_turn: None,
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
        self.battle_turn();
        self.flush();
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

    pub(crate) fn emit(&mut self, ev: Event) {
        self.events.push(ev);
    }

    /// Hand the events so far to the controller; it may stop the battle.
    pub(crate) fn flush(&mut self) {
        if self.events.is_empty() {
            return;
        }
        let Some(mut ctl) = self.ctl.take() else { return };
        let events = std::mem::take(&mut self.events);
        for ev in &events {
            if !ctl.event(self, ev) && self.stop.is_none() {
                self.stop = Some(Stop::Controller);
            }
        }
        self.ctl = Some(ctl);
    }

    /// Ask the controller for the move to use (the battle menu).
    pub(crate) fn ask_move(&mut self) -> Option<Choice> {
        self.flush();
        let mut ctl = self.ctl.take()?;
        let c = ctl.choose_move(self);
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

    /// The game's `Random` (parity mode): the next value of the stream in `hRandomSub` (returned)
    /// and `hRandomAdd`. `from` names the routine that called it, for `native-check`.
    pub(crate) fn random(&mut self, from: &'static str) -> u8 {
        let (mut sub, add) = emu::parity_draw(&mut self.rng);
        if let Some(f) = self.roll_map {
            sub = f(sub, add);
        }
        let r = &self.e.ram;
        self.m[r.hRandomAdd as usize] = add;
        self.m[r.hRandomSub as usize] = sub;
        self.random_calls += 1;
        if let Some(log) = self.random_log.as_mut() {
            log.push(from);
        }
        sub
    }

    /// `BattleRandom`: `Random` outside link battles, with the value also left in
    /// `wPredefHL + 1`.
    pub(crate) fn battle_random(&mut self, from: &'static str) -> u8 {
        let a = self.random(from);
        let p = self.e.ram.wPredefHL + 1;
        self.w(p, a);
        a
    }

    /// `RandomRange`: a random number in `0..c`, from `hRandomAdd` with the values that would
    /// bias it rejected.
    pub(crate) fn random_range(&mut self, c: u8, from: &'static str) -> u8 {
        let b = (256u16 % c as u16) as u8;
        loop {
            self.random(from);
            let v = self.r(self.e.ram.hRandomAdd);
            if v.checked_add(b).is_some() {
                return v % c;
            }
        }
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
