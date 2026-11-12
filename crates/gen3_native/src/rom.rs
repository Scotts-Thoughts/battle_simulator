//! The engine for one ROM: the ROM bytes, the build's symbols, the game's layout and globals, and
//! the dispatch tables for calls through function pointers (battle script commands, AI commands,
//! `gBattleMainFunc` and the other callbacks), built by C name from the symbols.

use crate::battle::Battle;
use crate::layout::{EMERALD, FIRERED, Globals, Layout};
use crate::mem::NONE;
use std::collections::HashMap;

/// Which game the ROM is.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    Emerald,
    FireRed,
}

/// A function the engine calls through a pointer.
pub type Func = fn(&mut Battle);

/// One symbol of the build's list.
#[derive(Clone, Debug)]
pub struct Sym {
    pub name: String,
    /// The object file of a `static` symbol.
    pub file: Option<String>,
    pub addr: u32,
    pub size: u32,
    pub function: bool,
}

impl Sym {
    /// The address without a function's Thumb bit.
    pub fn start(&self) -> u32 {
        if self.function { self.addr & !1 } else { self.addr }
    }
}

pub struct Engine {
    pub game: Game,
    pub rom: Vec<u8>,
    pub l: &'static Layout,
    pub g: Globals,
    /// Every symbol, by name (several for statics of the same name).
    pub syms: HashMap<String, Vec<Sym>>,
    /// Functions by address (Thumb bit cleared): their C name.
    pub fn_names: HashMap<u32, String>,
    /// The ported `void f(void)` functions by address (Thumb bit cleared).
    pub funcs: HashMap<u32, Func>,
    /// `gBattleScriptingCommandsTable`, by command byte.
    pub cmds: Vec<(Option<Func>, String)>,
    /// `sBattleAICmdTable`, by AI command byte.
    pub ai_cmds: Vec<(Option<Func>, String)>,
    /// The party storage: encrypted and checksummed (the cartridges) or plain in fixed order
    /// (the stp builds).
    pub encrypted: bool,
    /// `SPECIES_EGG` in this build (413 in stp Emerald, 412 otherwise).
    pub species_egg: u16,
    /// The build has the stp blackout counter (`Cmd_stpvarinc`).
    pub stp: bool,
}

/// Names the port uses (the stp builds') and pret's newer names for the same symbols.
pub const RENAMES: &[(&str, &str)] = &[
    ("gTakenDmg", "gBideDmg"),
    ("gTakenDmgByBattler", "gBideTarget"),
    ("gBattleTerrain", "gBattleEnvironment"),
    ("sTerrainToType", "sEnvironmentToType"),
    ("Cmd_callterrainattack", "Cmd_callenvironmentattack"),
    ("Cmd_settypetoterrain", "Cmd_settypetoenvironment"),
    ("Cmd_cureifburnedparalysedorpoisoned", "Cmd_cureifburnedparalyzedorpoisoned"),
    ("AtkCanceller_UnableToUseMove", "AtkCanceler_UnableToUseMove"),
];

/// Parse a `.syms` list (`ADDRESS SIZE KIND NAME [FILE]`).
pub fn parse_syms(text: &str) -> Vec<Sym> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() < 4 {
            continue;
        }
        let (Ok(addr), Ok(size)) = (u32::from_str_radix(p[0], 16), u32::from_str_radix(p[1], 16)) else { continue };
        out.push(Sym { name: p[3].to_string(), file: p.get(4).map(|s| s.to_string()), addr, size, function: p[2] == "F" });
    }
    out
}

