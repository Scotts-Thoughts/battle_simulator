//! The strategy's window onto the battle: [`strategy::BattleView`] over a [`BattleState`] read
//! from RAM, with the game's damage calculator behind the KO conditions.

use crate::backend::{BattleState, DamageRange, SideState, normalize};
use crate::game::Game;
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};
use strategy::exec::MoveOutlook;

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
        self.side(who).strategy_stage(stat)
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

    fn foe_party(&self) -> Vec<(u16, u16)> {
        let s = self.state;
        let hp = |i: usize, hp: u16| if i == s.foe_slot as usize { s.foe.hp } else { hp };
        s.foe_party_species.iter().zip(&s.foe_party_hp).enumerate().map(|(i, (&species, &h))| (species, hp(i, h))).collect()
    }

    fn species_named(&self, species: u16, name: &str) -> bool {
        normalize(self.game.data.species_name(species)) == normalize(name)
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

    fn move_outlook(&self, slot: usize) -> Option<MoveOutlook> {
        let id = *self.state.me.moves.get(slot)?;
        let info = self.game.data.moves.get(id as usize).filter(|_| id != 0)?;
        let generation = self.game.backend.generation();
        let name = normalize(&info.name);
        let weather = self.state.weather;
        match name.as_str() {
            // Faints me (the run is lost), works only on the first turn, or only after every other
            // move, or fails when hit first.
            "SELFDESTRUCT" | "EXPLOSION" | "FAKEOUT" | "LASTRESORT" | "FOCUSPUNCH" => return None,
            "DREAMEATER" if self.state.foe.status != StatusKind::Slp => return None,
            "SNORE" if self.state.me.status != StatusKind::Slp => return None,
            _ => {}
        }
        let foe_hp = (self.state.foe.hp as u32).max(1);
        let range = self.range(Who::Me, id, false);
        let damage = range.distribution(foe_hp);
        if damage.iter().all(|&(d, _)| d == 0) {
            return None;
        }
        let hit = if info.sure_hit {
            1.0
        } else {
            let mut acc = info.accuracy.min(100) as f64 / 100.0;
            match (name.as_str(), weather) {
                ("THUNDER", WeatherKind::Rain) if generation >= 2 => acc = 1.0,
                ("THUNDER", WeatherKind::Sun) if generation >= 2 => acc = 0.5,
                ("BLIZZARD", WeatherKind::Hail) if generation >= 4 => acc = 1.0,
                _ => {}
            }
            let (my_acc, foe_eva) = (self.state.me.stage(Stat::Acc), self.state.foe.stage(Stat::Eva));
            if generation == 1 {
                // Accuracy, then evasion, each through the stat stage ratios; and the 1-in-256 miss.
                const RATIO: [f64; 13] = [0.25, 0.28, 0.33, 0.40, 0.50, 0.66, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0];
                let at = |stage: i8| RATIO[(stage.clamp(-6, 6) + 6) as usize];
                (acc * at(my_acc) * at(-foe_eva)).min(1.0) * 255.0 / 256.0
            } else {
                // One stage, accuracy less evasion.
                const RATIO: [f64; 13] = [0.33, 0.36, 0.43, 0.50, 0.60, 0.75, 1.0, 1.33, 1.66, 2.0, 2.33, 2.66, 3.0];
                (acc * RATIO[((my_acc - foe_eva).clamp(-6, 6) + 6) as usize]).min(1.0)
            }
        };
        let turns = match name.as_str() {
            "SOLARBEAM" if generation >= 2 && weather == WeatherKind::Sun => 1,
            "SOLARBEAM" | "RAZORWIND" | "SKULLBASH" | "SKYATTACK" | "FLY" | "DIG" | "DIVE" | "BOUNCE" | "SHADOWFORCE" => 2,
            _ => 1,
        };
        let recharge = matches!(name.as_str(), "HYPERBEAM" | "GIGAIMPACT" | "BLASTBURN" | "HYDROCANNON" | "FRENZYPLANT" | "ROCKWRECKER" | "ROAROFTIME");
        let recoil = match name.as_str() {
            "TAKEDOWN" | "SUBMISSION" => 0.25,
            "DOUBLEEDGE" => {
                if generation <= 2 {
                    0.25
                } else {
                    1.0 / 3.0
                }
            }
            "VOLTTACKLE" | "BRAVEBIRD" | "FLAREBLITZ" | "WOODHAMMER" => 1.0 / 3.0,
            "HEADSMASH" => 0.5,
            _ => 0.0,
        };
        Some(MoveOutlook {
            slot,
            move_id: id,
            damage,
            hit,
            priority: info.priority,
            turns,
            recharge,
            recoil,
            pp: self.state.me.pp.get(slot).copied().unwrap_or(0),
        })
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
