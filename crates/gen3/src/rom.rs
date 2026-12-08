//! Data tables read straight out of the ROM under test, found through its symbol list, so names,
//! move data, base stats, items, abilities and the type chart always match the build simulated.
//! Table lengths come from the symbol sizes. Ids the battle engine compares against (move effects,
//! abilities, hold effects, species) are resolved by name from these tables rather than hard-coded.

use crate::charmap::decode;
use crate::syms::{Sym, Syms};
use anyhow::{Result, anyhow, bail};

pub const MOVE_NAME_LENGTH: usize = 13;
pub const MON_NAME_LENGTH: usize = 11;
pub const TYPE_NAME_LENGTH: usize = 7;
pub const ABILITY_NAME_LENGTH: usize = 13;
pub const TRAINER_CLASS_NAME_LENGTH: usize = 13;
pub const ITEM_SIZE: usize = 44;
pub const TRAINER_SIZE: usize = 40;

/// `TYPE_MYSTERY`: types below it are physical, above it special.
pub const TYPE_MYSTERY: u8 = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveData {
    pub id: u16,
    pub name: String,
    pub effect: u8,
    pub power: u8,
    pub kind: u8,
    pub accuracy: u8,
    pub pp: u8,
    pub effect_chance: u8,
    pub target: u8,
    pub priority: i8,
    pub flags: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemData {
    pub id: u16,
    pub name: String,
    pub hold_effect: u8,
    pub hold_effect_param: u8,
}

/// One row of the type chart: attacking type, defending type, multiplier in tenths.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Matchup {
    pub attacker: u8,
    pub defender: u8,
    pub tenths: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainerMon {
    pub level: u8,
    pub species: u16,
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
    pub party: Vec<TrainerMon>,
}

/// Move effects the damage calculator and the backend look at, resolved from moves that have them.
#[derive(Clone, Debug, Default)]
pub struct Effects {
    pub hit: u8,
    pub explosion: u8,
    pub high_critical: u8,
    pub sky_attack: u8,
    pub blaze_kick: u8,
    pub poison_tail: u8,
    pub multi_hit: u8,
    pub double_hit: u8,
    pub twineedle: u8,
    pub ohko: u8,
    pub super_fang: u8,
    pub dragon_rage: u8,
    pub sonicboom: u8,
    pub level_damage: u8,
    pub return_: u8,
    pub frustration: u8,
    pub hidden_power: u8,
    pub flail: u8,
    pub eruption: u8,
    pub weather_ball: u8,
    pub facade: u8,
    pub smellingsalt: u8,
    pub flinch_minimize_hit: u8,
    pub gust: u8,
    pub twister: u8,
    pub earthquake: u8,
    pub magnitude: u8,
    pub trap: u8,
    pub psywave: u8,
    pub counter: u8,
    pub mirror_coat: u8,
    pub bide: u8,
    pub triple_kick: u8,
    pub rollout: u8,
    pub fury_cutter: u8,
    pub present: u8,
    pub spit_up: u8,
    pub future_sight: u8,
    pub beat_up: u8,
    pub low_kick: u8,
    pub revenge: u8,
    pub endeavor: u8,
    pub false_swipe: u8,
    pub solar_beam: u8,
    pub brick_break: u8,
    pub dream_eater: u8,
    /// Stat-raising effects: (effect, stat index 0-6 as in the strategy: atk def spe spa spd acc eva).
    pub raises: Vec<(u8, usize)>,
    /// Effects that lower a stat of the target, always or by chance: (effect, stat index as in `raises`).
    pub lowers: Vec<(u8, usize)>,
}

/// Abilities, species, items and moves the battle engine checks by id.
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub huge_power: u8,
    pub pure_power: u8,
    pub hustle: u8,
    pub plus: u8,
    pub minus: u8,
    pub guts: u8,
    pub marvel_scale: u8,
    pub thick_fat: u8,
    pub overgrow: u8,
    pub blaze: u8,
    pub torrent: u8,
    pub swarm: u8,
    pub levitate: u8,
    pub wonder_guard: u8,
    pub cloud_nine: u8,
    pub air_lock: u8,
    pub sturdy: u8,
    pub battle_armor: u8,
    pub shell_armor: u8,
    pub flash_fire: u8,
    pub swift_swim: u8,
    pub chlorophyll: u8,
    pub latias: u16,
    pub latios: u16,
    pub clamperl: u16,
    pub pikachu: u16,
    pub ditto: u16,
    pub cubone: u16,
    pub marowak: u16,
    pub chansey: u16,
    pub farfetchd: u16,
    pub enigma_berry: u16,
    pub he_choice_band: u8,
    pub he_soul_dew: u8,
    pub he_deep_sea_tooth: u8,
    pub he_deep_sea_scale: u8,
    pub he_light_ball: u8,
    pub he_metal_powder: u8,
    pub he_thick_club: u8,
    pub he_scope_lens: u8,
    pub he_lucky_punch: u8,
    pub he_stick: u8,
    pub he_macho_brace: u8,
    pub struggle: u16,
    pub solar_beam: u16,
    pub surf: u16,
    pub whirlpool: u16,
}

