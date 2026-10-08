//! The Generation 3 damage formula: `CalculateBaseDamage` (pokemon.c) and the battle script
//! commands around it (`Cmd_damagecalc`, `Cmd_typecalc`, `Cmd_adjustnormaldamage` and the commands
//! that set a move's power, type or damage multiplier), step by step with the same integer
//! truncations and the same 16-bit stat arithmetic. FireRed's copies differ from Emerald's only for
//! battle types the simulator refuses (Battle Frontier, Battle Tower, link battles).

use crate::rom::{RomData, TYPE_MYSTERY};
use crate::state::{BattleState, Battler, DisableInfo, side, status1, status2, status3, weather};

/// Type ids (the same in both games).
pub mod types {
    pub const NORMAL: u8 = 0;
    pub const FIGHTING: u8 = 1;
    pub const FLYING: u8 = 2;
    pub const POISON: u8 = 3;
    pub const GROUND: u8 = 4;
    pub const ROCK: u8 = 5;
    pub const BUG: u8 = 6;
    pub const GHOST: u8 = 7;
    pub const STEEL: u8 = 8;
    pub const FIRE: u8 = 10;
    pub const WATER: u8 = 11;
    pub const GRASS: u8 = 12;
    pub const ELECTRIC: u8 = 13;
    pub const PSYCHIC: u8 = 14;
    pub const ICE: u8 = 15;
    pub const DRAGON: u8 = 16;
    pub const DARK: u8 = 17;
}

/// `DYNAMIC_TYPE_MASK` and the flags `hiddenpowercalc` / `setweatherballtype` add.
pub const DYNAMIC_TYPE_MASK: u8 = 0x3f;
pub const F_DYNAMIC_TYPE_1: u8 = 1 << 6;
pub const F_DYNAMIC_TYPE_2: u8 = 1 << 7;

/// `TRAINER_SECRET_BASE` (Emerald: no badge boosts against secret bases).
pub const TRAINER_SECRET_BASE: u16 = 1024;
/// Battle types without badge boosts (link, e-Reader, recorded link, Battle Frontier).
const NO_BADGE_BOOST_EMERALD: u32 = (1 << 1) | (1 << 11) | (1 << 25) | 0x3F_0100;
const NO_BADGE_BOOST_FIRERED: u32 = (1 << 1) | (1 << 11);
/// Battle types without the Speed badge boost of `GetWhoStrikesFirst` (link, recorded link,
/// Battle Frontier; FireRed: link only).
const NO_SPEED_BADGE_EMERALD: u32 = (1 << 1) | (1 << 25) | 0x3F_0100;
const NO_SPEED_BADGE_FIRERED: u32 = 1 << 1;

/// What a move's script has set by the time `damagecalc` runs.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// `gDynamicBasePower` (0: the move's own power).
    pub power: u16,
    /// `gBattleStruct->dynamicMoveType` (0: the move's own type; else type plus flags).
    pub kind: u8,
    /// `gBattleScripting.dmgMultiplier`.
    pub multiplier: u8,
    /// Reflect and Light Screen are already gone (Brick Break removes them first).
    pub ignore_screens: bool,
}

impl Context {
    pub const PLAIN: Context = Context { power: 0, kind: 0, multiplier: 1, ignore_screens: false };
}

/// The damage one use of a move can do, per hit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prediction {
    pub min: i32,
    pub max: i32,
    pub hits: (u8, u8),
    /// A one-hit KO that can connect.
    pub ohko: bool,
    /// Every damage one hit can do, equally likely (each hit rolls anew; a random power counts
    /// each of its values alike). Empty when not known value by value (Triple Kick, Psywave).
    pub rolls: Vec<i32>,
}

impl Prediction {
    pub const NONE: Prediction = Prediction { min: 0, max: 0, hits: (1, 1), ohko: false, rolls: Vec::new() };
}

