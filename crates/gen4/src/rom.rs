//! Data tables read straight out of the ROM under test, so names, move data, base stats, items,
//! trainers and the type chart always match the build simulated: the NitroFS archives (moves,
//! species, items, trainers, text), and tables in the ARM9 binary and the battle overlay, found
//! through the symbol list. Ids the battle engine compares against (move effects, abilities, hold
//! effects, species) are resolved by name rather than hard-coded.

use crate::msg;
use crate::nitro::{NdsRom, narc};
use crate::syms::{Sym, Syms};
use anyhow::{Context, Result, anyhow, bail};

/// Which Generation 4 game a ROM is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Version {
    Platinum,
    HeartGold,
    SoulSilver,
}

impl Version {
    /// From the cartridge header's game code.
    pub fn of_code(code: &str) -> Option<Version> {
        match code.get(..3)? {
            "CPU" => Some(Version::Platinum),
            "IPK" => Some(Version::HeartGold),
            "IPG" => Some(Version::SoulSilver),
            _ => None,
        }
    }

    pub fn hgss(self) -> bool {
        self != Version::Platinum
    }

    /// The battle engine's overlay.
    pub fn battle_overlay(self) -> u32 {
        if self.hgss() { 12 } else { 16 }
    }
}

/// Where each table lives in the file system, and the message banks of the names.
struct Layout {
    moves: &'static str,
    personal: &'static str,
    growth: &'static str,
    /// Level-up moves, by personal-data index.
    learnsets: &'static str,
    items: &'static str,
    trdata: &'static str,
    trpoke: &'static str,
    msg: &'static str,
    bank_items: usize,
    bank_species: usize,
    bank_abilities: usize,
    bank_trainer_names: usize,
    bank_trainer_classes: usize,
    bank_types: usize,
    bank_moves: usize,
}

const PLATINUM: Layout = Layout {
    moves: "poketool/waza/pl_waza_tbl.narc",
    personal: "poketool/personal/pl_personal.narc",
    growth: "poketool/personal/pl_growtbl.narc",
    learnsets: "poketool/personal/wotbl.narc",
    items: "itemtool/itemdata/pl_item_data.narc",
    trdata: "poketool/trainer/trdata.narc",
    trpoke: "poketool/trainer/trpoke.narc",
    msg: "msgdata/pl_msg.narc",
    bank_items: 392,
    bank_species: 412,
    bank_abilities: 610,
    bank_trainer_names: 618,
    bank_trainer_classes: 619,
    bank_types: 624,
    bank_moves: 647,
};

const HGSS: Layout = Layout {
    moves: "a/0/1/1",
    personal: "a/0/0/2",
    growth: "a/0/0/3",
    learnsets: "a/0/3/3",
    items: "a/0/1/7",
    trdata: "a/0/5/5",
    trpoke: "a/0/5/6",
    msg: "a/0/2/7",
    bank_items: 222,
    bank_species: 237,
    bank_abilities: 720,
    bank_trainer_names: 729,
    bank_trainer_classes: 730,
    bank_types: 735,
    bank_moves: 750,
};

/// `TYPE_MYSTERY` (the "???" type).
pub const TYPE_MYSTERY: u8 = 9;

