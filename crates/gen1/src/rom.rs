//! Data tables read straight out of the ROM under test, found through its `.sym` file, so names,
//! move data, base stats, types and the type chart always match the build being simulated
//! (including a patch's extra types and species).

use crystal::charmap::decode_name;
use crystal::symbols::{Sym, Symbols};
use anyhow::{Result, anyhow, bail};

/// Types at or above this value are special (`SPECIAL EQU FIRE`).
pub const SPECIAL_TYPE: u8 = 20;

pub const MOVE_LENGTH: usize = 6;
pub const BASE_DATA_SIZE: usize = 28;
pub const MON_NAME_LENGTH: usize = 10;
/// `OPP_ID_OFFSET`: `wCurOpponent` values from here up are trainer classes.
pub const OPP_ID_OFFSET: u8 = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveData {
    pub id: u8,
    pub name: String,
    pub effect: u8,
    pub power: u8,
    pub kind: u8,
    /// Out of 255.
    pub accuracy: u8,
    pub pp: u8,
}

impl MoveData {
    pub fn is_special(&self) -> bool {
        self.kind >= SPECIAL_TYPE
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseStats {
    pub dex: u8,
    /// HP, Attack, Defense, Speed, Special.
    pub stats: [u8; 5],
    pub types: [u8; 2],
    pub catch_rate: u8,
    pub level1_moves: [u8; 4],
    pub growth_rate: u8,
}

/// One row of the type chart: attacking type, defending type, multiplier in tenths.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Matchup {
    pub attacker: u8,
    pub defender: u8,
    pub tenths: u8,
}

/// A trainer as defined in the ROM's party data (moves come from the learnsets at load time).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainerData {
    pub class: u8,
    pub id: u8,
    /// (level, internal species id)
    pub party: Vec<(u8, u8)>,
}

#[derive(Clone, Debug, Default)]
pub struct RomData {
    /// Indexed by move id; index 0 is a placeholder.
    pub moves: Vec<MoveData>,
    /// Indexed by internal species id; index 0 is a placeholder.
    pub species_names: Vec<String>,
    /// Pokédex number of each internal species id (0 for unused slots).
    pub dex_of: Vec<u8>,
    /// Indexed by Pokédex number; index 0 is a placeholder.
    pub base: Vec<BaseStats>,
    /// Indexed by item id; index 0 is a placeholder.
    pub items: Vec<String>,
    /// Indexed by type id.
    pub type_names: Vec<String>,
    /// Indexed by trainer class; index 0 is a placeholder.
    pub trainer_classes: Vec<String>,
    /// In ROM order.
    pub matchups: Vec<Matchup>,
    pub high_crit_moves: Vec<u8>,
    pub trainers: Vec<TrainerData>,
    /// `GrowthRateTable` rows: (numerator, denominator, quadratic, linear, constant).
    pub growth_rates: Vec<(i64, i64, i64, i64, i64)>,
    /// Level-up moves by internal species id (index 0 empty): (level, move), from
    /// `EvosMovesPointerTable`. Empty where the symbols do not have it.
    pub learnsets: Vec<Vec<(u8, u8)>>,
}

/// The level-up moves of every species: `EvosMovesPointerTable` points (within its bank) at each
/// species' evolutions, then its (level, move) pairs, each list ending in 0.
fn read_learnsets(rom: &[u8], syms: &Symbols, species: usize) -> Vec<Vec<(u8, u8)>> {
    let Ok(table) = syms.require("EvosMovesPointerTable") else { return Vec::new() };
    let mut out = vec![Vec::new()];
    for i in 0..species {
        let at = table.rom_offset() + i * 2;
        let Some(p) = rom.get(at..at + 2) else { break };
        let mut off = Sym { bank: table.bank, addr: u16::from_le_bytes([p[0], p[1]]) }.rom_offset();
        // Evolutions: EV_LEVEL and EV_TRADE take 3 bytes, EV_ITEM 4.
        while let Some(&kind) = rom.get(off) {
            off += match kind {
                0 => break,
                2 => 4,
                _ => 3,
            };
        }
        off += 1;
        let mut moves = Vec::new();
        while let (Some(&level), Some(&mv)) = (rom.get(off), rom.get(off + 1)) {
            if level == 0 {
                break;
            }
            moves.push((level, mv));
            off += 2;
        }
        out.push(moves);
    }
    out
}

