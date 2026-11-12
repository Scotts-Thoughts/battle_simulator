//! The AI's switching and item use: `battle_ai_switch_items.c`, ported from the decomp. stp's
//! file has no behaviour change from pret's (`BUGFIX` is not defined in either build).
//!
//! FireRed's file runs only for the enemy side (`OpponentHandleChooseMove`): it always scans
//! `gEnemyParty[0..6]`, takes the opposing battler at `B_POSITION_PLAYER_LEFT` (and its partner),
//! and keeps `AI_monToSwitchIntoId` (2 entries) by `GetBattlerPosition(battler) >> 1`. For the
//! enemy side these are Emerald's choices; the switch slot is not.

#![allow(clippy::all)]

use crate::consts::emerald as em;
use crate::prelude::*;

impl<'e> Battle<'e> {
    // --- Helpers ---------------------------------------------------------------------------------

    /// `gBattleStruct->AI_monToSwitchIntoId + battler` (Emerald); FireRed's array has 2 entries,
    /// `+ (GetBattlerPosition(battler) >> 1)`.
    pub(crate) fn ai_mon_to_switch_into_slot(&mut self, battler: u8) -> F<u8> {
        let i = if self.firered() { (self.get_battler_position(battler) >> 1) as usize } else { battler as usize };
        self.battle_struct().ai_mon_to_switch_into_id(i)
    }

    /// `*(gBattleStruct->AI_monToSwitchIntoId + battler) = v` (FireRed: by position `>> 1`).
    fn set_ai_mon_to_switch_into(&mut self, battler: u8, v: u8) {
        let at = self.ai_mon_to_switch_into_slot(battler);
        self.set(at, v);
    }

    /// `*(gBattleStruct->monToSwitchIntoId + battler)`.
    fn mon_to_switch_into(&self, battler: u8) -> u8 {
        self.get(self.battle_struct().mon_to_switch_into_id(battler as usize))
    }

    /// The `firstId, lastId` of the party a battler picks from (`BATTLE_TYPE_TWO_OPPONENTS` and
    /// `BATTLE_TYPE_TOWER_LINK_MULTI` split it in halves by flank; FireRed has neither: always the
    /// whole party).
    fn ai_party_range(&self, battler: u8) -> (i32, i32) {
        if self.firered() {
            return (0, PARTY_SIZE as i32);
        }
        if self.get(self.battle_type_flags()) & (em::BATTLE_TYPE_TWO_OPPONENTS | em::BATTLE_TYPE_TOWER_LINK_MULTI) != 0 {
            if (battler as u32 & BIT_FLANK) == B_FLANK_LEFT {
                (0, PARTY_SIZE as i32 / 2)
            } else {
                (PARTY_SIZE as i32 / 2, PARTY_SIZE as i32)
            }
        } else {
            (0, PARTY_SIZE as i32)
        }
    }