/// Move classes.
pub const CLASS_PHYSICAL: u8 = 0;
pub const CLASS_SPECIAL: u8 = 1;
pub const CLASS_STATUS: u8 = 2;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct MoveData {
    pub id: u16,
    pub name: String,
    pub effect: u16,
    /// Physical, special or status (the Generation 4 split).
    pub class: u8,
    pub power: u8,
    pub kind: u8,
    pub accuracy: u8,
    pub pp: u8,
    pub effect_chance: u8,
    pub range: u16,
    pub priority: i8,
    pub flags: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SpeciesInfo {
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub stats: [u8; 6],
    pub types: [u8; 2],
    pub catch_rate: u8,
    pub exp_yield: u8,
    pub gender_ratio: u8,
    pub friendship: u8,
    pub growth_rate: u8,
    pub abilities: [u8; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ItemData {
    pub id: u16,
    pub name: String,
    pub hold_effect: u8,
    pub hold_effect_param: u8,
    pub fling_power: u8,
    pub natural_gift_power: u8,
    pub natural_gift_type: u8,
}

/// One row of the type chart: attacking type, defending type, multiplier in tenths. The marker
/// row (0xFE, 0xFE, 0) separates the Normal/Fighting-vs-Ghost immunities that Foresight skips.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Matchup {
    pub attacker: u8,
    pub defender: u8,
    pub tenths: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainerMon {
    /// IV scale (0-255; all IVs are `scale * 31 / 255`).
    pub iv_scale: u8,
    /// HeartGold/SoulSilver: forced gender (low nibble) and ability slot (high nibble).
    pub gender_ability: u8,
    pub level: u8,
    pub species: u16,
    pub form: u8,
    pub item: u16,
    /// All zero when the trainer uses level-up moves.
    pub moves: [u16; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainerData {
    pub id: u16,
    pub class: u8,
    pub name: String,
    pub double: bool,
    pub ai_mask: u32,
    pub items: [u16; 4],
    pub party: Vec<TrainerMon>,
}

/// Move effects the damage calculator and the backend look at, resolved from moves that have them.
#[derive(Clone, Debug, Default)]
pub struct Effects {
    pub hit: u16,
    /// Stat-raising effects: (effect, stat index 0-6 as in the strategy: atk def spe spa spd acc eva).
    pub raises: Vec<(u16, usize)>,
    /// Effects that lower a stat of the target, always or by chance: (effect, stat index as in `raises`).
    pub lowers: Vec<(u16, usize)>,
    pub halve_defense: u16,
    pub remove_screens: u16,
    pub false_swipe: u16,
    pub return_: u16,
    pub frustration: u16,
    pub flail: u16,
    pub hidden_power: u16,
    pub eruption: u16,
    pub wring_out: u16,
    pub gyro_ball: u16,
    pub low_kick: u16,
    pub punishment: u16,
    pub trump_card: u16,
    pub brine: u16,
    pub facade: u16,
    pub weather_ball: u16,
    pub rollout: u16,
    pub fury_cutter: u16,
    pub natural_gift: u16,
    pub fling: u16,
    pub smelling_salt: u16,
    pub wake_up_slap: u16,
    pub hit_flying: Vec<u16>,
    pub hit_digging: u16,
    pub hit_diving: u16,
    pub hit_minimized: u16,
    pub payback: u16,
    pub revenge: u16,
    pub assurance: u16,
    pub pursuit: u16,
    pub magnitude: u16,
    pub present: u16,
    pub psywave: u16,
    pub spit_up: u16,
    pub dragon_rage: u16,
    pub sonicboom: u16,
    pub level_damage: u16,
    pub super_fang: u16,
    pub endeavor: u16,
    pub counter: u16,
    pub mirror_coat: u16,
    pub metal_burst: u16,
    pub bide: u16,
    pub future_sight: Vec<u16>,
    pub beat_up: u16,
    pub ohko: u16,
    pub multi_hit: u16,
    pub double_hit: Vec<u16>,
    pub triple_kick: u16,
    pub solar_beam: u16,
    /// Effects whose script raises the crit stage by one (Slash and the like).
    pub high_crit: Vec<u16>,
    /// Recoil and crash effects (Reckless).
    pub reckless: Vec<u16>,
}

/// Abilities, hold effects, species and moves the battle engine checks by id.
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub ab: std::collections::HashMap<&'static str, u8>,
    pub he: std::collections::HashMap<&'static str, u8>,
    pub sp: std::collections::HashMap<&'static str, u16>,
    pub struggle: u16,
    pub solar_beam: u16,
}

impl Known {
    /// The id of an ability (0xFF, matching nothing, if the ROM lacks it).
    pub fn ability(&self, name: &str) -> u8 {
        self.ab.get(name).copied().unwrap_or(0xFF)
    }

    /// The hold effect of an item (0xFF if the ROM lacks it).
    pub fn hold(&self, name: &str) -> u8 {
        self.he.get(name).copied().unwrap_or(0xFF)
    }

    pub fn species(&self, name: &str) -> u16 {
        self.sp.get(name).copied().unwrap_or(0xFFFF)
    }
}

#[derive(Clone, Debug, Default)]
pub struct RomData {
    pub version: Option<Version>,
    /// Indexed by move id; index 0 is MOVE_NONE.
    pub moves: Vec<MoveData>,
    /// Indexed by species id.
    pub species_names: Vec<String>,
    /// Indexed by personal-data index (species, then alternate forms).
    pub species: Vec<SpeciesInfo>,
    /// Indexed by item id.
    pub items: Vec<ItemData>,
    pub type_names: Vec<String>,
    pub ability_names: Vec<String>,
    pub trainer_classes: Vec<String>,
    /// Indexed by trainer id.
    pub trainers: Vec<TrainerData>,
    /// In table order, the 0xFE marker row included.
    pub matchups: Vec<Matchup>,
    /// `sStatStageBoosts`: (numerator, denominator) for stages 0..=12 (6 is neutral).
    pub stat_stage_ratios: Vec<(u8, u8)>,
    /// One in N per crit stage.
    pub crit_rates: Vec<u8>,
    /// (hold effect, type) of the type-boosting items and plates, in the order the game checks.
    pub type_boosts: Vec<(u8, u8)>,
    /// Moves Iron Fist boosts.
    pub punching_moves: Vec<u16>,
    /// Experience by growth rate and level.
    pub exp_tables: Vec<Vec<u32>>,
    /// Level-up moves (level, move) by personal-data index. Empty if the file cannot be read.
    pub learnsets: Vec<Vec<(u8, u16)>>,
    /// Gender of each trainer class (0 male, 1 female, 2 both).
    pub trainer_class_genders: Vec<u8>,
    pub effects: Effects,
    pub known: Known,
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// Normalize a name for lookup: letters and digits only, uppercase.
pub fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_uppercase())
        .map(|c| if c == 'É' { 'E' } else { c })
        .collect()
}

/// The ARM9 binary and the battle overlay, decompressed, for reading tables by symbol.
pub struct Code {
    arm9_base: u32,
    arm9: Vec<u8>,
    overlay_id: u16,
    overlay_base: u32,
    overlay: Vec<u8>,
}

impl Code {
    pub fn load(rom: &NdsRom, overlay: u32) -> Result<Code> {
        let arm9 = rom.arm9()?;
        let (ovl, data) = rom.overlay(overlay)?;
        Ok(Code { arm9_base: rom.arm9_ram_address(), arm9, overlay_id: overlay as u16, overlay_base: ovl.ram_address, overlay: data })
    }

    /// The bytes of a symbol (in the ARM9 binary or the battle overlay).
    pub fn bytes(&self, sym: Sym) -> Result<&[u8]> {
        let (base, data) = match sym.overlay {
            None => (self.arm9_base, &self.arm9),
            Some(o) if o == self.overlay_id => (self.overlay_base, &self.overlay),
            Some(o) => bail!("a table is in overlay {o}, which is not loaded here"),
        };
        let off = sym.start().checked_sub(base).ok_or_else(|| anyhow!("a table lies before its binary"))? as usize;
        data.get(off..off + sym.size as usize).ok_or_else(|| anyhow!("a table lies outside its binary"))
    }

    /// The battle overlay as it sits in RAM.
    pub fn battle_overlay(&self) -> (u32, &[u8]) {
        (self.overlay_base, &self.overlay)
    }
}

impl RomData {
    pub fn load(rom_bytes: &[u8], syms: &Syms) -> Result<RomData> {
        let rom = NdsRom::parse(rom_bytes)?;
        let version = Version::of_code(&rom.game_code()).ok_or_else(|| anyhow!("{} is not a Generation 4 game the simulator knows", rom.game_code()))?;
        let l = if version.hgss() { &HGSS } else { &PLATINUM };
        let code = Code::load(&rom, version.battle_overlay()).context("loading the ARM9 binary and the battle overlay")?;
        let file = |p: &str| rom.file(p).with_context(|| format!("reading {p}"));

        let msgs = narc(file(l.msg)?)?;
        let bank = |i: usize| -> Result<Vec<String>> {
            msg::bank_text(msgs.get(i).ok_or_else(|| anyhow!("the ROM has no message bank {i}"))?)
        };
        let move_names = bank(l.bank_moves)?;
        let species_names = bank(l.bank_species)?;
        let item_names = bank(l.bank_items)?;
        let type_names = bank(l.bank_types)?;
        let ability_names = bank(l.bank_abilities)?;
        let trainer_classes = bank(l.bank_trainer_classes)?;
        let trainer_names = bank(l.bank_trainer_names)?;

        let move_records = narc(file(l.moves)?)?;
        let moves = move_records
            .iter()
            .enumerate()
            .filter(|(_, m)| m.len() >= 12)
            .map(|(i, m)| MoveData {
                id: i as u16,
                name: move_names.get(i).cloned().unwrap_or_default(),
                effect: le16(m, 0),
                class: m[2],
                power: m[3],
                kind: m[4],
                accuracy: m[5],
                pp: m[6],
                effect_chance: m[7],
                range: le16(m, 8),
                priority: m[10] as i8,
                flags: m[11],
            })
            .collect();

        let species = narc(file(l.personal)?)?
            .iter()
            .map(|b| {
                if b.len() < 0x18 {
                    return SpeciesInfo::default();
                }
                SpeciesInfo {
                    stats: [b[0], b[1], b[2], b[3], b[4], b[5]],
                    types: [b[6], b[7]],
                    catch_rate: b[8],
                    exp_yield: b[9],
                    gender_ratio: b[0x10],
                    friendship: b[0x12],
                    growth_rate: b[0x13],
                    abilities: [b[0x16], b[0x17]],
                }
            })
            .collect();

        let exp_tables = narc(file(l.growth)?)?
            .iter()
            .map(|t| t.chunks_exact(4).map(|v| le32(v, 0)).collect())
            .collect();
        // `(level << 9) | move` per entry, ending in 0xFFFF.
        let learnsets = file(l.learnsets)
            .ok()
            .and_then(|f| narc(f).ok().map(|files| files.iter().map(|t| t.chunks_exact(2).map(|v| le16(v, 0)).take_while(|&e| e != 0xFFFF).map(|e| ((e >> 9) as u8, e & 0x1FF)).collect()).collect()))
            .unwrap_or_default();

        // Item id -> data record, through the ARM9's table ({data, icon, palette, GBA id} per item).
        let item_table = if version.hgss() { syms.require("sItemNarcIds")? } else { syms.require("sItemArchiveIDs")? };
        let item_records = narc(file(l.items)?)?;
        let items = code
            .bytes(item_table)?
            .chunks_exact(8)
            .enumerate()
            .map(|(id, e)| {
                let rec = item_records.get(le16(e, 0) as usize).copied().unwrap_or(&[]);
                let get = |i: usize| rec.get(i).copied().unwrap_or(0);
                ItemData {
                    id: id as u16,
                    name: item_names.get(id).cloned().unwrap_or_default(),
                    hold_effect: get(2),
                    hold_effect_param: get(3),
                    fling_power: get(6),
                    natural_gift_power: get(7),
                    natural_gift_type: get(8) & 0x1F,
                }
            })
            .collect();

        let chart_sym = if version.hgss() { syms.require("sTypeEffectiveness")? } else { syms.require("sTypeMatchupMultipliers")? };
        let matchups = code
            .bytes(chart_sym)?
            .chunks_exact(3)
            .map(|r| Matchup { attacker: r[0], defender: r[1], tenths: r[2] })
            .take_while(|m| m.attacker != 0xFF)
            .collect();

        let crit_sym = if version.hgss() { syms.require("sCritChance")? } else { syms.require("sCriticalStageRates")? };
        let crit_rates = code.bytes(crit_sym)?.to_vec();
        let punching_moves = code.bytes(syms.require("sPunchingMoves")?)?.chunks_exact(2).map(|p| le16(p, 0)).collect();
        // HeartGold/SoulSilver leave these two unnamed; they are the same constants.
        let (stat_stage_ratios, type_boosts) = match (syms.get("sStatStageBoosts"), syms.get("sTypeBoostingItems")) {
            (Some(s), Some(t)) => (
                code.bytes(s)?.chunks_exact(2).map(|p| (p[0], p[1])).collect(),
                code.bytes(t)?.chunks_exact(2).map(|p| (p[0], p[1])).collect(),
            ),
            _ => (STAT_STAGE_RATIOS.to_vec(), Vec::new()),
        };
        let genders_sym = if version.hgss() { syms.require("sTrainerGenders")? } else { syms.require("sTrainerClassGender")? };
        let trainer_class_genders = code.bytes(genders_sym)?.to_vec();

        let trainers = read_trainers(narc(file(l.trdata)?)?, narc(file(l.trpoke)?)?, &trainer_names, version)?;

        let mut data = RomData {
            version: Some(version),
            moves,
            species_names,
            species,
            items,
            type_names,
            ability_names,
            trainer_classes,
            trainers,
            matchups,
            stat_stage_ratios,
            crit_rates,
            type_boosts,
            punching_moves,
            exp_tables,
            learnsets,
            trainer_class_genders,
            effects: Effects::default(),
            known: Known::default(),
        };
        data.sanity_check()?;
        data.effects = data.resolve_effects()?;
        data.known = data.resolve_known();
        Ok(data)
    }

    /// Catch a symbol list that does not belong to the ROM: known names and numbers must read
    /// where the tables say.
    fn sanity_check(&self) -> Result<()> {
        let expect = |what: &str, got: &str, want: &str| -> Result<()> {
            if normalize(got) != normalize(want) {
                bail!("the ROM's tables do not read as expected: {what} reads as `{}`, expected `{want}`", clip(got));
            }
            Ok(())
        };
        expect("move 1", self.move_name(1), "POUND")?;
        expect("species 1", self.species_name(1), "BULBASAUR")?;
        expect("item 1", self.item_name(1), "MASTER BALL")?;
        expect("type 0", self.type_names.first().map(|s| s.as_str()).unwrap_or(""), "NORMAL")?;
        if self.species.get(1).map(|s| s.stats) != Some([45, 49, 49, 45, 65, 65]) {
            bail!("the ROM's tables do not read as expected: Bulbasaur's base stats are wrong");
        }
        if self.moves.get(1).map(|m| (m.power, m.accuracy, m.pp)) != Some((40, 100, 35)) {
            bail!("the ROM's tables do not read as expected: Pound's data is wrong");
        }
        if self.matchups.len() < 100 || self.crit_rates.first() != Some(&16) {
            bail!("the type chart or the critical hit table does not match the symbol list");
        }
        Ok(())
    }

    fn move_id(&self, name: &str) -> Result<u16> {
        self.find_move(name).map(|m| m.id).ok_or_else(|| anyhow!("the ROM has no move {name}"))
    }

    pub fn effect_of(&self, name: &str) -> Result<u16> {
        Ok(self.moves[self.move_id(name)? as usize].effect)
    }

    fn resolve_effects(&self) -> Result<Effects> {
        let e = |n: &str| self.effect_of(n);
        let mut raises = Vec::new();
        for (m, stat) in [
            ("SWORDS DANCE", 0),
            ("MEDITATE", 0),
            ("HARDEN", 1),
            ("IRON DEFENSE", 1),
            ("AGILITY", 2),
            ("ROCK POLISH", 2),
            ("GROWTH", 3),
            ("TAIL GLOW", 3),
            ("NASTY PLOT", 3),
            ("AMNESIA", 4),
            ("DOUBLE TEAM", 6),
            ("MINIMIZE", 6),
            ("DEFENSE CURL", 1),
            ("BELLY DRUM", 0),
            ("CURSE", 0),
            ("BULK UP", 0),
            ("CALM MIND", 3),
            ("DRAGON DANCE", 0),
            ("COSMIC POWER", 1),
            ("CHARGE", 4),
            ("ACUPRESSURE", 0),
        ] {
            if let Ok(eff) = e(m)
                && !raises.iter().any(|&(x, _)| x == eff)
            {
                raises.push((eff, stat));
            }
        }
        let mut lowers = Vec::new();
        for (m, stat) in [
            ("GROWL", 0),
            ("CHARM", 0),
            ("AURORA BEAM", 0),
            ("TICKLE", 0),
            ("LEER", 1),
            ("SCREECH", 1),
            ("CRUNCH", 1),
            ("STRING SHOT", 2),
            ("SCARY FACE", 2),
            ("ICY WIND", 2),
            ("MIST BALL", 3),
            ("CAPTIVATE", 3),
            ("FAKE TEARS", 4),
            ("PSYCHIC", 4),
            ("SEED FLARE", 4),
            ("SAND-ATTACK", 5),
            ("MUD-SLAP", 5),
            ("SWEET SCENT", 6),
        ] {
            if let Ok(eff) = e(m)
                && !lowers.iter().any(|&(x, _)| x == eff)
            {
                lowers.push((eff, stat));
            }
        }
        let all = |names: &[&str]| -> Vec<u16> {
            let mut v: Vec<u16> = names.iter().filter_map(|n| e(n).ok()).collect();
            v.sort();
            v.dedup();
            v
        };
        Ok(Effects {
            hit: e("POUND")?,
            raises,
            lowers,
            halve_defense: e("EXPLOSION")?,
            remove_screens: e("BRICK BREAK")?,
            false_swipe: e("FALSE SWIPE")?,
            return_: e("RETURN")?,
            frustration: e("FRUSTRATION")?,
            flail: e("FLAIL")?,
            hidden_power: e("HIDDEN POWER")?,
            eruption: e("ERUPTION")?,
            wring_out: e("WRING OUT")?,
            gyro_ball: e("GYRO BALL")?,
            low_kick: e("LOW KICK")?,
            punishment: e("PUNISHMENT")?,
            trump_card: e("TRUMP CARD")?,
            brine: e("BRINE")?,
            facade: e("FACADE")?,
            weather_ball: e("WEATHER BALL")?,
            rollout: e("ROLLOUT")?,
            fury_cutter: e("FURY CUTTER")?,
            natural_gift: e("NATURAL GIFT")?,
            fling: e("FLING")?,
            smelling_salt: e("SMELLINGSALT")?,
            wake_up_slap: e("WAKE-UP SLAP")?,
            hit_flying: all(&["GUST", "TWISTER"]),
            hit_digging: e("EARTHQUAKE")?,
            hit_diving: e("SURF")?,
            hit_minimized: e("STOMP")?,
            payback: e("PAYBACK")?,
            revenge: e("REVENGE")?,
            assurance: e("ASSURANCE")?,
            pursuit: e("PURSUIT")?,
            magnitude: e("MAGNITUDE")?,
            present: e("PRESENT")?,
            psywave: e("PSYWAVE")?,
            spit_up: e("SPIT UP")?,
            dragon_rage: e("DRAGON RAGE")?,
            sonicboom: e("SONICBOOM")?,
            level_damage: e("SEISMIC TOSS")?,
            super_fang: e("SUPER FANG")?,
            endeavor: e("ENDEAVOR")?,
            counter: e("COUNTER")?,
            mirror_coat: e("MIRROR COAT")?,
            metal_burst: e("METAL BURST")?,
            bide: e("BIDE")?,
            future_sight: all(&["FUTURE SIGHT", "DOOM DESIRE"]),
            beat_up: e("BEAT UP")?,
            ohko: e("HORN DRILL")?,
            multi_hit: e("FURY ATTACK")?,
            double_hit: all(&["DOUBLE KICK", "TWINEEDLE"]),
            triple_kick: e("TRIPLE KICK")?,
            solar_beam: e("SOLARBEAM")?,
            high_crit: all(&["SLASH", "RAZOR WIND", "SKY ATTACK", "BLAZE KICK", "POISON TAIL", "CROSS POISON"]),
            reckless: all(&["JUMP KICK", "TAKE DOWN", "DOUBLE-EDGE", "BRAVE BIRD", "FLARE BLITZ", "VOLT TACKLE", "HEAD SMASH"]),
        })
    }

    fn resolve_known(&self) -> Known {
        let mut k = Known::default();
        for a in [
            "NORMALIZE", "TECHNICIAN", "HUGE POWER", "PURE POWER", "SLOW START", "THICK FAT", "HUSTLE", "GUTS",
            "MARVEL SCALE", "PLUS", "MINUS", "OVERGROW", "BLAZE", "TORRENT", "SWARM", "HEATPROOF", "DRY SKIN",
            "SIMPLE", "UNAWARE", "RIVALRY", "IRON FIST", "SOLAR POWER", "FLOWER GIFT", "MOLD BREAKER",
            "CLOUD NINE", "AIR LOCK", "ADAPTABILITY", "LEVITATE", "WONDER GUARD", "FILTER", "SOLID ROCK",
            "TINTED LENS", "SCRAPPY", "SNIPER", "SUPER LUCK", "BATTLE ARMOR", "SHELL ARMOR", "STURDY",
            "NO GUARD", "KLUTZ", "RECKLESS", "FLASH FIRE", "SKILL LINK", "SWIFT SWIM", "CHLOROPHYLL", "QUICK FEET",
            "UNBURDEN", "STALL", "GLUTTONY",
        ] {
            if let Some(id) = self.find_ability(a) {
                k.ab.insert(a, id);
            }
        }
        for i in [
            "CHOICE BAND", "CHOICE SPECS", "CHOICE SCARF", "SOUL DEW", "DEEPSEATOOTH", "DEEPSEASCALE", "LIGHT BALL",
            "METAL POWDER", "THICK CLUB", "ADAMANT ORB", "LUSTROUS ORB", "GRISEOUS ORB", "MUSCLE BAND",
            "WISE GLASSES", "LIFE ORB", "METRONOME", "EXPERT BELT", "IRON BALL", "SCOPE LENS", "LUCKY PUNCH",
            "STICK", "MACHO BRACE", "POWER WEIGHT", "POWER BRACER", "POWER BELT", "POWER LENS", "POWER BAND",
            "POWER ANKLET", "QUICK POWDER", "LAGGING TAIL", "CUSTAP BERRY",
        ] {
            if let Some(it) = self.find_item(i) {
                k.he.insert(i, it.hold_effect);
            }
        }
        for sp in ["LATIOS", "LATIAS", "CLAMPERL", "PIKACHU", "DITTO", "CUBONE", "MAROWAK", "DIALGA", "PALKIA", "GIRATINA", "CHANSEY", "FARFETCHD"] {
            if let Some(id) = self.find_species(sp) {
                k.sp.insert(sp, id);
            }
        }
        k.struggle = self.find_move("STRUGGLE").map(|m| m.id).unwrap_or(0);
        k.solar_beam = self.find_move("SOLARBEAM").map(|m| m.id).unwrap_or(0);
        k
    }

    pub fn move_name(&self, id: u16) -> &str {
        self.moves.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn species_name(&self, id: u16) -> &str {
        self.species_names.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn item_name(&self, id: u16) -> &str {
        if id == 0 {
            return "no item";
        }
        self.items.get(id as usize).map(|m| m.name.as_str()).unwrap_or("???")
    }

    pub fn ability_name(&self, id: u8) -> &str {
        self.ability_names.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn trainer_class_name(&self, id: u8) -> &str {
        self.trainer_classes.get(id as usize).map(|m| m.as_str()).unwrap_or("???")
    }

    pub fn find_move(&self, name: &str) -> Option<&MoveData> {
        let n = normalize(name);
        self.moves.iter().skip(1).find(|m| normalize(&m.name) == n)
    }

    pub fn find_species(&self, name: &str) -> Option<u16> {
        let n = normalize(name);
        self.species_names.iter().enumerate().skip(1).find(|(_, s)| normalize(s) == n).map(|(i, _)| i as u16)
    }

    pub fn find_item(&self, name: &str) -> Option<&ItemData> {
        let n = normalize(name);
        self.items.iter().skip(1).find(|i| normalize(&i.name) == n)
    }

    pub fn find_ability(&self, name: &str) -> Option<u8> {
        let n = normalize(name);
        self.ability_names.iter().position(|a| normalize(a) == n).map(|i| i as u8)
    }

    /// Trainers by their own name (`ROARK`), class name, or number.
    pub fn find_trainers(&self, name: &str) -> Vec<&TrainerData> {
        if let Ok(id) = name.trim().parse::<u16>() {
            return self.trainers.iter().filter(|t| t.id == id).collect();
        }
        let n = normalize(name);
        let by_name: Vec<&TrainerData> = self.trainers.iter().filter(|t| !t.party.is_empty() && normalize(&t.name) == n).collect();
        if !by_name.is_empty() {
            return by_name;
        }
        self.trainers.iter().filter(|t| !t.party.is_empty() && normalize(self.trainer_class_name(t.class)) == n).collect()
    }

    /// The personal-data entry of a species in a form (`Pokemon_GetFormNarcIndex`): alternate forms
    /// of Deoxys, Wormadam, Giratina, Shaymin and Rotom have entries after the species.
    pub fn species_info(&self, species: u16, form: u8) -> Option<&SpeciesInfo> {
        self.species.get(self.personal_index(species, form)).or_else(|| self.species.get(species as usize))
    }

    /// The level-up moves of a species (in a form): (level, move).
    pub fn learnset(&self, species: u16, form: u8) -> &[(u8, u16)] {
        self.learnsets.get(self.personal_index(species, form)).or_else(|| self.learnsets.get(species as usize)).map_or(&[], |l| l.as_slice())
    }

    /// The personal-data index of a species in a form (alternate forms come after the species).
    fn personal_index(&self, species: u16, form: u8) -> usize {
        let base = |name: &str| self.find_species(name).unwrap_or(u16::MAX);
        match form {
            0 => species as usize,
            f if species == base("DEOXYS") && f <= 3 => 495 + f as usize,
            f if species == base("WORMADAM") && f <= 2 => 498 + f as usize,
            1 if species == base("GIRATINA") => 501,
            1 if species == base("SHAYMIN") => 502,
            f if species == base("ROTOM") && f <= 5 => 502 + f as usize,
            _ => species as usize,
        }
    }

    pub fn hold_effect(&self, item: u16) -> (u8, u8) {
        self.items.get(item as usize).map(|i| (i.hold_effect, i.hold_effect_param)).unwrap_or((0, 0))
    }

    pub fn exp_at_level(&self, growth_rate: u8, level: u8) -> u32 {
        self.exp_tables.get(growth_rate as usize).and_then(|t| t.get(level as usize)).copied().unwrap_or(0)
    }
}

/// `sStatStageBoosts`, for builds whose symbol list does not name it.
pub const STAT_STAGE_RATIOS: [(u8, u8); 13] =
    [(10, 40), (10, 35), (10, 30), (10, 25), (10, 20), (10, 15), (10, 10), (15, 10), (20, 10), (25, 10), (30, 10), (35, 10), (40, 10)];

fn read_trainers(headers: Vec<&[u8]>, parties: Vec<&[u8]>, names: &[String], version: Version) -> Result<Vec<TrainerData>> {
    let mut out = Vec::with_capacity(headers.len());
    for (i, h) in headers.iter().enumerate() {
        if h.len() < 0x14 {
            out.push(TrainerData { id: i as u16, class: 0, name: String::new(), double: false, ai_mask: 0, items: [0; 4], party: vec![] });
            continue;
        }
        let kind = h[0];
        let size = h[3] as usize;
        let stride = match kind & 3 {
            0 => 8,
            1 => 16,
            2 => 10,
            _ => 18,
        };
        let p = parties.get(i).copied().unwrap_or(&[]);
        let mut party = Vec::new();
        for k in 0..size.min(6) {
            let Some(m) = p.get(k * stride..(k + 1) * stride) else { break };
            let (item, moves_at) = match kind & 3 {
                0 => (0, None),
                1 => (0, Some(6)),
                2 => (le16(m, 6), None),
                _ => (le16(m, 6), Some(8)),
            };
            let mut moves = [0u16; 4];
            if let Some(at) = moves_at {
                for (j, mv) in moves.iter_mut().enumerate() {
                    *mv = le16(m, at + j * 2);
                }
            }
            let species = le16(m, 4);
            party.push(TrainerMon {
                iv_scale: m[0],
                gender_ability: if version.hgss() { m[1] } else { 0 },
                level: le16(m, 2) as u8,
                species: species & 0x3FF,
                form: (species >> 10) as u8,
                item,
                moves,
            });
        }
        out.push(TrainerData {
            id: i as u16,
            class: h[1],
            name: names.get(i).cloned().unwrap_or_default(),
            double: le32(h, 0x10) & 2 != 0,
            ai_mask: le32(h, 0x0C),
            items: [le16(h, 4), le16(h, 6), le16(h, 8), le16(h, 10)],
            party,
        });
    }
    Ok(out)
}

/// A name read from the wrong place can be any length of other text: the start of it.
fn clip(s: &str) -> String {
    if s.chars().count() <= 40 { s.to_string() } else { format!("{}…", s.chars().take(40).collect::<String>()) }
}