fn region(syms: &Symbols, name: &str) -> Result<(Sym, Sym)> {
    let start = syms.require(name)?;
    let end = syms.next_after(start).ok_or_else(|| anyhow!("cannot find the end of `{name}`"))?;
    Ok((start, end))
}

fn table<'a>(rom: &'a [u8], syms: &Symbols, name: &str) -> Result<&'a [u8]> {
    let (start, end) = region(syms, name)?;
    let off = start.rom_offset();
    let len = (end.addr - start.addr) as usize;
    rom.get(off..off + len).ok_or_else(|| anyhow!("`{name}` lies outside the ROM"))
}

/// The table at `name`, up to the next symbol that is not one of its own local labels.
fn table_to_next_global<'a>(rom: &'a [u8], syms: &Symbols, name: &str) -> Result<&'a [u8]> {
    let start = syms.require(name)?;
    let mut end = start;
    loop {
        end = syms.next_after(end).ok_or_else(|| anyhow!("cannot find the end of `{name}`"))?;
        if !syms.name_at(end.bank, end.addr).is_some_and(|n| n.starts_with(&format!("{name}."))) {
            break;
        }
    }
    let off = start.rom_offset();
    rom.get(off..off + (end.addr - start.addr) as usize).ok_or_else(|| anyhow!("`{name}` lies outside the ROM"))
}

/// `@`-terminated strings filling `bytes`.
fn strings_in(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        let end = rest.iter().position(|&b| b == 0x50).unwrap_or(rest.len());
        out.push(decode_name(&rest[..end]));
        rest = rest.get(end + 1..).unwrap_or(&[]);
    }
    out
}

/// `count` `@`-terminated strings from `bytes`.
fn string_list(bytes: &[u8], count: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(count);
    let mut rest = bytes;
    for _ in 0..count {
        let end = rest.iter().position(|&b| b == 0x50).unwrap_or(rest.len());
        out.push(decode_name(&rest[..end]));
        rest = rest.get(end + 1..).unwrap_or(&[]);
    }
    out
}

fn read_trainers(rom: &[u8], syms: &Symbols, num_classes: usize) -> Result<Vec<TrainerData>> {
    let ptrs_sym = syms.require("TrainerDataPointers")?;
    let base = ptrs_sym.rom_offset();
    let bank = ptrs_sym.bank;
    let ptrs: Vec<u16> = (0..num_classes).map(|i| u16::from_le_bytes([rom[base + i * 2], rom[base + i * 2 + 1]])).collect();
    let mut sorted = ptrs.clone();
    sorted.sort_unstable();
    sorted.dedup();
    let last = *sorted.last().ok_or_else(|| anyhow!("no trainer classes"))?;
    let bank_end = syms
        .next_after(Sym { bank, addr: last })
        .map(|s| s.addr)
        .filter(|&a| a > last)
        .unwrap_or(0x8000);
    let mut out = Vec::new();
    for (i, &start) in ptrs.iter().enumerate() {
        let end = sorted.iter().copied().find(|&p| p > start).unwrap_or(bank_end);
        let mut off = Sym { bank, addr: start }.rom_offset();
        let stop = Sym { bank, addr: end }.rom_offset();
        let mut id = 1u8;
        while off < stop {
            let mut party = Vec::new();
            if rom[off] == 0xff {
                // Each mon with its own level.
                off += 1;
                while off < stop && rom[off] != 0 {
                    party.push((rom[off], rom[off + 1]));
                    off += 2;
                }
            } else {
                let level = rom[off];
                off += 1;
                while off < stop && rom[off] != 0 {
                    party.push((level, rom[off]));
                    off += 1;
                }
            }
            off += 1;
            if !party.is_empty() {
                out.push(TrainerData { class: (i + 1) as u8, id, party });
            }
            id = id.wrapping_add(1);
        }
    }
    Ok(out)
}

