//! The strategy's window onto the battle: [`strategy::BattleView`] over a [`BattleState`] read
//! from RAM, with the game's damage calculator behind the KO conditions.

use crate::backend::{BattleState, DamageRange, SideState};
use crate::game::Game;
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

pub struct View<'a> {
    pub game: &'a Game,
    pub state: &'a BattleState,
}

impl View<'_> {
    fn side(&self, who: Who) -> &SideState {
        self.state.side(who)
    }

    pub fn range(&self, attacker: Who, mv: u16, crit: bool) -> DamageRange {
        self.game.backend.damage(self.state, attacker, mv, crit)
    }
}

impl strategy::BattleView for View<'_> {
    fn hp(&self, who: Who) -> u16 {
        self.side(who).hp
    }

    fn max_hp(&self, who: Who) -> u16 {
        self.side(who).max_hp
    }

    fn level(&self, who: Who) -> u8 {
        self.side(who).level
    }

    fn status(&self, who: Who) -> StatusKind {
        self.side(who).status
    }

    fn stage(&self, who: Who, stat: Stat) -> i8 {
        self.side(who).stage(stat)
    }

    fn flag(&self, who: Who, flag: Flag) -> bool {
        self.side(who).has(flag)
    }

    fn weather(&self) -> WeatherKind {
        self.state.weather
    }

    fn weather_turns(&self) -> u8 {
        self.state.weather_turns
    }

    fn foe_moves(&self) -> [u16; 4] {
        self.state.foe.moves
    }

    fn foe_pp(&self) -> [u8; 4] {
        self.state.foe.pp
    }

    fn my_moves(&self) -> [u16; 4] {
        self.state.me.moves
    }

    fn my_pp(&self) -> [u8; 4] {
        self.state.me.pp
    }

    fn my_disabled_slot(&self) -> Option<usize> {
        self.state.me.disabled_slot
    }

    fn my_locked_slots(&self) -> [bool; 4] {
        self.state.me.locked
    }

    fn last_move(&self, who: Who) -> u16 {
        self.side(who).last_move
    }

    fn foe_slot(&self) -> u8 {
        self.state.foe_slot
    }

    fn foe_species(&self) -> u16 {
        self.state.foe.species
    }

    fn foes_left(&self) -> u8 {
        self.state.foe_party_hp.iter().filter(|&&hp| hp > 0).count() as u8
    }

    fn foe_can_ko_me(&self, mv: Option<u16>, crit: bool) -> bool {
        let hp = self.state.me.hp as u32;
        let moves: Vec<u16> = match mv {
            Some(m) => vec![m],
            // The enemy's whole moveset, revealed or not (the trainer data gives all four).
            None => self.state.foe.moves.iter().copied().filter(|&m| m != 0).collect(),
        };
        moves.into_iter().any(|m| self.range(Who::Foe, m, crit).total_max() >= hp)
    }

    fn speed_order(&self) -> std::cmp::Ordering {
        self.game.backend.speed_order(self.state)
    }

    fn i_can_ko_foe(&self, mv: u16, crit: bool, chance: u8) -> bool {
        let hp = self.state.foe.hp as u32;
        let r = self.range(Who::Me, mv, crit);
        match chance {
            0 => r.total_max() >= hp,
            100.. => r.total_min() >= hp,
            // A hair of slack so that e.g. exactly 1/2 counts as 50%.
            c => r.ko_chance(hp) * 100.0 + 1e-9 >= c as f64,
        }
    }
}