    /// `battlerIn1, battlerIn2` of the switching checks: the active battler and its partner
    /// (doubles, when present), else the active battler twice.
    fn ai_battlers_in(&mut self) -> (u8, u8) {
        let active = self.get(self.active_battler());
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
            let p = self.get_battler_position(active) ^ BIT_FLANK as u8;
            let pb = self.get_battler_at_position(p);
            if self.get(self.absent_battler_flags()) as u32 & self.bit_table(pb as u32) != 0 {
                (active, active)
            } else {
                let p = self.get_battler_position(active) ^ BIT_FLANK as u8;
                (active, self.get_battler_at_position(p))
            }
        } else {
            (active, active)
        }
    }

    /// `GetBattlerSide(gActiveBattler) == B_SIDE_PLAYER` (the party is `gPlayerParty`). FireRed's
    /// file always uses `gEnemyParty`.
    fn active_party_is_player(&mut self) -> bool {
        if self.firered() {
            return false;
        }
        let active = self.get(self.active_battler());
        self.get_battler_side(active) as u32 == B_SIDE_PLAYER
    }

    /// The ability of a party mon (`MON_DATA_ABILITY_NUM` picks `gSpeciesInfo[species].abilities`).
    fn party_mon_ability(&mut self, mon: u32, species: u16) -> u8 {
        if self.get_mon_data(mon, MON_DATA_ABILITY_NUM) != 0 {
            self.get(self.species_info(species as usize).abilities(1))
        } else {
            self.get(self.species_info(species as usize).abilities(0))
        }
    }

    // --- The switching checks --------------------------------------------------------------------

    /// The position of the battler the switching checks look at: `BATTLE_OPPOSITE(position)`
    /// (Emerald), `B_POSITION_PLAYER_LEFT` (FireRed).
    fn ai_opposing_position(&mut self, active: u8) -> u8 {
        if self.firered() {
            return B_POSITION_PLAYER_LEFT as u8;
        }
        self.get_battler_position(active) ^ BIT_SIDE as u8
    }

    /// `static bool8 ShouldSwitchIfPerishSong(void)` (battle_ai_switch_items.c:20)
    pub fn should_switch_if_perish_song(&mut self) -> bool {
        let a = self.get(self.active_battler());
        if self.get(self.statuses3(a as usize)) & STATUS3_PERISH_SONG != 0 && self.get(self.disable_structs(a as usize).perish_song_timer()) == 0 {
            self.set_ai_mon_to_switch_into(a, PARTY_SIZE as u8);
            self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
            true
        } else {
            false
        }
    }

    /// `static bool8 ShouldSwitchIfWonderGuard(void)` (battle_ai_switch_items.c:35)
    pub fn should_switch_if_wonder_guard(&mut self) -> bool {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
            return false;
        }

        let active = self.get(self.active_battler());
        let opposing_position = self.ai_opposing_position(active);

        let ob = self.get_battler_at_position(opposing_position);
        if self.get(self.battle_mons(ob as usize).ability()) as u32 != ABILITY_WONDER_GUARD {
            return false;
        }

        // Check if Pokemon has a super effective move.
        let opposing_battler = self.get_battler_at_position(opposing_position) as usize;
        for i in 0..MAX_MON_MOVES as usize {
            let mv = self.get(self.battle_mons(active as usize).moves(i));
            if mv as u32 == MOVE_NONE {
                continue;
            }

            let sp = self.get(self.battle_mons(opposing_battler).species());
            let ab = self.get(self.battle_mons(opposing_battler).ability());
            let move_flags = self.ai_type_calc(mv, sp, ab);
            if move_flags as u32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                return false;
            }
        }

        // Get party information.
        let (first_id, last_id) = self.ai_party_range(active);
        let player = self.active_party_is_player();

        // Find a Pokemon in the party that has a super effective move.
        let egg = self.e.species_egg as u32;
        for i in first_id..last_id {
            let mon = self.party_mon_addr(player, i as usize);
            if self.get_mon_data(mon, MON_DATA_HP) == 0 {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == SPECIES_NONE {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == egg {
                continue;
            }
            if i == self.get(self.battler_party_indexes(active as usize)) as i32 {
                continue;
            }

            self.get_mon_data(mon, MON_DATA_SPECIES); // Unused return value.
            self.get_mon_data(mon, MON_DATA_ABILITY_NUM); // Unused return value.

            let opposing_battler = self.get_battler_at_position(opposing_position) as usize;
            for j in 0..MAX_MON_MOVES {
                let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + j) as u16;
                if mv as u32 == MOVE_NONE {
                    continue;
                }

                let sp = self.get(self.battle_mons(opposing_battler).species());
                let ab = self.get(self.battle_mons(opposing_battler).ability());
                let move_flags = self.ai_type_calc(mv, sp, ab);
                if move_flags as u32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 && self.random("ShouldSwitchIfWonderGuard") % 3 < 2 {
                    // We found a mon.
                    self.set_ai_mon_to_switch_into(active, i as u8);
                    self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
                    return true;
                }
            }
        }

        false // There is not a single Pokemon in the party that has a super effective move against a mon with Wonder Guard.
    }

    /// `static bool8 FindMonThatAbsorbsOpponentsMove(void)` (battle_ai_switch_items.c:119)
    pub fn find_mon_that_absorbs_opponents_move(&mut self) -> bool {
        if self.has_super_effective_move_against_opponents(true) && self.random("FindMonThatAbsorbsOpponentsMove") % 3 != 0 {
            return false;
        }
        let active = self.get(self.active_battler());
        let last = self.get(self.last_landed_moves(active as usize));
        if last as u32 == MOVE_NONE {
            return false;
        }
        if last as u32 == MOVE_UNAVAILABLE {
            return false;
        }
        if self.get(self.battle_moves(last as usize).power()) == 0 {
            return false;
        }

        let (battler_in1, battler_in2) = self.ai_battlers_in();

        let ty = self.get(self.battle_moves(last as usize).type_()) as u32;
        let absorbing_type_ability: u8 = if ty == TYPE_FIRE {
            ABILITY_FLASH_FIRE as u8
        } else if ty == TYPE_WATER {
            ABILITY_WATER_ABSORB as u8
        } else if ty == TYPE_ELECTRIC {
            ABILITY_VOLT_ABSORB as u8
        } else {
            return false;
        };

        if self.get(self.battle_mons(active as usize).ability()) == absorbing_type_ability {
            return false;
        }

        let (first_id, last_id) = self.ai_party_range(active);
        let player = self.active_party_is_player();

        let egg = self.e.species_egg as u32;
        for i in first_id..last_id {
            let mon = self.party_mon_addr(player, i as usize);

            if self.get_mon_data(mon, MON_DATA_HP) == 0 {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == SPECIES_NONE {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == egg {
                continue;
            }
            if i == self.get(self.battler_party_indexes(battler_in1 as usize)) as i32 {
                continue;
            }
            if i == self.get(self.battler_party_indexes(battler_in2 as usize)) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in1) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in2) as i32 {
                continue;
            }

            let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
            let mon_ability = self.party_mon_ability(mon, species);

            if absorbing_type_ability == mon_ability && self.random("FindMonThatAbsorbsOpponentsMove") & 1 != 0 {
                // we found a mon.
                self.set_ai_mon_to_switch_into(active, i as u8);
                self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
                return true;
            }
        }

        false
    }

    /// `static bool8 ShouldSwitchIfNaturalCure(void)` (battle_ai_switch_items.c:218)
    pub fn should_switch_if_natural_cure(&mut self) -> bool {
        let a = self.get(self.active_battler());
        let m = self.battle_mons(a as usize);
        if self.get(m.status1()) & STATUS1_SLEEP == 0 {
            return false;
        }
        if self.get(m.ability()) as u32 != ABILITY_NATURAL_CURE {
            return false;
        }
        if (self.get(m.hp()) as i32) < self.get(m.max_hp()) as i32 / 2 {
            return false;
        }

        let last = self.get(self.last_landed_moves(a as usize));
        if (last as u32 == MOVE_NONE || last as u32 == MOVE_UNAVAILABLE) && self.random("ShouldSwitchIfNaturalCure") & 1 != 0 {
            self.set_ai_mon_to_switch_into(a, PARTY_SIZE as u8);
            self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
            return true;
        } else if self.get(self.battle_moves(last as usize).power()) == 0 && self.random("ShouldSwitchIfNaturalCure") & 1 != 0 {
            self.set_ai_mon_to_switch_into(a, PARTY_SIZE as u8);
            self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
            return true;
        }

        if self.find_mon_with_flags_and_super_effective(MOVE_RESULT_DOESNT_AFFECT_FOE as u8, 1) {
            return true;
        }
        if self.find_mon_with_flags_and_super_effective(MOVE_RESULT_NOT_VERY_EFFECTIVE as u8, 1) {
            return true;
        }

        if self.random("ShouldSwitchIfNaturalCure") & 1 != 0 {
            let a = self.get(self.active_battler());
            self.set_ai_mon_to_switch_into(a, PARTY_SIZE as u8);
            self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
            return true;
        }

        false
    }

    /// The move loop of `HasSuperEffectiveMoveAgainstOpponents` against one opposing battler:
    /// `TRUE` to return it.
    fn has_super_effective_move_against(&mut self, opposing_battler: u8, no_rng: bool) -> bool {
        let active = self.get(self.active_battler()) as usize;
        for i in 0..MAX_MON_MOVES as usize {
            let mv = self.get(self.battle_mons(active).moves(i));
            if mv as u32 == MOVE_NONE {
                continue;
            }

            let sp = self.get(self.battle_mons(opposing_battler as usize).species());
            let ab = self.get(self.battle_mons(opposing_battler as usize).ability());
            let move_flags = self.ai_type_calc(mv, sp, ab);
            if move_flags as u32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                if no_rng {
                    return true;
                }
                if self.random("HasSuperEffectiveMoveAgainstOpponents") % 10 != 0 {
                    return true;
                }
            }
        }
        false
    }

    /// `static bool8 HasSuperEffectiveMoveAgainstOpponents(bool8 noRng)` (battle_ai_switch_items.c:258)
    pub fn has_super_effective_move_against_opponents(&mut self, no_rng: bool) -> bool {
        let active = self.get(self.active_battler());
        let opposing_position = self.ai_opposing_position(active);
        let mut opposing_battler = self.get_battler_at_position(opposing_position);

        if self.get(self.absent_battler_flags()) as u32 & self.bit_table(opposing_battler as u32) == 0 {
            if self.has_super_effective_move_against(opposing_battler, no_rng) {
                return true;
            }
        }
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
            return false;
        }

        opposing_battler = self.get_battler_at_position(opposing_position ^ BIT_FLANK as u8);

        if self.get(self.absent_battler_flags()) as u32 & self.bit_table(opposing_battler as u32) == 0 {
            if self.has_super_effective_move_against(opposing_battler, no_rng) {
                return true;
            }
        }

        false
    }

    /// `static bool8 AreStatsRaised(void)` (battle_ai_switch_items.c:314)
    pub fn are_stats_raised(&mut self) -> bool {
        let mut buffed_stats_value: u8 = 0;
        let a = self.get(self.active_battler()) as usize;

        for i in 0..NUM_BATTLE_STATS as usize {
            let s = self.get(self.battle_mons(a).stat_stages(i)) as i32;
            if s > DEFAULT_STAT_STAGE as i32 {
                buffed_stats_value = (buffed_stats_value as i32 + (s - DEFAULT_STAT_STAGE as i32)) as u8;
            }
        }

        buffed_stats_value > 3
    }

    /// `static bool8 FindMonWithFlagsAndSuperEffective(u8 flags, u8 moduloPercent)` (battle_ai_switch_items.c:328)
    pub fn find_mon_with_flags_and_super_effective(&mut self, flags: u8, modulo_percent: u8) -> bool {
        let active = self.get(self.active_battler());
        let last = self.get(self.last_landed_moves(active as usize));
        if last as u32 == MOVE_NONE {
            return false;
        }
        if last as u32 == MOVE_UNAVAILABLE {
            return false;
        }
        if self.get(self.last_hit_by(active as usize)) == 0xFF {
            return false;
        }
        if self.get(self.battle_moves(last as usize).power()) == 0 {
            return false;
        }

        let (mut battler_in1, battler_in2) = self.ai_battlers_in();

        let (first_id, last_id) = if self.emerald() && self.get(self.battle_type_flags()) & (em::BATTLE_TYPE_TWO_OPPONENTS | em::BATTLE_TYPE_TOWER_LINK_MULTI) != 0 {
            if (active as u32 & BIT_FLANK) == 0 {
                (0, PARTY_SIZE as i32 / 2)
            } else {
                (PARTY_SIZE as i32 / 2, PARTY_SIZE as i32)
            }
        } else {
            (0, PARTY_SIZE as i32)
        };

        let player = self.active_party_is_player();

        let egg = self.e.species_egg as u32;
        for i in first_id..last_id {
            let mon = self.party_mon_addr(player, i as usize);

            if self.get_mon_data(mon, MON_DATA_HP) == 0 {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == SPECIES_NONE {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == egg {
                continue;
            }
            if i == self.get(self.battler_party_indexes(battler_in1 as usize)) as i32 {
                continue;
            }
            if i == self.get(self.battler_party_indexes(battler_in2 as usize)) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in1) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in2) as i32 {
                continue;
            }

            let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
            let mon_ability = self.party_mon_ability(mon, species);

            let active = self.get(self.active_battler());
            let last = self.get(self.last_landed_moves(active as usize));
            let move_flags = self.ai_type_calc(last, species, mon_ability);
            if move_flags & flags != 0 {
                battler_in1 = self.get(self.last_hit_by(active as usize));

                for j in 0..MAX_MON_MOVES {
                    let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + j) as u16;
                    if mv == 0 {
                        continue;
                    }

                    let sp = self.get(self.battle_mons(battler_in1 as usize).species());
                    let ab = self.get(self.battle_mons(battler_in1 as usize).ability());
                    let move_flags = self.ai_type_calc(mv, sp, ab);
                    if move_flags as u32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 && self.random("FindMonWithFlagsAndSuperEffective") % modulo_percent as u16 == 0 {
                        let active = self.get(self.active_battler());
                        self.set_ai_mon_to_switch_into(active, i as u8);
                        self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_SWITCH as u8, 0);
                        return true;
                    }
                }
            }
        }

        false
    }

    /// `static bool8 ShouldSwitch(void)` (battle_ai_switch_items.c:429)
    pub fn should_switch(&mut self) -> bool {
        let active = self.get(self.active_battler());
        if self.get(self.battle_mons(active as usize).status2()) & (STATUS2_WRAPPED | STATUS2_ESCAPE_PREVENTION) != 0 {
            return false;
        }
        if self.get(self.statuses3(active as usize)) & STATUS3_ROOTED != 0 {
            return false;
        }
        if self.ability_battle_effects(ABILITYEFFECT_CHECK_OTHER_SIDE as u8, active, ABILITY_SHADOW_TAG as u8, 0, 0) != 0 {
            return false;
        }
        let active = self.get(self.active_battler());
        if self.ability_battle_effects(ABILITYEFFECT_CHECK_OTHER_SIDE as u8, active, ABILITY_ARENA_TRAP as u8, 0, 0) != 0 {
            // Misses the flying type and Levitate check.
            return false;
        }
        // ABILITY_ON_FIELD2 (ABILITYEFFECT_FIELD_SPORT, as the macro has it).
        if self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_MAGNET_PULL as u8, 0, 0) != 0 {
            let active = self.get(self.active_battler());
            if self.is_battler_of_type(active, TYPE_STEEL as u8) {
                return false;
            }
        }
        if self.emerald() && self.get(self.battle_type_flags()) & em::BATTLE_TYPE_ARENA != 0 {
            return false;
        }

        let mut available_to_switch = 0;
        let (battler_in1, battler_in2) = self.ai_battlers_in();

        let active = self.get(self.active_battler());
        let (first_id, last_id) = self.ai_party_range(active);
        let player = self.active_party_is_player();

        let egg = self.e.species_egg as u32;
        for i in first_id..last_id {
            let mon = self.party_mon_addr(player, i as usize);
            if self.get_mon_data(mon, MON_DATA_HP) == 0 {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == SPECIES_NONE {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) == egg {
                continue;
            }
            if i == self.get(self.battler_party_indexes(battler_in1 as usize)) as i32 {
                continue;
            }
            if i == self.get(self.battler_party_indexes(battler_in2 as usize)) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in1) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in2) as i32 {
                continue;
            }

            available_to_switch += 1;
        }

        if available_to_switch == 0 {
            return false;
        }
        if self.should_switch_if_perish_song() {
            return true;
        }
        if self.should_switch_if_wonder_guard() {
            return true;
        }
        if self.find_mon_that_absorbs_opponents_move() {
            return true;
        }
        if self.should_switch_if_natural_cure() {
            return true;
        }
        if self.has_super_effective_move_against_opponents(false) {
            return false;
        }
        if self.are_stats_raised() {
            return false;
        }
        if self.find_mon_with_flags_and_super_effective(MOVE_RESULT_DOESNT_AFFECT_FOE as u8, 2)
            || self.find_mon_with_flags_and_super_effective(MOVE_RESULT_NOT_VERY_EFFECTIVE as u8, 3)
        {
            return true;
        }

        false
    }

    /// `void AI_TrySwitchOrUseItem(void)` (battle_ai_switch_items.c:528; FireRed :358, the same
    /// with FireRed's switch slot, `gEnemyParty` and the battlers at the opponent's positions)
    pub fn ai_try_switch_or_use_item(&mut self) {
        let active = self.get(self.active_battler());
        let battler_identity = self.get_battler_position(active);

        let player = self.active_party_is_player();

        if self.get(self.battle_type_flags()) & BATTLE_TYPE_TRAINER != 0 {
            if self.should_switch() {
                let active = self.get(self.active_battler());
                let slot = self.ai_mon_to_switch_into_slot(active);
                if self.get(slot) as u32 == PARTY_SIZE {
                    let mut mon_to_switch_id = self.get_most_suitable_mon_to_switch_into() as i32;
                    if mon_to_switch_id == PARTY_SIZE as i32 {
                        let (battler_in1, battler_in2);
                        // FireRed: the battlers at B_POSITION_OPPONENT_LEFT (and _RIGHT).
                        let (p1, p2) = if self.firered() {
                            (B_POSITION_OPPONENT_LEFT as u8, B_POSITION_OPPONENT_RIGHT as u8)
                        } else {
                            (battler_identity, battler_identity ^ BIT_FLANK as u8)
                        };
                        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
                            battler_in1 = self.get_battler_at_position(p1);
                            battler_in2 = battler_in1;
                        } else {
                            battler_in1 = self.get_battler_at_position(p1);
                            battler_in2 = self.get_battler_at_position(p2);
                        }

                        let active = self.get(self.active_battler());
                        let (first_id, last_id) = self.ai_party_range(active);

                        mon_to_switch_id = first_id;
                        while mon_to_switch_id < last_id {
                            let mon = self.party_mon_addr(player, mon_to_switch_id as usize);
                            if self.get_mon_data(mon, MON_DATA_HP) == 0
                                || mon_to_switch_id == self.get(self.battler_party_indexes(battler_in1 as usize)) as i32
                                || mon_to_switch_id == self.get(self.battler_party_indexes(battler_in2 as usize)) as i32
                                || mon_to_switch_id == self.mon_to_switch_into(battler_in1) as i32
                                || mon_to_switch_id == self.mon_to_switch_into(battler_in2) as i32
                            {
                                mon_to_switch_id += 1;
                                continue;
                            }

                            break;
                        }
                    }

                    let active = self.get(self.active_battler());
                    self.set_ai_mon_to_switch_into(active, mon_to_switch_id as u8);
                }

                let active = self.get(self.active_battler());
                let slot = self.ai_mon_to_switch_into_slot(active);
                let v = self.get(slot);
                self.set(self.battle_struct().mon_to_switch_into_id(active as usize), v);
                return;
            } else if self.should_use_item() {
                return;
            }
        }

        let active = self.get(self.active_battler());
        self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_USE_MOVE as u8, ((active as u32 ^ BIT_SIDE) << 8) as u16);
    }

    /// `static void ModulateByTypeEffectiveness(u8 atkType, u8 defType1, u8 defType2, u8 *var)` (battle_ai_switch_items.c:605)
    pub fn modulate_by_type_effectiveness(&mut self, atk_type: u8, def_type1: u8, def_type2: u8, var: u32 /* u8 *var (an address) */) {
        let mut i: usize = 0;

        while self.get(self.type_effectiveness(i)) as u32 != TYPE_ENDTABLE {
            let atk = self.get(self.type_effectiveness(i));
            if atk as u32 == TYPE_FORESIGHT {
                i += 3;
                continue;
            } else if atk == atk_type {
                let def = self.get(self.type_effectiveness(i + 1));
                let mult = self.get(self.type_effectiveness(i + 2)) as i32;
                // Check type1.
                if def == def_type1 {
                    let v = self.r8(var) as i32;
                    self.w8(var, (v * mult / TYPE_MUL_NORMAL as i32) as u8);
                }
                // Check type2.
                if def == def_type2 && def_type1 != def_type2 {
                    let v = self.r8(var) as i32;
                    self.w8(var, (v * mult / TYPE_MUL_NORMAL as i32) as u8);
                }
            }
            i += 3;
        }
    }

    /// `u8 GetMostSuitableMonToSwitchInto(void)` (battle_ai_switch_items.c:629; FireRed :428, the
    /// same without the Arena case, with `gEnemyParty` and the battler at `B_POSITION_PLAYER_LEFT`)
    pub fn get_most_suitable_mon_to_switch_into(&mut self) -> u8 {
        let active = self.get(self.active_battler());
        if self.mon_to_switch_into(active) as u32 != PARTY_SIZE {
            return self.mon_to_switch_into(active);
        }
        if self.emerald() && self.get(self.battle_type_flags()) & em::BATTLE_TYPE_ARENA != 0 {
            return (self.get(self.battler_party_indexes(active as usize)) as i32 + 1) as u8;
        }

        let opposing_battler: u8;
        let (battler_in1, battler_in2);
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 {
            let (b1, b2) = self.ai_battlers_in();
            battler_in1 = b1;
            battler_in2 = b2;

            // UB: It considers the opponent only player's side even though it can battle alongside player.
            let mut ob = (self.random("GetMostSuitableMonToSwitchInto") as u32 & BIT_FLANK) as u8;
            if self.get(self.absent_battler_flags()) as u32 & self.bit_table(ob as u32) != 0 {
                ob ^= BIT_FLANK as u8;
            }
            opposing_battler = ob;
        } else {
            let p = self.ai_opposing_position(active);
            opposing_battler = self.get_battler_at_position(p);
            battler_in1 = active;
            battler_in2 = active;
        }

        let (first_id, last_id) = self.ai_party_range(active);
        let player = self.active_party_is_player();

        let mut invalid_mons: u8 = 0;
        // `u8 bestDmg` (not BUGFIX).
        let mut best_dmg: u8;
        let mut best_mon_id: u8;

        while invalid_mons as u32 != (1 << PARTY_SIZE) - 1 {
            // All mons are invalid.
            best_dmg = TYPE_MUL_NO_EFFECT as u8;
            best_mon_id = PARTY_SIZE as u8;
            // Find the mon whose type is the most suitable offensively.
            for i in first_id..last_id {
                let mon = self.party_mon_addr(player, i as usize);
                let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
                if species as u32 != SPECIES_NONE
                    && self.get_mon_data(mon, MON_DATA_HP) != 0
                    && self.bit_table(i as u32) & invalid_mons as u32 == 0
                    && self.get(self.battler_party_indexes(battler_in1 as usize)) as i32 != i
                    && self.get(self.battler_party_indexes(battler_in2 as usize)) as i32 != i
                    && i != self.mon_to_switch_into(battler_in1) as i32
                    && i != self.mon_to_switch_into(battler_in2) as i32
                {
                    let type1 = self.get(self.species_info(species as usize).types(0));
                    let type2 = self.get(self.species_info(species as usize).types(1));
                    let type_dmg = self.tmp_u8(TYPE_MUL_NORMAL as u8);
                    let ot1 = self.get(self.battle_mons(opposing_battler as usize).type1());
                    self.modulate_by_type_effectiveness(ot1, type1, type2, type_dmg);
                    let ot2 = self.get(self.battle_mons(opposing_battler as usize).type2());
                    self.modulate_by_type_effectiveness(ot2, type1, type2, type_dmg);

                    /* Possible bug: this comparison gives the type that takes the most damage, when
                    a "good" AI would want to select the type that takes the least damage. Unknown if this
                    is a legitimate mistake or if it's an intentional, if weird, design choice */
                    let td = self.r8(type_dmg);
                    if best_dmg < td {
                        best_dmg = td;
                        best_mon_id = i as u8;
                    }
                } else {
                    invalid_mons |= self.bit_table(i as u32) as u8;
                }
            }

            // Ok, we know the mon has the right typing but does it have at least one super effective move?
            if best_mon_id as u32 != PARTY_SIZE {
                let mon = self.party_mon_addr(player, best_mon_id as usize);
                let mut i = 0;
                while i < MAX_MON_MOVES {
                    let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + i) as u16;
                    if mv as u32 != MOVE_NONE {
                        let active = self.get(self.active_battler());
                        if self.type_calc(mv, active, opposing_battler) as u32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                            break;
                        }
                    }
                    i += 1;
                }

                if i != MAX_MON_MOVES {
                    return best_mon_id; // Has both the typing and at least one super effective move.
                }

                invalid_mons |= self.bit_table(best_mon_id as u32) as u8; // Sorry buddy, we want something better.
            } else {
                invalid_mons = ((1 << PARTY_SIZE) - 1) as u8; // No viable mon to switch.
            }
        }

        self.set(self.dynamic_base_power(), 0);
        self.set(self.battle_struct().dynamic_move_type(), 0);
        self.set(self.battle_scripting().dmg_multiplier(), 1);
        self.set(self.move_result_flags(), 0);
        self.set(self.crit_multiplier(), 1);
        best_dmg = 0;
        best_mon_id = PARTY_SIZE as u8;

        // If we couldn't find the best mon in terms of typing, find the one that deals most damage.
        for i in first_id..last_id {
            let mon = self.party_mon_addr(player, i as usize);
            if self.get_mon_data(mon, MON_DATA_SPECIES) as u16 as u32 == SPECIES_NONE {
                continue;
            }
            if self.get_mon_data(mon, MON_DATA_HP) == 0 {
                continue;
            }
            if self.get(self.battler_party_indexes(battler_in1 as usize)) as i32 == i {
                continue;
            }
            if self.get(self.battler_party_indexes(battler_in2 as usize)) as i32 == i {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in1) as i32 {
                continue;
            }
            if i == self.mon_to_switch_into(battler_in2) as i32 {
                continue;
            }

            for j in 0..MAX_MON_MOVES {
                let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + j) as u16;
                self.set(self.battle_move_damage(), 0);
                if mv as u32 != MOVE_NONE && self.get(self.battle_moves(mv as usize).power()) != 1 {
                    let active = self.get(self.active_battler());
                    self.ai_calc_dmg(active, opposing_battler);
                    let active = self.get(self.active_battler());
                    self.type_calc(mv, active, opposing_battler);
                }
                let d = self.get(self.battle_move_damage());
                if (best_dmg as i32) < d {
                    best_dmg = d as u8;
                    best_mon_id = i as u8;
                }
            }
        }

        best_mon_id
    }

    /// `static u8 GetAI_ItemType(u8 itemId, const u8 *itemEffect)` (battle_ai_switch_items.c:792).
    /// Not in the generated stubs (its C line has a trailing comment).
    fn get_ai_item_type(&mut self, item_id: u8, item_effect: u32) -> u8 {
        let e = |b: &Self, i: u32| b.r8(item_effect + i) as u32;
        if item_id as u32 == ITEM_FULL_RESTORE {
            AI_ITEM_FULL_RESTORE as u8
        } else if e(self, 4) & ITEM4_HEAL_HP != 0 {
            AI_ITEM_HEAL_HP as u8
        } else if e(self, 3) & ITEM3_STATUS_ALL != 0 {
            AI_ITEM_CURE_CONDITION as u8
        } else if e(self, 0) & (ITEM0_DIRE_HIT | ITEM0_X_ATTACK) != 0 || e(self, 1) != 0 || e(self, 2) != 0 {
            AI_ITEM_X_STAT as u8
        } else if e(self, 3) & ITEM3_GUARD_SPEC != 0 {
            em::AI_ITEM_GUARD_SPEC as u8
        } else {
            AI_ITEM_NOT_RECOGNIZABLE as u8
        }
    }

    /// `static bool8 ShouldUseItem(void)` (battle_ai_switch_items.c:808; FireRed :562, the same
    /// without the in-game partner case, with `gEnemyParty`; its `AI_itemFlags` literals are
    /// Emerald's bits)
    pub fn should_use_item(&mut self) -> bool {
        let mut valid_mons: u8 = 0;
        let mut should_use = false;

        let active = self.get(self.active_battler());
        if self.emerald() && self.get(self.battle_type_flags()) & em::BATTLE_TYPE_INGAME_PARTNER != 0 && self.get_battler_position(active) as u32 == B_POSITION_PLAYER_RIGHT {
            return false;
        }

        let player = self.active_party_is_player();

        let egg = self.e.species_egg as u32;
        for i in 0..PARTY_SIZE as usize {
            let mon = self.party_mon_addr(player, i);
            if self.get_mon_data(mon, MON_DATA_HP) != 0
                && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE
                && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != egg
            {
                valid_mons = valid_mons.wrapping_add(1);
            }
        }

        for i in 0..MAX_TRAINER_ITEMS as i32 {
            let h = self.ai_history();
            if i != 0 && valid_mons as i32 > (self.get(h.items_no()) as i32 - i) + 1 {
                continue;
            }
            let item = self.get(h.trainer_items(i as usize));
            if item as u32 == ITEM_NONE {
                continue;
            }
            let table = self.sym_addr("gItemEffectTable");
            let entry = table.wrapping_add((4 * (item as i32 - ITEM_POTION as i32)) as u32);
            if self.r32(entry) == 0 {
                continue;
            }

            let item_effects = if item as u32 == ITEM_ENIGMA_BERRY {
                // gSaveBlock1Ptr->enigmaBerry.itemEffect
                self.unsupported("ShouldUseItem: a trainer's Enigma Berry (gSaveBlock1Ptr->enigmaBerry.itemEffect)")
            } else {
                self.r32(entry)
            };

            let active = self.get(self.active_battler());
            let half = active as usize / 2;
            let ty = self.get_ai_item_type(item as u8, item_effects);
            self.set(self.battle_struct().ai_item_type(half), ty);

            let m = self.battle_mons(active as usize);
            let flags_loc = self.battle_struct().ai_item_flags(half);
            let ef = |b: &Self, i: u32| b.r8(item_effects + i) as u32;
            let it = self.get(self.battle_struct().ai_item_type(half)) as u32;
            match it {
                AI_ITEM_FULL_RESTORE => {
                    'c: {
                        if self.get(m.hp()) >= self.get(m.max_hp()) / 4 {
                            break 'c;
                        }
                        if self.get(m.hp()) == 0 {
                            break 'c;
                        }
                        should_use = true;
                    }
                }
                AI_ITEM_HEAL_HP => {
                    'c: {
                        let param_offset = self.get_item_effect_param_offset(item, 4, ITEM4_HEAL_HP as u8);
                        if param_offset == 0 {
                            break 'c;
                        }
                        if self.get(m.hp()) == 0 {
                            break 'c;
                        }
                        let hp = self.get(m.hp()) as i32;
                        let max = self.get(m.max_hp()) as i32;
                        if hp < max / 4 || max - hp > self.r8(item_effects + param_offset as u32) as i32 {
                            should_use = true;
                        }
                    }
                }
                AI_ITEM_CURE_CONDITION => {
                    self.set(flags_loc, 0);
                    let s1 = self.get(m.status1());
                    if ef(self, 3) & ITEM3_SLEEP != 0 && s1 & STATUS1_SLEEP != 0 {
                        self.update(flags_loc, |x| x | (1 << AI_HEAL_SLEEP));
                        should_use = true;
                    }
                    if ef(self, 3) & ITEM3_POISON != 0 && (s1 & STATUS1_POISON != 0 || s1 & STATUS1_TOXIC_POISON != 0) {
                        self.update(flags_loc, |x| x | (1 << AI_HEAL_POISON));
                        should_use = true;
                    }
                    if ef(self, 3) & ITEM3_BURN != 0 && s1 & STATUS1_BURN != 0 {
                        self.update(flags_loc, |x| x | (1 << AI_HEAL_BURN));
                        should_use = true;
                    }
                    if ef(self, 3) & ITEM3_FREEZE != 0 && s1 & STATUS1_FREEZE != 0 {
                        self.update(flags_loc, |x| x | (1 << AI_HEAL_FREEZE));
                        should_use = true;
                    }
                    if ef(self, 3) & ITEM3_PARALYSIS != 0 && s1 & STATUS1_PARALYSIS != 0 {
                        self.update(flags_loc, |x| x | (1 << AI_HEAL_PARALYSIS));
                        should_use = true;
                    }
                    if ef(self, 3) & ITEM3_CONFUSION != 0 && self.get(m.status2()) & STATUS2_CONFUSION != 0 {
                        self.update(flags_loc, |x| x | (1 << AI_HEAL_CONFUSION));
                        should_use = true;
                    }
                }
                AI_ITEM_X_STAT => {
                    'c: {
                        self.set(flags_loc, 0);
                        if self.get(self.disable_structs(active as usize).is_first_turn()) == 0 {
                            break 'c;
                        }
                        if ef(self, 0) & ITEM0_X_ATTACK != 0 {
                            self.update(flags_loc, |x| x | (1 << em::AI_X_ATTACK));
                        }
                        if ef(self, 1) & ITEM1_X_DEFEND != 0 {
                            self.update(flags_loc, |x| x | (1 << em::AI_X_DEFEND));
                        }
                        if ef(self, 1) & ITEM1_X_SPEED != 0 {
                            self.update(flags_loc, |x| x | (1 << em::AI_X_SPEED));
                        }
                        if ef(self, 2) & ITEM2_X_SPATK != 0 {
                            self.update(flags_loc, |x| x | (1 << em::AI_X_SPATK));
                        }
                        if ef(self, 2) & ITEM2_X_ACCURACY != 0 {
                            self.update(flags_loc, |x| x | (1 << em::AI_X_ACCURACY));
                        }
                        if ef(self, 0) & ITEM0_DIRE_HIT != 0 {
                            self.update(flags_loc, |x| x | (1 << em::AI_DIRE_HIT));
                        }
                        should_use = true;
                    }
                }
                em::AI_ITEM_GUARD_SPEC => {
                    let battler_side = self.get_battler_side(active);
                    if self.get(self.disable_structs(active as usize).is_first_turn()) != 0 && self.get(self.side_timers(battler_side as usize).mist_timer()) == 0 {
                        should_use = true;
                    }
                }
                AI_ITEM_NOT_RECOGNIZABLE => return false,
                _ => {}
            }

            if should_use {
                self.btl_controller_emit_two_return_values(BUFFER_B as u8, B_ACTION_USE_ITEM as u8, 0);
                let active = self.get(self.active_battler());
                // `chosenItem` is a u8 array: the item is truncated.
                self.set(self.battle_struct().chosen_item((active as usize / 2) * 2), item as u8);
                let h = self.ai_history();
                self.set(h.trainer_items(i as usize), ITEM_NONE as u16);
                return should_use;
            }
        }

        false
    }
}