impl RomData {
    pub fn load(rom: &[u8], syms: &Symbols) -> Result<RomData> {
        let move_table = table(rom, syms, "Moves")?;
        let num_moves = move_table.len() / MOVE_LENGTH;
        let move_names = string_list(&rom[syms.require("MoveNames")?.rom_offset()..], num_moves);
        let mut moves = vec![MoveData { id: 0, name: "-".into(), effect: 0, power: 0, kind: 0, accuracy: 0, pp: 0 }];
        for (i, m) in move_table.chunks_exact(MOVE_LENGTH).enumerate() {
            moves.push(MoveData {
                id: (i + 1) as u8,
                name: move_names[i].clone(),
                effect: m[1],
                power: m[2],
                kind: m[3],
                accuracy: m[4],
                pp: m[5],
            });
        }

        let names = table(rom, syms, "MonsterNames")?;
        let mut species_names = vec!["-".to_string()];
        species_names.extend(names.chunks_exact(MON_NAME_LENGTH).map(decode_name));
        let order = &rom[syms.require("PokedexOrder")?.rom_offset()..];
        let mut dex_of = vec![0u8];
        dex_of.extend(order.iter().take(species_names.len() - 1).copied());

        let base_table = table(rom, syms, "BaseStats")?;
        let mut base = vec![BaseStats { dex: 0, stats: [0; 5], types: [0; 2], catch_rate: 0, level1_moves: [0; 4], growth_rate: 0 }];
        for b in base_table.chunks_exact(BASE_DATA_SIZE) {
            base.push(BaseStats {
                dex: b[0],
                stats: [b[1], b[2], b[3], b[4], b[5]],
                types: [b[6], b[7]],
                catch_rate: b[8],
                level1_moves: [b[15], b[16], b[17], b[18]],
                growth_rate: b[19],
            });
        }

        let mut items = vec!["-".to_string()];
        items.extend(strings_in(table(rom, syms, "ItemNames")?));

        let type_ptrs = table_to_next_global(rom, syms, "TypeNames")?;
        let type_sym = syms.require("TypeNames")?;
        // The pointer table ends where the first string starts (what follows the strings is not
        // pointers, so stop there).
        let mut first_string = u16::MAX;
        let mut num_types = 0;
        for p in type_ptrs.chunks_exact(2) {
            if type_sym.addr as usize + num_types * 2 >= first_string as usize {
                break;
            }
            first_string = first_string.min(u16::from_le_bytes([p[0], p[1]]));
            num_types += 1;
        }
        let type_names = type_ptrs
            .chunks_exact(2)
            .take(num_types)
            .map(|p| {
                let s = Sym { bank: type_sym.bank, addr: u16::from_le_bytes([p[0], p[1]]) };
                string_list(&rom[s.rom_offset()..], 1).remove(0)
            })
            .collect();

        let mut trainer_classes = vec!["-".to_string()];
        trainer_classes.extend(strings_in(table(rom, syms, "TrainerNames")?));

        let mut matchups = Vec::new();
        let mut t = &rom[syms.require("TypeEffects")?.rom_offset()..];
        while t[0] != 0xff {
            matchups.push(Matchup { attacker: t[0], defender: t[1], tenths: t[2] });
            t = &t[3..];
        }

        let high_crit_moves = rom[syms.require("HighCriticalMoves")?.rom_offset()..].iter().take_while(|&&b| b != 0xff).copied().collect();

        let g = table(rom, syms, "GrowthRateTable")?;
        let growth_rates = g
            .chunks_exact(4)
            .map(|r| {
                let (num, den) = ((r[0] >> 4) as i64, (r[0] & 0xf) as i64);
                let quad = if r[1] & 0x80 != 0 { -((r[1] & 0x7f) as i64) } else { r[1] as i64 };
                (num, den, quad, r[2] as i64, r[3] as i64)
            })
            .collect();

        let trainers = read_trainers(rom, syms, trainer_classes.len() - 1)?;
        let learnsets = read_learnsets(rom, syms, species_names.len() - 1);

        let data = RomData {
            moves,
            species_names,
            dex_of,
            base,
            items,
            type_names,
            trainer_classes,
            matchups,
            high_crit_moves,
            trainers,
            growth_rates,
            learnsets,
        };
        data.sanity_check()?;
        Ok(data)
    }

