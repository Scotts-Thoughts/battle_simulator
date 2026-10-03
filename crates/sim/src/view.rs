//! The strategy's window onto the battle: [`strategy::BattleView`] over a [`BattleState`] read
//! from RAM, with the damage calculator behind the KO conditions.

use crate::game::Game;
use crystal::damage::{Attack, DamageRange, Field};
use crystal::state::{BattleState, Side, Status, screens, substatus};
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

pub struct View<'a> {
    pub game: &'a Game,
    pub state: &'a BattleState,
}

impl View<'_> {
    fn side(&self, who: Who) -> &Side {
        match who {
            Who::Me => &self.state.me,
            Who::Foe => &self.state.foe,
        }
    }

    pub fn field(&self) -> Field {
        Field { weather: self.state.weather_byte(), johto_badges: self.state.johto_badges, kanto_badges: self.state.kanto_badges }
    }

    pub fn attack(&self, attacker: Who) -> Attack<'_> {
        let (a, d) = match attacker {
            Who::Me => (&self.state.me, &self.state.foe),
            Who::Foe => (&self.state.foe, &self.state.me),
        };
        Attack {
            rom: &self.game.data,
            ids: &self.game.ids,
            attacker: a,
            defender: d,
            attacker_is_player: attacker == Who::Me,
            field: self.field(),
        }
    }

    pub fn range(&self, attacker: Who, mv: u8, crit: bool) -> DamageRange {
        self.attack(attacker).range(mv, crit).unwrap_or(DamageRange::NONE)
    }
}

pub fn status_kind(s: Status) -> StatusKind {
    match s {
        Status::None => StatusKind::None,
        Status::Sleep(_) => StatusKind::Slp,
        Status::Poison => StatusKind::Psn,
        Status::Burn => StatusKind::Brn,
        Status::Freeze => StatusKind::Frz,
        Status::Paralysis => StatusKind::Par,
    }
}

impl strategy::BattleView for View<'_> {
    fn hp(&self, who: Who) -> u16 {
        self.side(who).mon.hp
    }

    fn max_hp(&self, who: Who) -> u16 {
        self.side(who).mon.max_hp
    }

    fn level(&self, who: Who) -> u8 {
        self.side(who).mon.level
    }

    fn status(&self, who: Who) -> StatusKind {
        status_kind(self.side(who).mon.status())
    }

    fn stage(&self, who: Who, stat: Stat) -> i8 {
        self.side(who).stage(stat.index())
    }

    fn flag(&self, who: Who, flag: Flag) -> bool {
        let s = self.side(who);
        match flag {
            Flag::Reflect => s.has_screen(screens::REFLECT),
            Flag::LightScreen => s.has_screen(screens::LIGHT_SCREEN),
            Flag::Safeguard => s.has_screen(screens::SAFEGUARD),
            Flag::Spikes => s.has_screen(screens::SPIKES),
            Flag::Confused => s.has(substatus::CONFUSED),
            Flag::Attracted => s.has(substatus::IN_LOVE),
            Flag::Cursed => s.has(substatus::CURSE),
            Flag::Encored => s.has(substatus::ENCORED),
            Flag::Disabled => s.disable_count & 0xf != 0,
            Flag::Seeded => s.has(substatus::LEECH_SEED),
            Flag::Substitute => s.has(substatus::SUBSTITUTE),
            Flag::Toxic => s.has(substatus::TOXIC),
            Flag::Nightmare => s.has(substatus::NIGHTMARE),
            Flag::PerishSong => s.has(substatus::PERISH),
            Flag::Identified => s.has(substatus::IDENTIFIED),
            Flag::Recharging => s.has(substatus::RECHARGE),
            Flag::FocusEnergy => s.has(substatus::FOCUS_ENERGY),
            Flag::Mist => s.has(substatus::MIST),
            Flag::Protected => s.has(substatus::PROTECT),
            Flag::Flinched => s.has(substatus::FLINCHED),
            Flag::Trapped => s.has(substatus::CANT_RUN),
        }
    }

    fn weather(&self) -> WeatherKind {
        match self.state.weather_byte() {
            1 => WeatherKind::Rain,
            2 => WeatherKind::Sun,
            3 => WeatherKind::Sand,
            _ => WeatherKind::None,
        }
    }

    fn my_moves(&self) -> [u8; 4] {
        self.state.me.mon.moves
    }

    fn my_pp(&self) -> [u8; 4] {
        self.state.me.mon.pp.map(|p| p & 0x3f)
    }

    fn my_disabled_slot(&self) -> Option<usize> {
        // wPlayerDisableCount: high nibble = disabled slot + 1, low nibble = turns left.
        let d = self.state.me.disable_count;
        let slot = d >> 4;
        (slot != 0 && d & 0xf != 0).then(|| slot as usize - 1)
    }

    fn last_move(&self, who: Who) -> u8 {
        self.side(who).last_move
    }

    fn foe_slot(&self) -> u8 {
        self.state.foe_slot
    }

    fn foe_species(&self) -> u8 {
        self.state.foe.mon.species
    }

    fn foes_left(&self) -> u8 {
        self.state.foe_party_hp.iter().filter(|&&hp| hp > 0).count() as u8
    }

    fn foe_can_ko_me(&self, mv: Option<u8>, crit: bool) -> bool {
        let hp = self.state.me.mon.hp as u32;
        let moves: Vec<u8> = match mv {
            Some(m) => vec![m],
            // The enemy's whole moveset, revealed or not (the trainer data gives all four).
            None => self.state.foe.mon.moves.iter().copied().filter(|&m| m != 0).collect(),
        };
        moves.into_iter().any(|m| self.range(Who::Foe, m, crit).total_max() >= hp)
    }

    fn i_can_ko_foe(&self, mv: u8, crit: bool, always: bool) -> bool {
        let hp = self.state.foe.mon.hp as u32;
        let r = self.range(Who::Me, mv, crit);
        if always { r.total_min() >= hp } else { r.total_max() >= hp }
    }
}