/// How the move's damage comes about.
enum Plan {
    /// No damage (status moves, immunities, a failed Endeavor or Spit Up).
    Nothing,
    /// The formula and a random roll, for each context the script can set (several when the power
    /// is random), and the number of hits.
    Rolled { contexts: Vec<Context>, hits: (u8, u8) },
    /// Triple Kick: three hits of 10, 20 and 30 power, each with its own accuracy check.
    TripleKick,
    /// Damage without a roll: lowest and highest.
    Fixed(i32, i32),
    Ohko,
}

/// One attack: `attacker` (0 = the player's battler, 1 = the opponent's) against the other.
pub struct Attack<'a> {
    pub rom: &'a RomData,
    pub st: &'a BattleState,
    pub attacker: u8,
    pub emerald: bool,
}

/// Why the calculator cannot predict a move, if it cannot.
pub fn unsupported(rom: &RomData, move_id: u16) -> Option<&'static str> {
    let e = &rom.effects;
    let effect = rom.moves.get(move_id as usize)?.effect;
    match effect {
        x if x == e.counter || x == e.mirror_coat => Some("returns damage taken this turn"),
        x if x == e.bide => Some("returns damage taken over two turns"),
        x if x == e.future_sight => Some("hits two turns later"),
        x if x == e.beat_up => Some("depends on the whole party"),
        _ => None,
    }
}