    /// Catch a `.sym` file that does not belong to the ROM: known names must decode where the
    /// symbols say they are.
    fn sanity_check(&self) -> Result<()> {
        let expect = |what: &str, got: &str, want: &str| -> Result<()> {
            if got != want {
                bail!("the .sym file does not match the ROM: {what} reads as `{}`, expected `{want}`", clip(got));
            }
            Ok(())
        };
        expect("move 1", self.moves.get(1).map(|m| m.name.as_str()).unwrap_or(""), "POUND")?;
        expect("species 1", self.species_names.get(1).map(|s| s.as_str()).unwrap_or(""), "RHYDON")?;
        expect("item 1", self.items.get(1).map(|s| s.as_str()).unwrap_or(""), "MASTER BALL")?;
        expect("type 0", self.type_names.first().map(|s| s.as_str()).unwrap_or(""), "NORMAL")?;
        if self.base.get(1).map(|b| b.stats) != Some([45, 49, 49, 45, 65]) {
            bail!("the .sym file does not match the ROM: Bulbasaur's base stats are wrong");
        }
        if self.dex_of.get(1) != Some(&112) {
            bail!("the .sym file does not match the ROM: Rhydon is not Pokédex #112");
        }
        Ok(())
    }

    pub fn move_name(&self, id: u8) -> &str {
        self.moves.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn species_name(&self, id: u8) -> &str {
        self.species_names.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn item_name(&self, id: u8) -> &str {
        if id == 0 {
            return "no item";
        }
        self.items.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn type_name(&self, id: u8) -> &str {
        self.type_names.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn trainer_class_name(&self, id: u8) -> &str {
        self.trainer_classes.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    /// Base stats of an internal species id.
    pub fn base_of(&self, species: u8) -> Option<&BaseStats> {
        let dex = *self.dex_of.get(species as usize)?;
        self.base.get(dex as usize).filter(|_| dex != 0)
    }

    pub fn find_move(&self, name: &str) -> Option<&MoveData> {
        let n = crystal::rom::normalize(name);
        self.moves.iter().skip(1).find(|m| crystal::rom::normalize(&m.name) == n)
    }

    /// Internal species id by name.
    pub fn find_species(&self, name: &str) -> Option<u8> {
        let n = crystal::rom::normalize(name);
        self.species_names.iter().enumerate().skip(1).find(|(i, s)| crystal::rom::normalize(s) == n && self.dex_of[*i] != 0).map(|(i, _)| i as u8)
    }

    /// Trainers of a class by its name (e.g. `BROCK`), or `CLASS:ID` with numbers.
    pub fn find_trainers(&self, name: &str) -> Vec<&TrainerData> {
        if let Some((c, i)) = name.split_once(':')
            && let (Ok(c), Ok(i)) = (c.trim().parse::<u8>(), i.trim().parse::<u8>())
        {
            return self.trainers.iter().filter(|t| t.class == c && t.id == i).collect();
        }
        let n = crystal::rom::normalize(name);
        self.trainers.iter().filter(|t| crystal::rom::normalize(self.trainer_class_name(t.class)) == n).collect()
    }

    /// Combined type-chart entries (tenths, in ROM order) of `kind` against `defender`.
    pub fn effectiveness_entries(&self, kind: u8, defender: [u8; 2]) -> Vec<u8> {
        self.matchups
            .iter()
            .filter(|m| m.attacker == kind && (m.defender == defender[0] || m.defender == defender[1]))
            .map(|m| m.tenths)
            .collect()
    }

    /// Experience needed for `level` under a growth rate.
    pub fn exp_at_level(&self, growth_rate: u8, level: u8) -> u32 {
        let Some(&(num, den, quad, lin, sub)) = self.growth_rates.get(growth_rate as usize) else { return 0 };
        let n = level as i64;
        (num * n * n * n / den.max(1) + quad * n * n + lin * n - sub).max(0) as u32
    }
}

/// A name read from the wrong place can be any length of other text: the start of it.
fn clip(s: &str) -> String {
    if s.chars().count() <= 40 { s.to_string() } else { format!("{}…", s.chars().take(40).collect::<String>()) }
}