impl Engine {
    /// The engine for `rom` with its symbol list. `encrypted`: the build encrypts party data (the
    /// cartridges; the stp builds store it plain).
    pub fn new(game: Game, rom: &[u8], syms_text: &str, encrypted: bool) -> Result<Engine, String> {
        let list = parse_syms(syms_text);
        let mut syms: HashMap<String, Vec<Sym>> = HashMap::new();
        let mut fn_names = HashMap::new();
        for s in list {
            if s.function {
                fn_names.entry(s.start()).or_insert_with(|| s.name.clone());
            }
            syms.entry(s.name.clone()).or_default().push(s);
        }
        // The port uses the stp builds' names; pret renamed some since (the cartridges' symbols).
        for (ours, theirs) in RENAMES {
            if !syms.contains_key(*ours)
                && let Some(v) = syms.get(*theirs).cloned()
            {
                syms.insert(ours.to_string(), v);
            }
        }
        let l: &'static Layout = match game {
            Game::Emerald => &EMERALD,
            Game::FireRed => &FIRERED,
        };
        let global_addr = |n: &str| syms.get(n).and_then(|v| v.iter().find(|s| s.file.is_none()).or_else(|| v.first())).map(|s| s.addr);
        let g = Globals::resolve(global_addr);
        let mut funcs = HashMap::new();
        let fr: &[&[(&str, Option<&str>, Func)]] = if game == Game::FireRed {
            &[crate::registry_fr_main::FUNCS, crate::registry_fr_cmds::FUNCS, crate::registry_fr_ai::FUNCS, crate::registry_fr_ctrl::FUNCS]
        } else {
            &[]
        };
        // FireRed's own entries first: they win for an address both name.
        for &(name, file, f) in fr.iter().flat_map(|t| t.iter()).chain(crate::registry::FUNCS.iter()) {
            if let Some(v) = syms.get(name) {
                let matching: Vec<&Sym> = v.iter().filter(|s| s.function && (file.is_none() || s.file.as_deref() == file || s.file.is_none())).collect();
                // The games keep some statics in other files (FireRed's HandleAction_* are in
                // battle_main.o): a name with one function only is that function.
                let fns: Vec<&Sym> = v.iter().filter(|s| s.function).collect();
                let pick = if matching.is_empty() && fns.len() == 1 { fns } else { matching };
                for s in pick {
                    funcs.entry(s.start()).or_insert(f);
                }
            }
        }
        let mut e = Engine {
            game,
            rom: rom.to_vec(),
            l,
            g,
            syms,
            fn_names,
            funcs,
            cmds: Vec::new(),
            ai_cmds: Vec::new(),
            encrypted,
            species_egg: 412,
            stp: false,
        };
        e.cmds = e.table("gBattleScriptingCommandsTable", None)?;
        e.ai_cmds = e.table("sBattleAICmdTable", Some("battle_ai_script_commands.o"))?;
        e.stp = e.syms.contains_key("Cmd_stpvarinc");
        // The species names run up to SPECIES_EGG (NUM_SPECIES == SPECIES_EGG in these builds).
        if let Some(names) = e.sym("gSpeciesNames") {
            e.species_egg = (names.size / 11) as u16;
        }
        // The layout's sizes against the symbols'.
        for (global, elem) in [("gBattleMons", l.battle_pokemon.sizeof), ("gDisableStructs", l.disable_struct.sizeof), ("gProtectStructs", l.protect_struct.sizeof), ("gSpecialStatuses", l.special_status.sizeof), ("gSideTimers", l.side_timer.sizeof)] {
            if let Some(s) = e.sym(global)
                && s.size != 4 * elem
                && !(global == "gSideTimers" && s.size == 2 * elem)
            {
                return Err(format!("{global} is {} bytes; the layout says {}", s.size, elem));
            }
        }
        for (global, size) in [("gBattleScripting", l.battle_scripting.sizeof), ("gBattleResults", l.battle_results.sizeof), ("gWishFutureKnock", l.wish_future_knock.sizeof)] {
            if let Some(s) = e.sym(global)
                && s.size != size
            {
                return Err(format!("{global} is {} bytes; the layout says {size}", s.size));
            }
        }
        Ok(e)
    }

    /// A table of function pointers in ROM, as (port, C name) by index.
    fn table(&self, name: &str, file: Option<&str>) -> Result<Vec<(Option<Func>, String)>, String> {
        let s = self.sym_in(name, file).ok_or_else(|| format!("{name} is not in the symbols"))?;
        let off = (s.addr & 0x01FF_FFFF) as usize;
        Ok((0..s.size as usize / 4)
            .map(|i| {
                let a = u32::from_le_bytes(self.rom[off + 4 * i..off + 4 * i + 4].try_into().unwrap()) & !1;
                (self.funcs.get(&a).copied(), self.fn_names.get(&a).cloned().unwrap_or_else(|| format!("{a:08X}")))
            })
            .collect())
    }

    /// A symbol: the global one, or the only static one.
    pub fn sym(&self, name: &str) -> Option<&Sym> {
        let v = self.syms.get(name)?;
        v.iter().find(|s| s.file.is_none()).or(if v.len() == 1 { v.first() } else { None })
    }

    /// A static symbol of an object file (`battle_main.o`), or else the global one.
    pub fn sym_in(&self, name: &str, file: Option<&str>) -> Option<&Sym> {
        let v = self.syms.get(name)?;
        match file {
            Some(f) => v.iter().find(|s| s.file.as_deref() == Some(f)).or_else(|| v.iter().find(|s| s.file.is_none())),
            None => self.sym(name),
        }
    }

    /// The address of a symbol (a function's with its Thumb bit, as C's function pointers hold
    /// it), or `NONE`.
    pub fn addr(&self, name: &str) -> u32 {
        self.sym(name).map_or(NONE, |s| s.addr)
    }

    /// The C name of the function at `addr` (Thumb bit ignored).
    pub fn fn_name(&self, addr: u32) -> Option<&str> {
        self.fn_names.get(&(addr & !1)).map(|s| s.as_str())
    }
}