impl<'a> Attack<'a> {
    pub fn new(rom: &'a RomData, st: &'a BattleState, attacker_is_me: bool, emerald: bool) -> Attack<'a> {
        Attack { rom, st, attacker: if attacker_is_me { 0 } else { 1 }, emerald }
    }

    fn atk(&self) -> &Battler {
        self.st.battler(self.attacker)
    }

    fn def(&self) -> &Battler {
        self.st.battler(1 - self.attacker)
    }

    fn ability_on_field(&self, ability: u8) -> bool {
        self.st.me.mon.ability == ability || self.st.foe.mon.ability == ability
    }

    /// `WEATHER_HAS_EFFECT2`: no Cloud Nine or Air Lock on the field (fainted or not).
    fn weather_has_effect2(&self) -> bool {
        let k = &self.rom.known;
        !self.ability_on_field(k.cloud_nine) && !self.ability_on_field(k.air_lock)
    }

    /// `WEATHER_HAS_EFFECT`: no Cloud Nine or Air Lock on a battler with HP.
    fn weather_has_effect(&self) -> bool {
        let k = &self.rom.known;
        ![&self.st.me, &self.st.foe].iter().any(|b| b.mon.hp > 0 && (b.mon.ability == k.cloud_nine || b.mon.ability == k.air_lock))
    }

    fn sport(&self, flag: u32) -> bool {
        self.st.me.status3 & flag != 0 || self.st.foe.status3 & flag != 0
    }

    /// `ShouldGetStatBadgeBoost`: a badge's boost for the battler on the player's side.
    fn badge_boost(&self, badge: u8, battler: u8) -> bool {
        let blocked = if self.emerald { NO_BADGE_BOOST_EMERALD } else { NO_BADGE_BOOST_FIRERED };
        if self.st.battle_type & blocked != 0 || battler != 0 {
            return false;
        }
        if self.emerald && self.st.battle_type & (1 << 3) != 0 && self.st.trainer_a == TRAINER_SECRET_BASE {
            return false;
        }
        self.st.badges & (1 << (badge - 1)) != 0
    }

    /// `GetWhoStrikesFirst`'s speed of a battler (0 the player's), Quick Claw aside: the stat
    /// doubled by Swift Swim in rain or Chlorophyll in sun, with its stage, the third badge's boost
    /// (the player's side only), halved by Macho Brace, quartered by paralysis.
    pub fn speed(&self, battler: u8) -> u32 {
        let rom = self.rom;
        let k = &rom.known;
        let m = &self.st.battler(battler).mon;
        let w = self.st.weather;
        let doubled = self.weather_has_effect()
            && ((m.ability == k.swift_swim && w & weather::RAIN != 0) || (m.ability == k.chlorophyll && w & weather::SUN != 0));
        let (n, d) = rom.stat_stage_ratios[m.stat_stages[3].clamp(0, 12) as usize];
        let mut speed = m.stats[2] as u32 * if doubled { 2 } else { 1 } * n as u32 / d as u32;
        let blocked = if self.emerald { NO_SPEED_BADGE_EMERALD } else { NO_SPEED_BADGE_FIRERED };
        if self.st.battle_type & blocked == 0 && self.st.badges & (1 << 2) != 0 && battler == 0 {
            speed = speed * 110 / 100;
        }
        if rom.hold_effect(m.item).0 == k.he_macho_brace {
            speed /= 2;
        }
        if m.status1 & status1::PARALYSIS != 0 {
            speed /= 4;
        }
        speed
    }

    fn move_type(&self, move_id: u16, ctx: Context) -> u8 {
        if ctx.kind != 0 { ctx.kind & DYNAMIC_TYPE_MASK } else { self.rom.moves[move_id as usize].kind }
    }

    /// `CalculateBaseDamage`.
    pub fn base_damage(&self, move_id: u16, ctx: Context, crit: bool) -> i32 {
        let rom = self.rom;
        let k = &rom.known;
        let mv = &rom.moves[move_id as usize];
        let (att, def) = (self.atk(), self.def());
        let (a, d) = (&att.mon, &def.mon);
        let mut power: u16 = if ctx.power == 0 { mv.power as u16 } else { ctx.power };
        let kind = self.move_type(move_id, ctx);
        let mut attack: u16 = a.stats[0];
        let mut defense: u16 = d.stats[1];
        let mut sp_attack: u16 = a.stats[3];
        let mut sp_defense: u16 = d.stats[4];
        let (ahe, ahp) = rom.hold_effect(a.item);
        let (dhe, _) = rom.hold_effect(d.item);
        let pct = |v: u16, p: u32| (v as u32 * p / 100) as u16;

        if a.ability == k.huge_power || a.ability == k.pure_power {
            attack = attack.wrapping_mul(2);
        }
        if self.badge_boost(1, self.attacker) {
            attack = pct(attack, 110);
        }
        if self.badge_boost(5, 1 - self.attacker) {
            defense = pct(defense, 110);
        }
        if self.badge_boost(7, self.attacker) {
            sp_attack = pct(sp_attack, 110);
        }
        if self.badge_boost(7, 1 - self.attacker) {
            sp_defense = pct(sp_defense, 110);
        }
        if rom.type_boosts.iter().any(|&(he, t)| ahe == he && kind == t) {
            if kind < TYPE_MYSTERY {
                attack = (attack as u32 * (ahp as u32 + 100) / 100) as u16;
            } else {
                sp_attack = (sp_attack as u32 * (ahp as u32 + 100) / 100) as u16;
            }
        }
        if ahe == k.he_choice_band {
            attack = pct(attack, 150);
        }
        let lati = |s: u16| s == k.latias || s == k.latios;
        if ahe == k.he_soul_dew && lati(a.species) {
            sp_attack = pct(sp_attack, 150);
        }
        if dhe == k.he_soul_dew && lati(d.species) {
            sp_defense = pct(sp_defense, 150);
        }
        if ahe == k.he_deep_sea_tooth && a.species == k.clamperl {
            sp_attack = sp_attack.wrapping_mul(2);
        }
        if dhe == k.he_deep_sea_scale && d.species == k.clamperl {
            sp_defense = sp_defense.wrapping_mul(2);
        }
        if ahe == k.he_light_ball && a.species == k.pikachu {
            sp_attack = sp_attack.wrapping_mul(2);
        }
        if dhe == k.he_metal_powder && d.species == k.ditto {
            defense = defense.wrapping_mul(2);
        }
        if ahe == k.he_thick_club && (a.species == k.cubone || a.species == k.marowak) {
            attack = attack.wrapping_mul(2);
        }
        if d.ability == k.thick_fat && (kind == types::FIRE || kind == types::ICE) {
            sp_attack /= 2;
        }
        if a.ability == k.hustle {
            attack = pct(attack, 150);
        }
        if a.ability == k.plus && self.ability_on_field(k.minus) {
            sp_attack = pct(sp_attack, 150);
        }
        if a.ability == k.minus && self.ability_on_field(k.plus) {
            sp_attack = pct(sp_attack, 150);
        }
        if a.ability == k.guts && a.status1 != 0 {
            attack = pct(attack, 150);
        }
        if d.ability == k.marvel_scale && d.status1 != 0 {
            defense = pct(defense, 150);
        }
        if kind == types::ELECTRIC && self.sport(status3::MUDSPORT) {
            power /= 2;
        }
        if kind == types::FIRE && self.sport(status3::WATERSPORT) {
            power /= 2;
        }
        let pinch = a.hp <= a.max_hp / 3;
        for (t, ability) in [(types::GRASS, k.overgrow), (types::FIRE, k.blaze), (types::WATER, k.torrent), (types::BUG, k.swarm)] {
            if kind == t && a.ability == ability && pinch {
                power = pct(power, 150);
            }
        }
        if mv.effect == rom.effects.explosion {
            defense /= 2;
        }

        let ratio = |stat: u16, stage: i8| -> i32 {
            let (n, dn) = rom.stat_stage_ratios[stage.clamp(0, 12) as usize];
            (stat as i32 * n as i32) / dn as i32
        };
        let side_status = self.st.side_status[1 - self.attacker as usize];
        let level_factor = 2 * a.level as i32 / 5 + 2;
        let mut damage: i32 = 0;
        if kind < TYPE_MYSTERY {
            damage = if crit && a.stat_stages[1] <= 6 { attack as i32 } else { ratio(attack, a.stat_stages[1]) };
            damage = damage.wrapping_mul(power as i32).wrapping_mul(level_factor);
            let helper = if crit && d.stat_stages[2] >= 6 { defense as i32 } else { ratio(defense, d.stat_stages[2]) };
            damage = if helper == 0 { 0 } else { damage / helper };
            damage /= 50;
            if a.status1 & status1::BURN != 0 && a.ability != k.guts {
                damage /= 2;
            }
            if side_status & side::REFLECT != 0 && !crit && !ctx.ignore_screens {
                damage /= 2;
            }
            if damage == 0 {
                damage = 1;
            }
        }
        if kind == TYPE_MYSTERY {
            damage = 0;
        }
        if kind > TYPE_MYSTERY {
            damage = if crit && a.stat_stages[4] <= 6 { sp_attack as i32 } else { ratio(sp_attack, a.stat_stages[4]) };
            damage = damage.wrapping_mul(power as i32).wrapping_mul(level_factor);
            let helper = if crit && d.stat_stages[5] >= 6 { sp_defense as i32 } else { ratio(sp_defense, d.stat_stages[5]) };
            damage = if helper == 0 { 0 } else { damage / helper };
            damage /= 50;
            if side_status & side::LIGHTSCREEN != 0 && !crit && !ctx.ignore_screens {
                damage /= 2;
            }
            if self.weather_has_effect2() {
                let w = self.st.weather;
                // Only Rain Dance's rain, not Drizzle's (the game checks the temporary bit).
                if w & weather::RAIN_TEMPORARY != 0 {
                    match kind {
                        types::FIRE => damage /= 2,
                        types::WATER => damage = 15 * damage / 10,
                        _ => {}
                    }
                }
                if w & (weather::RAIN | weather::SANDSTORM | weather::HAIL) != 0 && move_id == k.solar_beam {
                    damage /= 2;
                }
                if w & weather::SUN != 0 {
                    match kind {
                        types::FIRE => damage = 15 * damage / 10,
                        types::WATER => damage /= 2,
                        _ => {}
                    }
                }
            }
            if att.flash_fire && kind == types::FIRE {
                damage = 15 * damage / 10;
            }
        }
        damage.wrapping_add(2)
    }

    /// `Cmd_damagecalc`: the base damage times the crit, the script's multiplier, Charge and
    /// Helping Hand.
    pub fn damagecalc(&self, move_id: u16, ctx: Context, crit: bool) -> i32 {
        let att = self.atk();
        let mut d = self.base_damage(move_id, ctx, crit).wrapping_mul(if crit { 2 } else { 1 }).wrapping_mul(ctx.multiplier as i32);
        if att.status3 & status3::CHARGED_UP != 0 && self.rom.moves[move_id as usize].kind == types::ELECTRIC {
            d = d.wrapping_mul(2);
        }
        if att.helping_hand {
            d = d.wrapping_mul(15) / 10;
        }
        d
    }

    /// `Cmd_typecalc`: STAB, then each matching row of the type chart in ROM order. `None` when
    /// the move does not affect the target (an immunity, Levitate, Wonder Guard).
    pub fn typecalc(&self, move_id: u16, ctx: Context, mut d: i32) -> Option<i32> {
        let rom = self.rom;
        let k = &rom.known;
        if move_id == k.struggle {
            return Some(d);
        }
        let (att, def) = (&self.atk().mon, &self.def().mon);
        let mv = &rom.moves[move_id as usize];
        let kind = self.move_type(move_id, ctx);
        if att.types[0] == kind || att.types[1] == kind {
            d = d.wrapping_mul(15) / 10;
        }
        if def.ability == k.levitate && kind == types::GROUND {
            return None;
        }
        let (mut se, mut nve, mut immune) = (false, false, false);
        for tenths in rom.effectiveness_entries(kind, def.types, def.status2 & status2::FORESIGHT != 0) {
            d = d.wrapping_mul(tenths as i32) / 10;
            if d == 0 && tenths != 0 {
                d = 1;
            }
            match tenths {
                0 => {
                    immune = true;
                    se = false;
                    nve = false;
                }
                5 if mv.power != 0 && !immune => {
                    if se {
                        se = false
                    } else {
                        nve = true
                    }
                }
                20 if mv.power != 0 && !immune => {
                    if nve {
                        nve = false
                    } else {
                        se = true
                    }
                }
                _ => {}
            }
        }
        if immune {
            return None;
        }
        if def.ability == k.wonder_guard && (!se || nve) && mv.power != 0 {
            return None;
        }
        Some(d)
    }

    /// `gBattleMoveDamage` when `adjustnormaldamage` starts, the random roll still to come; `None`
    /// when the move does not affect the target.
    pub fn pre_roll(&self, move_id: u16, ctx: Context, crit: bool) -> Option<i32> {
        let d = self.damagecalc(move_id, ctx, crit);
        self.typecalc(move_id, ctx, d)
    }

    /// `ApplyRandomDmgMultiplier`: the 16 values of `pre * (100 - Random() % 16) / 100`, lowest first.
    pub fn rolls(pre: i32) -> Vec<i32> {
        (85..=100)
            .map(|r| {
                if pre == 0 {
                    0
                } else {
                    (pre.wrapping_mul(r) / 100).max(1)
                }
            })
            .collect()
    }

    /// `Cmd_hiddenpowercalc`: power and type from the attacker's IVs.
    pub fn hidden_power(&self) -> (u16, u8) {
        // HP, Attack, Defense, Speed, Sp.Atk, Sp.Def: bit 1 of each makes the power, bit 0 the type.
        let iv = self.atk().mon.ivs;
        let power_bits = iv.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 >> 1) & 1) << k);
        let type_bits = iv.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | (v as u32 & 1) << k);
        let power = (40 * power_bits / 63 + 30) as u16;
        let mut kind = (15 * type_bits / 63 + 1) as u8;
        if kind >= TYPE_MYSTERY {
            kind += 1;
        }
        (power, kind | F_DYNAMIC_TYPE_1 | F_DYNAMIC_TYPE_2)
    }

    /// The contexts the move's script sets, and the number of hits; or why the move does nothing.
    fn plan(&self, move_id: u16) -> Result<Plan, &'static str> {
        let rom = self.rom;
        let e = &rom.effects;
        let k = &rom.known;
        let Some(mv) = rom.moves.get(move_id as usize) else { return Err("unknown move") };
        if let Some(why) = unsupported(rom, move_id) {
            return Err(why);
        }
        let (att, def) = (self.atk(), self.def());
        let affects = |ctx: Context| self.typecalc(move_id, ctx, 1).is_some();
        let plain = Context::PLAIN;
        let with = |m: u8| Context { multiplier: m, ..plain };
        let fx = mv.effect;

        // Damage without the formula.
        if fx == e.ohko {
            let can = affects(plain) && def.mon.ability != k.sturdy && att.mon.level >= def.mon.level;
            return Ok(if can { Plan::Ohko } else { Plan::Nothing });
        }
        let fixed = |v: i32| if affects(plain) { Plan::Fixed(v, v) } else { Plan::Nothing };
        if fx == e.dragon_rage {
            return Ok(fixed(40));
        }
        if fx == e.sonicboom {
            return Ok(fixed(20));
        }
        if fx == e.level_damage {
            return Ok(fixed(att.mon.level as i32));
        }
        if fx == e.super_fang {
            return Ok(fixed((def.mon.hp as i32 / 2).max(1)));
        }
        if fx == e.psywave {
            let l = att.mon.level as i32;
            return Ok(if affects(plain) { Plan::Fixed(l * 50 / 100, l * 150 / 100) } else { Plan::Nothing });
        }
        if fx == e.endeavor {
            return Ok(if def.mon.hp > att.mon.hp { fixed(def.mon.hp as i32 - att.mon.hp as i32) } else { Plan::Nothing });
        }
        if fx == e.spit_up {
            let n = self.st_disable(self.attacker).stockpile as i32;
            if n == 0 {
                return Ok(Plan::Nothing);
            }
            let mut d = self.base_damage(move_id, Context { power: 0, kind: 0, multiplier: 1, ignore_screens: false }, false) * n;
            if att.helping_hand {
                d = d * 15 / 10;
            }
            return Ok(match self.typecalc(move_id, plain, d) {
                Some(d) => Plan::Fixed(d, d),
                None => Plan::Nothing,
            });
        }
        if fx == e.triple_kick {
            return Ok(Plan::TripleKick);
        }
        if fx == e.dream_eater && def.mon.status1 & status1::SLEEP == 0 {
            return Ok(Plan::Nothing);
        }

        let mut contexts = vec![plain];
        let mut hits = (1, 1);
        let target_s3 = def.status3;
        if fx == e.multi_hit {
            hits = (2, 5);
        } else if fx == e.double_hit || fx == e.twineedle {
            hits = (2, 2);
        } else if move_id == k.surf && target_s3 & status3::UNDERWATER != 0 {
            contexts = vec![with(2)];
        } else if fx == e.trap && move_id == k.whirlpool && target_s3 & status3::UNDERWATER != 0 {
            contexts = vec![with(2)];
        } else if (fx == e.twister || fx == e.gust) && target_s3 & status3::ON_AIR != 0 {
            contexts = vec![with(2)];
        } else if fx == e.flinch_minimize_hit && target_s3 & status3::MINIMIZED != 0 {
            contexts = vec![with(2)];
        } else if fx == e.earthquake && target_s3 & status3::UNDERGROUND != 0 {
            contexts = vec![with(2)];
        } else if fx == e.magnitude {
            let m = if target_s3 & status3::UNDERGROUND != 0 { 2 } else { 1 };
            contexts = [10u16, 30, 50, 70, 90, 110, 150].iter().map(|&p| Context { power: p, ..with(m) }).collect();
        } else if fx == e.present {
            // 40, 80 or 120 power, or healing the target instead (no damage).
            contexts = [40u16, 80, 120].iter().map(|&p| Context { power: p, ..plain }).collect();
        } else if fx == e.facade
            && att.mon.status1 & (status1::POISON | status1::BURN | status1::PARALYSIS | status1::TOXIC_POISON) != 0
        {
            contexts = vec![with(2)];
        } else if fx == e.smellingsalt && def.mon.status2 & status2::SUBSTITUTE == 0 && def.mon.status1 & status1::PARALYSIS != 0 {
            contexts = vec![with(2)];
        } else if fx == e.revenge {
            // Doubled when the target has already hit the attacker this turn.
            contexts = vec![plain, with(2)];
        } else if fx == e.weather_ball {
            if self.weather_has_effect() {
                let w = self.st.weather;
                let kind = if w & weather::RAIN != 0 {
                    types::WATER
                } else if w & weather::SANDSTORM != 0 {
                    types::ROCK
                } else if w & weather::SUN != 0 {
                    types::FIRE
                } else if w & weather::HAIL != 0 {
                    types::ICE
                } else {
                    types::NORMAL
                };
                let multiplier = if w & (weather::RAIN | weather::SANDSTORM | weather::SUN | weather::HAIL) != 0 { 2 } else { 1 };
                contexts = vec![Context { kind: kind | F_DYNAMIC_TYPE_2, multiplier, ..plain }];
            }
        } else if fx == e.hidden_power {
            let (power, kind) = self.hidden_power();
            contexts = vec![Context { power, kind, ..plain }];
        } else if fx == e.return_ || fx == e.frustration {
            let f = att.mon.friendship as u16;
            let power = if fx == e.return_ { 10 * f / 25 } else { 10 * (255 - f) / 25 };
            contexts = vec![Context { power, ..plain }];
        } else if fx == e.flail {
            let (hp, max) = (att.mon.hp as i32, att.mon.max_hp.max(1) as i32);
            let mut scaled = (hp * 48 / max) as u8;
            if scaled == 0 && hp > 0 {
                scaled = 1;
            }
            let power = rom.flail_table.iter().find(|&&(t, _)| scaled <= t).map(|&(_, p)| p).unwrap_or(0);
            contexts = vec![Context { power: power as u16, ..plain }];
        } else if fx == e.eruption {
            let power = (att.mon.hp as u32 * mv.power as u32 / att.mon.max_hp.max(1) as u32).max(1) as u16;
            contexts = vec![Context { power, ..plain }];
        } else if fx == e.low_kick {
            let weight = rom.weights.get(def.mon.species as usize).copied().unwrap_or(0);
            let power = rom.weight_table.iter().find(|&&(w, _)| w > weight).map(|&(_, p)| p).unwrap_or(120);
            contexts = vec![Context { power, ..plain }];
        } else if fx == e.rollout {
            // The hit after this many in a row: doubled each time, and again after Defense Curl.
            let rolling = att.mon.status2 & status2::MULTIPLE_TURNS != 0;
            let timer = self.st_disable(self.attacker).rollout_timer as i32;
            let doublings = if rolling { (5 - timer).max(0) } else { 0 };
            let mut power = mv.power as u16;
            for _ in 0..doublings {
                power = power.wrapping_mul(2);
            }
            if att.mon.status2 & status2::DEFENSE_CURL != 0 {
                power = power.wrapping_mul(2);
            }
            contexts = vec![Context { power, ..plain }];
        } else if fx == e.fury_cutter {
            let counter = (self.st_disable(self.attacker).fury_cutter as u32 + 1).min(5);
            let power = (mv.power as u16) << (counter - 1);
            contexts = vec![Context { power, ..plain }];
        } else if fx == e.brick_break {
            contexts = vec![Context { ignore_screens: true, ..plain }];
        } else if mv.power == 0 {
            return Ok(Plan::Nothing);
        }
        if !contexts.iter().any(|&c| affects(c)) {
            return Ok(Plan::Nothing);
        }
        Ok(Plan::Rolled { contexts, hits })
    }

    fn st_disable(&self, battler: u8) -> &DisableInfo {
        &self.st.battler(battler).disable
    }

    /// The damage of one hit of `move_id`, lowest and highest, with or without a critical hit.
    pub fn range(&self, move_id: u16, crit: bool) -> Result<Prediction, &'static str> {
        let def = self.def();
        let cap_false_swipe = |v: i32| {
            if self.rom.moves[move_id as usize].effect == self.rom.effects.false_swipe && def.mon.status2 & status2::SUBSTITUTE == 0 {
                v.min(def.mon.hp as i32 - 1).max(0)
            } else {
                v
            }
        };
        Ok(match self.plan(move_id)? {
            Plan::Nothing => Prediction::NONE,
            Plan::Ohko => Prediction { min: def.mon.hp as i32, max: def.mon.hp as i32, hits: (1, 1), ohko: true, rolls: Vec::new() },
            Plan::Fixed(lo, hi) => {
                Prediction { min: lo, max: hi, hits: (1, 1), ohko: false, rolls: if lo == hi { vec![lo] } else { Vec::new() } }
            }
            Plan::Rolled { contexts, hits } => {
                let mut min = i32::MAX;
                let mut max = 0;
                let mut rolls = Vec::new();
                for ctx in contexts {
                    if let Some(pre) = self.pre_roll(move_id, ctx, crit) {
                        let r = Self::rolls(pre);
                        min = min.min(r[0]);
                        max = max.max(r[15]);
                        rolls.extend(r);
                    }
                }
                if self.rom.moves[move_id as usize].effect == self.rom.effects.present {
                    min = 0;
                }
                if max == 0 {
                    Prediction::NONE
                } else {
                    let rolls = rolls.into_iter().map(cap_false_swipe).collect();
                    Prediction { min: cap_false_swipe(min), max: cap_false_swipe(max), hits, ohko: false, rolls }
                }
            }
            Plan::TripleKick => {
                let one = |p: u16| self.pre_roll(move_id, Context { power: p, ..Context::PLAIN }, crit).map(Self::rolls);
                match (one(10), one(20), one(30)) {
                    (Some(a), Some(b), Some(c)) => {
                        // Per hit: the first hit's lowest, and a third of the three hits' highest.
                        let total = a[15] + b[15] + c[15];
                        Prediction { min: a[0], max: (total + 2) / 3, hits: (1, 3), ohko: false, rolls: Vec::new() }
                    }
                    _ => Prediction::NONE,
                }
            }
        })
    }

    /// The crit stage `Cmd_critcalc` uses (an index into `sCriticalHitChance`), or `None` when the
    /// attack cannot be a critical hit.
    pub fn crit_stage(&self, move_id: u16) -> Option<usize> {
        let rom = self.rom;
        let k = &rom.known;
        let e = &rom.effects;
        let (att, def) = (self.atk(), self.def());
        if def.mon.ability == k.battle_armor || def.mon.ability == k.shell_armor || att.status3 & status3::CANT_SCORE_A_CRIT != 0 {
            return None;
        }
        // Wally's / the old man's tutorial, and (FireRed) the Pokédude's battles.
        if self.st.battle_type & ((1 << 9) | if self.emerald { 0 } else { 1 << 16 }) != 0 {
            return None;
        }
        let fx = rom.moves.get(move_id as usize)?.effect;
        let (he, _) = rom.hold_effect(att.mon.item);
        let species = att.mon.species;
        let stage = 2 * (att.mon.status2 & status2::FOCUS_ENERGY != 0) as usize
            + [e.high_critical, e.sky_attack, e.blaze_kick, e.poison_tail].iter().filter(|&&x| x == fx).count()
            + (he == k.he_scope_lens) as usize
            + 2 * (he == k.he_lucky_punch && species == k.chansey) as usize
            + 2 * (he == k.he_stick && species == k.farfetchd) as usize;
        Some(stage.min(rom.crit_chances.len().saturating_sub(1)))
    }

    /// The contexts the move's script would set as things stand, when they do not depend on luck
    /// or on what happens earlier in the turn (for checking against the game).
    pub fn derived_context(&self, move_id: u16) -> Option<Context> {
        let e = &self.rom.effects;
        let fx = self.rom.moves.get(move_id as usize)?.effect;
        if [e.magnitude, e.present, e.revenge, e.rollout, e.fury_cutter, e.triple_kick, e.multi_hit].contains(&fx) {
            return None;
        }
        match self.plan(move_id).ok()? {
            Plan::Rolled { contexts, .. } if contexts.len() == 1 => Some(contexts[0]),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rolls_span_85_to_100_percent() {
        let r = Attack::rolls(100);
        assert_eq!(r.len(), 16);
        assert_eq!((r[0], r[15]), (85, 100));
        assert_eq!(Attack::rolls(1), vec![1; 16]);
        assert_eq!(Attack::rolls(0), vec![0; 16]);
    }
}