#[derive(Clone, Debug, Default)]
pub struct RomData {
    /// Indexed by move id; index 0 is MOVE_NONE.
    pub moves: Vec<MoveData>,
    /// Indexed by species id ("?" for unused slots).
    pub species_names: Vec<String>,
    pub species: Vec<SpeciesInfo>,
    /// Indexed by item id.
    pub items: Vec<ItemData>,
    pub type_names: Vec<String>,
    pub ability_names: Vec<String>,
    pub trainer_classes: Vec<String>,
    /// Indexed by trainer id.
    pub trainers: Vec<TrainerData>,
    /// In ROM order; entries after `foresight_index` are skipped against an identified target.
    pub matchups: Vec<Matchup>,
    pub foresight_index: usize,
    /// `gStatStageRatios`: (numerator, denominator) for stages 0..=12 (6 is neutral).
    pub stat_stage_ratios: Vec<(u8, u8)>,
    /// `sCriticalHitChance`: one in N per crit stage.
    pub crit_chances: Vec<u16>,
    /// `gExperienceTables[growth rate][level]`.
    pub exp_tables: Vec<Vec<u32>>,
    /// `gLevelUpLearnsets`: (level, move) by species id. Empty where the symbols do not have it.
    pub learnsets: Vec<Vec<(u8, u16)>>,
    /// `sHoldEffectToType`: (hold effect, type) of the type-boosting items.
    pub type_boosts: Vec<(u8, u8)>,
    /// `sFlailHpScaleToPowerTable`: (HP scale threshold, power) pairs.
    pub flail_table: Vec<(u8, u8)>,
    /// `sWeightToDamageTable`: (weight below which, power) pairs, for Low Kick.
    pub weight_table: Vec<(u16, u16)>,
    /// Pokédex weight (hectograms) by species id, for Low Kick.
    pub weights: Vec<u16>,
    pub effects: Effects,
    pub known: Known,
}

/// `gLevelUpLearnsets`: a pointer per species to its `(level << 9) | move` list, ending in 0xFFFF.
fn read_learnsets(rom: &[u8], syms: &Syms) -> Vec<Vec<(u8, u16)>> {
    let Some(table) = syms.get("gLevelUpLearnsets").and_then(|t| bytes(rom, t).ok()) else { return Vec::new() };
    table
        .chunks_exact(4)
        .map(|p| {
            let off = (le32(p, 0) & 0x01FF_FFFF) as usize;
            let mut out = Vec::new();
            while let Some(e) = rom.get(off + out.len() * 2..off + out.len() * 2 + 2).map(|b| le16(b, 0)) {
                if e == 0xFFFF || out.len() >= 64 {
                    break;
                }
                out.push(((e >> 9) as u8, e & 0x1FF));
            }
            out
        })
        .collect()
}

fn bytes(rom: &[u8], sym: Sym) -> Result<&[u8]> {
    let off = sym.rom_offset();
    rom.get(off..off + sym.size as usize).ok_or_else(|| anyhow!("a table lies outside the ROM"))
}

