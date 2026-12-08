//! Data tables read straight out of the ROM under test, found through its `.sym` file, so names,
//! move data, base stats and the type chart always match the build being simulated.

use crate::charmap::decode_name;
use crate::symbols::{Sym, Symbols};
use anyhow::{Result, anyhow, bail};

/// Types at or above this value are special (pokecrystal `SPECIAL EQU FIRE`).
pub const SPECIAL_TYPE: u8 = 20;

pub const MOVE_LENGTH: usize = 7;
pub const BASE_DATA_SIZE: usize = 32;
pub const ITEMATTR_LENGTH: usize = 7;
pub const MON_NAME_LENGTH: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveData {
    pub id: u8,
    pub name: String,
    pub effect: u8,
    pub power: u8,
    pub kind: u8,
    pub accuracy: u8,
    pub pp: u8,
    pub effect_chance: u8,
}

impl MoveData {
    pub fn is_special(&self) -> bool {
        self.kind >= SPECIAL_TYPE
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseStats {
    pub species: u8,
    pub name: String,
    /// HP, Attack, Defense, Speed, Special Attack, Special Defense.
    pub stats: [u8; 6],
    pub types: [u8; 2],
    pub growth_rate: u8,
    /// The gender ratio byte (`GENDER_F0` 0 .. `GENDER_F100` 254, 255 genderless).
    pub gender_ratio: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemData {
    pub id: u8,
    pub name: String,
    pub held_effect: u8,
    pub param: u8,
}

/// One row of the type chart: attacking type, defending type, multiplier in tenths.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Matchup {
    pub attacker: u8,
    pub defender: u8,
    pub tenths: u8,
}

/// A trainer as defined in the ROM's party data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainerData {
    pub class: u8,
    pub id: u8,
    pub name: String,
    pub party: Vec<TrainerMon>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainerMon {
    pub level: u8,
    pub species: u8,
    pub item: u8,
    /// All zero when the trainer type gives no moves (the game fills in level-up moves).
    pub moves: [u8; 4],
}

#[derive(Clone, Debug, Default)]
pub struct RomData {
    pub trainers: Vec<TrainerData>,
    /// Indexed by move id; index 0 is a placeholder.
    pub moves: Vec<MoveData>,
    /// Indexed by species id; index 0 is a placeholder.
    pub species: Vec<BaseStats>,
    /// Indexed by item id; index 0 is a placeholder.
    pub items: Vec<ItemData>,
    pub type_names: Vec<String>,
    pub trainer_classes: Vec<String>,
    /// In ROM order. Entries after `foresight_index` are skipped against an identified target.
    pub matchups: Vec<Matchup>,
    pub foresight_index: usize,
    /// (weather, type, multiplier in tenths)
    pub weather_type_mods: Vec<(u8, u8, u8)>,
    /// (weather, move effect, multiplier in tenths)
    pub weather_move_mods: Vec<(u8, u8, u8)>,
    /// Type boosted by each badge: Johto badges 0-7 then Kanto badges 0-7.
    pub badge_types: Vec<u8>,
    /// (held item effect, type)
    pub type_boost_items: Vec<(u8, u8)>,
    pub high_crit_moves: Vec<u8>,
    pub crit_chances: Vec<u8>,
    /// Level-up moves by species id (index 0 empty): (level, move), from `EvosAttacksPointers`.
    /// Empty where the symbols do not have it.
    pub learnsets: Vec<Vec<(u8, u8)>>,
}

/// The level-up moves of every species: `EvosAttacksPointers` points (within its bank) at each
/// species' evolutions, then its (level, move) pairs, each list ending in 0.
fn read_learnsets(rom: &[u8], syms: &Symbols, species: usize) -> Vec<Vec<(u8, u8)>> {
    let Ok(table) = syms.require("EvosAttacksPointers") else { return Vec::new() };
    let mut out = vec![Vec::new()];
    for i in 0..species {
        let at = table.rom_offset() + i * 2;
        let Some(p) = rom.get(at..at + 2) else { break };
        let mut off = Sym { bank: table.bank, addr: u16::from_le_bytes([p[0], p[1]]) }.rom_offset();
        // Evolutions: EVOLVE_STAT takes 4 bytes, the others 3.
        while let Some(&kind) = rom.get(off) {
            off += match kind {
                0 => break,
                5 => 4,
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

fn table<'a>(rom: &'a [u8], syms: &Symbols, name: &str) -> Result<&'a [u8]> {
    let start = syms.require(name)?;
    let end = syms.next_after(start).ok_or_else(|| anyhow!("cannot find the end of `{name}`"))?;
    let off = start.rom_offset();
    let len = (end.addr - start.addr) as usize;
    rom.get(off..off + len).ok_or_else(|| anyhow!("`{name}` lies outside the ROM"))
}

fn at(rom: &[u8], sym: Sym) -> &[u8] {
    &rom[sym.rom_offset()..]
}

/// Read `@`-terminated strings one after another.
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
    let groups = syms.require("TrainerGroups")?;
    let base = groups.rom_offset();
    // Party data sits in the same bank as the pointer table.
    let ptrs: Vec<u16> = (0..num_classes.saturating_sub(1))
        .map(|i| u16::from_le_bytes([rom[base + i * 2], rom[base + i * 2 + 1]]))
        .collect();
    let mut sorted = ptrs.clone();
    sorted.sort_unstable();
    let last = *sorted.last().ok_or_else(|| anyhow!("no trainer groups"))?;
    let bank_end = syms.next_after(Sym { bank: groups.bank, addr: last }).map(|s| s.addr).unwrap_or(0x8000);
    let mut out = Vec::new();
    for (i, &start) in ptrs.iter().enumerate() {
        let end = sorted.iter().copied().find(|&p| p > start).unwrap_or(bank_end);
        let mut off = Sym { bank: groups.bank, addr: start }.rom_offset();
        let stop = Sym { bank: groups.bank, addr: end }.rom_offset();
        let mut id = 1u8;
        while off < stop {
            let name_end = rom[off..].iter().position(|&b| b == 0x50).unwrap_or(0);
            let name = decode_name(&rom[off..off + name_end]);
            off += name_end + 1;
            let kind = rom[off];
            off += 1;
            let mut party = Vec::new();
            while rom[off] != 0xff && party.len() < 6 {
                let (level, species) = (rom[off], rom[off + 1]);
                off += 2;
                let mut item = 0;
                if kind & 2 != 0 {
                    item = rom[off];
                    off += 1;
                }
                let mut moves = [0u8; 4];
                if kind & 1 != 0 {
                    moves.copy_from_slice(&rom[off..off + 4]);
                    off += 4;
                }
                party.push(TrainerMon { level, species, item, moves });
            }
            off += 1;
            out.push(TrainerData { class: (i + 1) as u8, id, name, party });
            id = id.wrapping_add(1);
        }
    }
    Ok(out)
}

/// Normalize a name for lookup: uppercase letters and digits only ("Body Slam" == "BODY SLAM").
pub fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_uppercase())
        .map(|c| if c == 'É' { 'E' } else { c })
        .collect()
}

impl RomData {
    pub fn load(rom: &[u8], syms: &Symbols) -> Result<RomData> {
        let move_table = table(rom, syms, "Moves")?;
        let num_moves = move_table.len() / MOVE_LENGTH;
        let move_names = string_list(at(rom, syms.require("MoveNames")?), num_moves);
        let mut moves = vec![MoveData {
            id: 0,
            name: "-".into(),
            effect: 0,
            power: 0,
            kind: 0,
            accuracy: 0,
            pp: 0,
            effect_chance: 0,
        }];
        for (i, m) in move_table.chunks_exact(MOVE_LENGTH).enumerate() {
            moves.push(MoveData {
                id: (i + 1) as u8,
                name: move_names[i].clone(),
                effect: m[1],
                power: m[2],
                kind: m[3],
                accuracy: m[4],
                pp: m[5],
                effect_chance: m[6],
            });
        }

        let base = table(rom, syms, "BaseData")?;
        let names = at(rom, syms.require("PokemonNames")?);
        let mut species = vec![BaseStats {
            species: 0,
            name: "-".into(),
            stats: [0; 6],
            types: [0; 2],
            growth_rate: 0,
            gender_ratio: 255,
        }];
        for (i, b) in base.chunks_exact(BASE_DATA_SIZE).enumerate() {
            let name = decode_name(&names[i * MON_NAME_LENGTH..(i + 1) * MON_NAME_LENGTH]);
            species.push(BaseStats {
                species: (i + 1) as u8,
                name,
                stats: [b[1], b[2], b[3], b[4], b[5], b[6]],
                types: [b[7], b[8]],
                growth_rate: b[22],
                gender_ratio: b[13],
            });
        }

        let attrs = table(rom, syms, "ItemAttributes")?;
        let num_items = attrs.len() / ITEMATTR_LENGTH;
        let item_names = string_list(at(rom, syms.require("ItemNames")?), num_items);
        let mut items = vec![ItemData { id: 0, name: "-".into(), held_effect: 0, param: 0 }];
        for (i, a) in attrs.chunks_exact(ITEMATTR_LENGTH).enumerate() {
            items.push(ItemData { id: (i + 1) as u8, name: item_names[i].clone(), held_effect: a[2], param: a[3] });
        }

        let type_ptrs = table(rom, syms, "TypeNames")?;
        let type_bank = syms.require("TypeNames")?.bank;
        let type_names = type_ptrs
            .chunks_exact(2)
            .map(|p| {
                let addr = u16::from_le_bytes([p[0], p[1]]);
                let s = Sym { bank: type_bank, addr };
                string_list(at(rom, s), 1).remove(0)
            })
            .collect();

        let class_names = table(rom, syms, "TrainerClassNames")?;
        let mut trainer_classes = vec!["-".to_string()];
        trainer_classes.extend(string_list(class_names, class_names.iter().filter(|&&b| b == 0x50).count()));

        let mut matchups = Vec::new();
        let mut foresight_index = usize::MAX;
        let mut t = at(rom, syms.require("TypeMatchups")?);
        loop {
            match t[0] {
                0xff => break,
                0xfe => {
                    foresight_index = matchups.len();
                    t = &t[1..];
                }
                a => {
                    matchups.push(Matchup { attacker: a, defender: t[1], tenths: t[2] });
                    t = &t[3..];
                }
            }
        }

        let triples = |name: &str| -> Result<Vec<(u8, u8, u8)>> {
            let mut out = Vec::new();
            let mut t = at(rom, syms.require(name)?);
            while t[0] != 0xff {
                out.push((t[0], t[1], t[2]));
                t = &t[3..];
            }
            Ok(out)
        };
        let weather_type_mods = triples("WeatherTypeModifiers")?;
        let weather_move_mods = triples("WeatherMoveModifiers")?;

        let badge_types = at(rom, syms.require("BadgeTypeBoosts")?).iter().take_while(|&&b| b != 0xff).copied().collect();
        let mut type_boost_items = Vec::new();
        let mut t = at(rom, syms.require("TypeBoostItems")?);
        while t[0] != 0xff {
            type_boost_items.push((t[0], t[1]));
            t = &t[2..];
        }
        let high_crit_moves = at(rom, syms.require("CriticalHitMoves")?).iter().take_while(|&&b| b != 0xff).copied().collect();
        let crit_chances = at(rom, syms.require("CriticalHitChances")?)[..7].to_vec();

        let trainers = read_trainers(rom, syms, trainer_classes.len())?;
        let learnsets = read_learnsets(rom, syms, species.len() - 1);

        let data = RomData {
            trainers,
            moves,
            species,
            items,
            type_names,
            trainer_classes,
            matchups,
            foresight_index,
            weather_type_mods,
            weather_move_mods,
            badge_types,
            type_boost_items,
            high_crit_moves,
            crit_chances,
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
        expect("species 1", self.species.get(1).map(|s| s.name.as_str()).unwrap_or(""), "BULBASAUR")?;
        expect("item 1", self.items.get(1).map(|s| s.name.as_str()).unwrap_or(""), "MASTER BALL")?;
        expect("type 0", self.type_names.first().map(|s| s.as_str()).unwrap_or(""), "NORMAL")?;
        if self.species.get(1).map(|s| s.stats) != Some([45, 49, 49, 45, 65, 65]) {
            bail!("the .sym file does not match the ROM: Bulbasaur's base stats are wrong");
        }
        Ok(())
    }

    pub fn move_name(&self, id: u8) -> &str {
        self.moves.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn species_name(&self, id: u8) -> &str {
        self.species.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn item_name(&self, id: u8) -> &str {
        if id == 0 {
            return "no item";
        }
        self.items.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn type_name(&self, id: u8) -> &str {
        self.type_names.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn trainer_class_name(&self, id: u8) -> &str {
        self.trainer_classes.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn find_move(&self, name: &str) -> Option<&MoveData> {
        let n = normalize(name);
        self.moves.iter().skip(1).find(|m| normalize(&m.name) == n)
    }

    pub fn find_species(&self, name: &str) -> Option<&BaseStats> {
        let n = normalize(name);
        self.species.iter().skip(1).find(|m| normalize(&m.name) == n)
    }

    pub fn find_item(&self, name: &str) -> Option<&ItemData> {
        let n = normalize(name);
        self.items.iter().skip(1).find(|m| normalize(&m.name) == n)
    }

    /// Trainers whose own name matches (e.g. `RED`), or `CLASS:ID` with numbers.
    pub fn find_trainers(&self, name: &str) -> Vec<&TrainerData> {
        if let Some((c, i)) = name.split_once(':')
            && let (Ok(c), Ok(i)) = (c.trim().parse::<u8>(), i.trim().parse::<u8>()) {
                return self.trainers.iter().filter(|t| t.class == c && t.id == i).collect();
            }
        let n = normalize(name);
        self.trainers.iter().filter(|t| normalize(&t.name) == n).collect()
    }

    /// Combined multiplier (in tenths, applied entry by entry) of `kind` against `defender`.
    pub fn effectiveness_entries(&self, kind: u8, defender: [u8; 2], identified: bool) -> Vec<u8> {
        self.matchups
            .iter()
            .enumerate()
            .filter(|(i, _)| !(identified && *i >= self.foresight_index))
            .filter(|(_, m)| m.attacker == kind && (m.defender == defender[0] || m.defender == defender[1]))
            .map(|(_, m)| m.tenths)
            .collect()
    }
}

/// A name read from the wrong place can be any length of other text: the start of it.
fn clip(s: &str) -> String {
    if s.chars().count() <= 40 { s.to_string() } else { format!("{}…", s.chars().take(40).collect::<String>()) }
}