fn names(rom: &[u8], sym: Sym, len: usize) -> Result<Vec<String>> {
    Ok(bytes(rom, sym)?.chunks_exact(len).map(decode).collect())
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

impl RomData {
    pub fn load(rom: &[u8], syms: &Syms) -> Result<RomData> {
        let move_names = names(rom, syms.require("gMoveNames")?, MOVE_NAME_LENGTH)?;
        let move_sym = syms.require("gBattleMoves")?;
        let stride = move_sym.size as usize / move_names.len();
        if stride < 9 {
            bail!("gBattleMoves is smaller than the move names say");
        }
        let moves = bytes(rom, move_sym)?
            .chunks_exact(stride)
            .zip(&move_names)
            .enumerate()
            .map(|(i, (m, name))| MoveData {
                id: i as u16,
                name: name.clone(),
                effect: m[0],
                power: m[1],
                kind: m[2],
                accuracy: m[3],
                pp: m[4],
                effect_chance: m[5],
                target: m[6],
                priority: m[7] as i8,
                flags: m[8],
            })
            .collect();

        let species_names = names(rom, syms.require("gSpeciesNames")?, MON_NAME_LENGTH)?;
        let info_sym = syms.require("gSpeciesInfo").or_else(|_| syms.require("gBaseStats"))?;
        let stride = info_sym.size as usize / species_names.len();
        let species = bytes(rom, info_sym)?
            .chunks_exact(stride)
            .map(|b| SpeciesInfo {
                stats: [b[0], b[1], b[2], b[3], b[4], b[5]],
                types: [b[6], b[7]],
                catch_rate: b[8],
                exp_yield: b[9],
                gender_ratio: b[0x10],
                friendship: b[0x12],
                growth_rate: b[0x13],
                abilities: [b[0x16], b[0x17]],
            })
            .collect();

        let items = bytes(rom, syms.require("gItems")?)?
            .chunks_exact(ITEM_SIZE)
            .map(|b| ItemData { id: le16(b, 14), name: decode(&b[..14]), hold_effect: b[18], hold_effect_param: b[19] })
            .collect();

        let type_names = names(rom, syms.require("gTypeNames")?, TYPE_NAME_LENGTH)?;
        let ability_names = names(rom, syms.require("gAbilityNames")?, ABILITY_NAME_LENGTH)?;
        let trainer_classes = names(rom, syms.require("gTrainerClassNames")?, TRAINER_CLASS_NAME_LENGTH)?;

        let mut matchups = Vec::new();
        let mut foresight_index = usize::MAX;
        let mut t = &rom[syms.require("gTypeEffectiveness")?.rom_offset()..];
        loop {
            match t[0] {
                0xff => break,
                0xfe => {
                    foresight_index = matchups.len();
                    t = &t[3..];
                }
                a => {
                    matchups.push(Matchup { attacker: a, defender: t[1], tenths: t[2] });
                    t = &t[3..];
                }
            }
        }

        let stat_stage_ratios = bytes(rom, syms.require("gStatStageRatios")?)?.chunks_exact(2).map(|p| (p[0], p[1])).collect();
        let crit_chances = bytes(rom, syms.require_in("sCriticalHitChance", "battle_script_commands.o")?)?
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        let exp_tables = bytes(rom, syms.require("gExperienceTables")?)?
            .chunks_exact(101 * 4)
            .map(|t| t.chunks_exact(4).map(|v| u32::from_le_bytes([v[0], v[1], v[2], v[3]])).collect())
            .collect();
        let type_boosts = bytes(rom, syms.require_in("sHoldEffectToType", "pokemon.o")?)?.chunks_exact(2).map(|p| (p[0], p[1])).collect();
        let flail_table = bytes(rom, syms.require_in("sFlailHpScaleToPowerTable", "battle_script_commands.o")?)?
            .chunks_exact(2)
            .map(|p| (p[0], p[1]))
            .collect();

        let trainers = read_trainers(rom, syms)?;

        let weight_table = bytes(rom, syms.require_in("sWeightToDamageTable", "battle_script_commands.o")?)?
            .chunks_exact(4)
            .map(|p| (le16(p, 0), le16(p, 2)))
            .take_while(|&(w, _)| w != 0xffff)
            .collect();
        let weights = read_weights(rom, syms)?;
        let learnsets = read_learnsets(rom, syms);

        let mut data = RomData {
            moves,
            species_names,
            species,
            items,
            type_names,
            ability_names,
            trainer_classes,
            trainers,
            matchups,
            foresight_index,
            stat_stage_ratios,
            crit_chances,
            exp_tables,
            learnsets,
            type_boosts,
            flail_table,
            weight_table,
            weights,
            effects: Effects::default(),
            known: Known::default(),
        };
        data.sanity_check()?;
        data.effects = data.resolve_effects()?;
        data.known = data.resolve_known()?;
        Ok(data)
    }

    /// Catch a symbol list that does not belong to the ROM: known names must decode where the
    /// symbols say they are.
    fn sanity_check(&self) -> Result<()> {
        let expect = |what: &str, got: &str, want: &str| -> Result<()> {
            if got != want {
                bail!("the symbol list does not match the ROM: {what} reads as `{}`, expected `{want}`", clip(got));
            }
            Ok(())
        };
        expect("move 1", self.moves.get(1).map(|m| m.name.as_str()).unwrap_or(""), "POUND")?;
        expect("species 1", self.species_names.get(1).map(|s| s.as_str()).unwrap_or(""), "BULBASAUR")?;
        expect("item 1", self.items.get(1).map(|s| s.name.as_str()).unwrap_or(""), "MASTER BALL")?;
        expect("type 0", self.type_names.first().map(|s| s.as_str()).unwrap_or(""), "NORMAL")?;
        if self.species.get(1).map(|s| s.stats) != Some([45, 49, 49, 45, 65, 65]) {
            bail!("the symbol list does not match the ROM: Bulbasaur's base stats are wrong");
        }
        Ok(())
    }

    fn move_id(&self, name: &str) -> Result<u16> {
        self.find_move(name).map(|m| m.id).ok_or_else(|| anyhow!("the ROM has no move {name}"))
    }

    fn effect_of(&self, name: &str) -> Result<u8> {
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
            ("GROWTH", 3),
            ("TAIL GLOW", 3),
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
            ("IRON TAIL", 1),
            ("STRING SHOT", 2),
            ("SCARY FACE", 2),
            ("ICY WIND", 2),
            ("MIST BALL", 3),
            ("FAKE TEARS", 4),
            ("PSYCHIC", 4),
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
        Ok(Effects {
            hit: e("POUND")?,
            explosion: e("EXPLOSION")?,
            high_critical: e("SLASH")?,
            sky_attack: e("SKY ATTACK")?,
            blaze_kick: e("BLAZE KICK")?,
            poison_tail: e("POISON TAIL")?,
            multi_hit: e("FURY ATTACK")?,
            double_hit: e("DOUBLE KICK")?,
            twineedle: e("TWINEEDLE")?,
            ohko: e("HORN DRILL")?,
            super_fang: e("SUPER FANG")?,
            dragon_rage: e("DRAGON RAGE")?,
            sonicboom: e("SONIC BOOM")?,
            level_damage: e("SEISMIC TOSS")?,
            return_: e("RETURN")?,
            frustration: e("FRUSTRATION")?,
            hidden_power: e("HIDDEN POWER")?,
            flail: e("FLAIL")?,
            eruption: e("ERUPTION")?,
            weather_ball: e("WEATHER BALL")?,
            facade: e("FACADE")?,
            smellingsalt: e("SMELLINGSALT")?,
            flinch_minimize_hit: e("STOMP")?,
            gust: e("GUST")?,
            twister: e("TWISTER")?,
            earthquake: e("EARTHQUAKE")?,
            magnitude: e("MAGNITUDE")?,
            trap: e("WHIRLPOOL")?,
            psywave: e("PSYWAVE")?,
            counter: e("COUNTER")?,
            mirror_coat: e("MIRROR COAT")?,
            bide: e("BIDE")?,
            triple_kick: e("TRIPLE KICK")?,
            rollout: e("ROLLOUT")?,
            fury_cutter: e("FURY CUTTER")?,
            present: e("PRESENT")?,
            spit_up: e("SPIT UP")?,
            future_sight: e("FUTURE SIGHT")?,
            beat_up: e("BEAT UP")?,
            low_kick: e("LOW KICK")?,
            revenge: e("REVENGE")?,
            endeavor: e("ENDEAVOR")?,
            false_swipe: e("FALSE SWIPE")?,
            solar_beam: e("SOLARBEAM")?,
            brick_break: e("BRICK BREAK")?,
            dream_eater: e("DREAM EATER")?,
            raises,
            lowers,
        })
    }

    fn resolve_known(&self) -> Result<Known> {
        let ab = |n: &str| self.find_ability(n).ok_or_else(|| anyhow!("the ROM has no ability {n}"));
        let sp = |n: &str| self.find_species(n).ok_or_else(|| anyhow!("the ROM has no species {n}"));
        let it = |n: &str| self.find_item(n).map(|i| i.id).ok_or_else(|| anyhow!("the ROM has no item {n}"));
        let he = |n: &str| self.find_item(n).map(|i| i.hold_effect).ok_or_else(|| anyhow!("the ROM has no item {n}"));
        Ok(Known {
            huge_power: ab("HUGE POWER")?,
            pure_power: ab("PURE POWER")?,
            hustle: ab("HUSTLE")?,
            plus: ab("PLUS")?,
            minus: ab("MINUS")?,
            guts: ab("GUTS")?,
            marvel_scale: ab("MARVEL SCALE")?,
            thick_fat: ab("THICK FAT")?,
            overgrow: ab("OVERGROW")?,
            blaze: ab("BLAZE")?,
            torrent: ab("TORRENT")?,
            swarm: ab("SWARM")?,
            levitate: ab("LEVITATE")?,
            wonder_guard: ab("WONDER GUARD")?,
            cloud_nine: ab("CLOUD NINE")?,
            air_lock: ab("AIR LOCK")?,
            sturdy: ab("STURDY")?,
            battle_armor: ab("BATTLE ARMOR")?,
            shell_armor: ab("SHELL ARMOR")?,
            flash_fire: ab("FLASH FIRE")?,
            swift_swim: ab("SWIFT SWIM")?,
            chlorophyll: ab("CHLOROPHYLL")?,
            latias: sp("LATIAS")?,
            latios: sp("LATIOS")?,
            clamperl: sp("CLAMPERL")?,
            pikachu: sp("PIKACHU")?,
            ditto: sp("DITTO")?,
            cubone: sp("CUBONE")?,
            marowak: sp("MAROWAK")?,
            chansey: sp("CHANSEY")?,
            farfetchd: sp("FARFETCH'D")?,
            enigma_berry: it("ENIGMA BERRY")?,
            he_choice_band: he("CHOICE BAND")?,
            he_soul_dew: he("SOUL DEW")?,
            he_deep_sea_tooth: he("DEEPSEATOOTH")?,
            he_deep_sea_scale: he("DEEPSEASCALE")?,
            he_light_ball: he("LIGHT BALL")?,
            he_metal_powder: he("METAL POWDER")?,
            he_thick_club: he("THICK CLUB")?,
            he_scope_lens: he("SCOPE LENS")?,
            he_lucky_punch: he("LUCKY PUNCH")?,
            he_stick: he("STICK")?,
            he_macho_brace: he("MACHO BRACE")?,
            struggle: self.move_id("STRUGGLE")?,
            solar_beam: self.move_id("SOLARBEAM")?,
            surf: self.move_id("SURF")?,
            whirlpool: self.move_id("WHIRLPOOL")?,
        })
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
        self.species_names.iter().enumerate().skip(1).find(|(_, s)| *s != "?" && normalize(s) == n).map(|(i, _)| i as u16)
    }

    pub fn find_item(&self, name: &str) -> Option<&ItemData> {
        let n = normalize(name);
        self.items.iter().skip(1).find(|i| normalize(&i.name) == n)
    }

    pub fn find_ability(&self, name: &str) -> Option<u8> {
        let n = normalize(name);
        self.ability_names.iter().position(|a| normalize(a) == n).map(|i| i as u8)
    }

    /// Trainers by their own name (`ROXANNE`), class name, or `ID` with a number.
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

    pub fn hold_effect(&self, item: u16) -> (u8, u8) {
        self.items.get(item as usize).map(|i| (i.hold_effect, i.hold_effect_param)).unwrap_or((0, 0))
    }

    /// Type-chart entries (tenths, in ROM order) of `kind` against a defender's two types, as
    /// `Cmd_typecalc` applies them: type 2 only when it differs from type 1, and the entries after
    /// the Foresight marker skipped against an identified target.
    pub fn effectiveness_entries(&self, kind: u8, types: [u8; 2], identified: bool) -> Vec<u8> {
        let mut out = Vec::new();
        for (i, m) in self.matchups.iter().enumerate() {
            if identified && i >= self.foresight_index {
                break;
            }
            if m.attacker != kind {
                continue;
            }
            if m.defender == types[0] {
                out.push(m.tenths);
            }
            if m.defender == types[1] && types[0] != types[1] {
                out.push(m.tenths);
            }
        }
        out
    }

    /// Experience for `level` under a growth rate.
    pub fn exp_at_level(&self, growth_rate: u8, level: u8) -> u32 {
        self.exp_tables.get(growth_rate as usize).and_then(|t| t.get(level as usize)).copied().unwrap_or(0)
    }
}

/// Weight by species id: `gPokedexEntries[SpeciesToNationalPokedexNum(species)].weight`. The entry
/// struct is 0x20 bytes in Emerald and 0x24 in FireRed (an extra pointer); the weight is at 0x0E
/// in both.
fn read_weights(rom: &[u8], syms: &Syms) -> Result<Vec<u16>> {
    let to_dex: Vec<u16> =
        bytes(rom, syms.require_in("sSpeciesToNationalPokedexNum", "pokemon.o")?)?.chunks_exact(2).map(|p| le16(p, 0)).collect();
    let entries = syms.require("gPokedexEntries")?;
    let table = bytes(rom, entries)?;
    // (The species table also maps unused species slots past the end of the Pokédex; those never
    // battle.)
    let fits: Vec<usize> = [0x20usize, 0x24].into_iter().filter(|&s| table.len() % s == 0).collect();
    let stride = match fits.as_slice() {
        [one] => *one,
        many => *many.iter().find(|&&s| (386..=450).contains(&(table.len() / s))).ok_or_else(|| anyhow!("gPokedexEntries has an unexpected size"))?,
    };
    let weight = |dex: u16| table.get(dex as usize * stride + 0x0E..dex as usize * stride + 0x10).map(|w| le16(w, 0)).unwrap_or(0);
    Ok(std::iter::once(weight(0)).chain(to_dex.iter().map(|&d| weight(d))).collect())
}

fn read_trainers(rom: &[u8], syms: &Syms) -> Result<Vec<TrainerData>> {
    let table = bytes(rom, syms.require("gTrainers")?)?;
    let mut out = Vec::new();
    for (i, t) in table.chunks_exact(TRAINER_SIZE).enumerate() {
        let flags = t[0];
        let size = t[0x20] as usize;
        let ptr = le32(t, 0x24);
        let mut party = Vec::new();
        if (0x0800_0000..0x0A00_0000).contains(&ptr) && size <= 6 {
            // Strides as agbcc lays the structs out: 8 bytes, or 16 with custom moves.
            let stride = if flags & 1 != 0 { 16 } else { 8 };
            let base = (ptr & 0x01FF_FFFF) as usize;
            for k in 0..size {
                let Some(m) = rom.get(base + k * stride..base + (k + 1) * stride) else { break };
                let (item, moves_at) = match flags & 3 {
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
                party.push(TrainerMon { level: m[2], species: le16(m, 4), item, moves });
            }
        }
        out.push(TrainerData { id: i as u16, class: t[1], name: decode(&t[4..16]), double: t[0x18] != 0, party });
    }
    Ok(out)
}

/// A name read from the wrong place can be any length of other text: the start of it.
fn clip(s: &str) -> String {
    if s.chars().count() <= 40 { s.to_string() } else { format!("{}…", s.chars().take(40).collect::<String>()) }
}

