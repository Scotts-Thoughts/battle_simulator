//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;
#[allow(unused_imports)]
use crate::consts::emerald as em;
#[allow(unused_imports)]
use crate::misc::*;

impl<'e> Battle<'e> {
    /// `void ZeroBoxMonData(struct BoxPokemon *boxMon)` (pokemon.c:2160)
    #[allow(unused_variables)]
    pub fn zero_box_mon_data(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        self.unsupported("ZeroBoxMonData is not ported")
    }

    /// `void ZeroMonData(struct Pokemon *mon)` (pokemon.c:2168)
    #[allow(unused_variables)]
    pub fn zero_mon_data(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        self.unsupported("ZeroMonData is not ported")
    }

    /// `void ZeroPlayerPartyMons(void)` (pokemon.c:2186)
    #[allow(unused_variables)]
    pub fn zero_player_party_mons(&mut self) {
        self.unsupported("ZeroPlayerPartyMons is not ported")
    }

    /// `void ZeroEnemyPartyMons(void)` (pokemon.c:2193)
    #[allow(unused_variables)]
    pub fn zero_enemy_party_mons(&mut self) {
        self.unsupported("ZeroEnemyPartyMons is not ported")
    }

    /// `void CreateMon(struct Pokemon *mon, u16 species, u8 level, u8 fixedIV, u8 hasFixedPersonality, u32 fixedPersonality, u8 otIdType, u32 fixedOtId)` (pokemon.c:2200)
    #[allow(unused_variables)]
    pub fn create_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, fixed_iv: u8, has_fixed_personality: u8, fixed_personality: u32, ot_id_type: u8, fixed_ot_id: u32) {
        self.unsupported("CreateMon is not ported")
    }

    /// `void CreateBoxMon(struct BoxPokemon *boxMon, u16 species, u8 level, u8 fixedIV, u8 hasFixedPersonality, u32 fixedPersonality, u8 otIdType, u32 fixedOtId)` (pokemon.c:2211)
    #[allow(unused_variables)]
    pub fn create_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, species: u16, level: u8, fixed_iv: u8, has_fixed_personality: u8, fixed_personality: u32, ot_id_type: u8, fixed_ot_id: u32) {
        self.unsupported("CreateBoxMon is not ported")
    }

    /// `void CreateMonWithNature(struct Pokemon *mon, u16 species, u8 level, u8 fixedIV, u8 nature)` (pokemon.c:2310)
    #[allow(unused_variables)]
    pub fn create_mon_with_nature(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, fixed_iv: u8, nature: u8) {
        self.unsupported("CreateMonWithNature is not ported")
    }

    /// `void CreateMonWithGenderNatureLetter(struct Pokemon *mon, u16 species, u8 level, u8 fixedIV, u8 gender, u8 nature, u8 unownLetter)` (pokemon.c:2323)
    #[allow(unused_variables)]
    pub fn create_mon_with_gender_nature_letter(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, fixed_iv: u8, gender: u8, nature: u8, unown_letter: u8) {
        self.unsupported("CreateMonWithGenderNatureLetter is not ported")
    }

    /// `void CreateMaleMon(struct Pokemon *mon, u16 species, u8 level)` (pokemon.c:2354)
    #[allow(unused_variables)]
    pub fn create_male_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8) {
        self.unsupported("CreateMaleMon is not ported")
    }

    /// `void CreateMonWithIVsPersonality(struct Pokemon *mon, u16 species, u8 level, u32 ivs, u32 personality)` (pokemon.c:2368)
    #[allow(unused_variables)]
    pub fn create_mon_with_i_vs_personality(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, ivs: u32, personality: u32) {
        self.unsupported("CreateMonWithIVsPersonality is not ported")
    }

    /// `void CreateMonWithIVsOTID(struct Pokemon *mon, u16 species, u8 level, u8 *ivs, u32 otId)` (pokemon.c:2375)
    #[allow(unused_variables)]
    pub fn create_mon_with_i_vs_otid(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, ivs: u32 /* u8 *ivs (an address) */, ot_id: u32) {
        self.unsupported("CreateMonWithIVsOTID is not ported")
    }

    /// `void CreateMonWithEVSpread(struct Pokemon *mon, u16 species, u8 level, u8 fixedIV, u8 evSpread)` (pokemon.c:2387)
    #[allow(unused_variables)]
    pub fn create_mon_with_ev_spread(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, fixed_iv: u8, ev_spread: u8) {
        self.unsupported("CreateMonWithEVSpread is not ported")
    }

    /// `void CreateBattleTowerMon(struct Pokemon *mon, struct BattleTowerPokemon *src)` (pokemon.c:2419)
    #[allow(unused_variables)]
    pub fn create_battle_tower_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, src: u32 /* struct BattleTowerPokemon *src (an address) */) {
        self.unsupported("CreateBattleTowerMon is not ported")
    }

    /// `void CreateBattleTowerMon_HandleLevel(struct Pokemon *mon, struct BattleTowerPokemon *src, bool8 lvl50)` (pokemon.c:2473)
    #[allow(unused_variables)]
    pub fn create_battle_tower_mon_handle_level(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, src: u32 /* struct BattleTowerPokemon *src (an address) */, lvl50: bool) {
        self.unsupported("CreateBattleTowerMon_HandleLevel is not ported")
    }

    /// `void CreateApprenticeMon(struct Pokemon *mon, const struct Apprentice *src, u8 monId)` (pokemon.c:2535)
    #[allow(unused_variables)]
    pub fn create_apprentice_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, src: u32 /* struct Apprentice *src (an address) */, mon_id: u8) {
        self.unsupported("CreateApprenticeMon is not ported")
    }

    /// `void CreateMonWithEVSpreadNatureOTID(struct Pokemon *mon, u16 species, u8 level, u8 nature, u8 fixedIV, u8 evSpread, u32 otId)` (pokemon.c:2567)
    #[allow(unused_variables)]
    pub fn create_mon_with_ev_spread_nature_otid(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, nature: u8, fixed_iv: u8, ev_spread: u8, ot_id: u32) {
        self.unsupported("CreateMonWithEVSpreadNatureOTID is not ported")
    }

    /// `void ConvertPokemonToBattleTowerPokemon(struct Pokemon *mon, struct BattleTowerPokemon *dest)` (pokemon.c:2601)
    #[allow(unused_variables)]
    pub fn convert_pokemon_to_battle_tower_pokemon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, dest: u32 /* struct BattleTowerPokemon *dest (an address) */) {
        self.unsupported("ConvertPokemonToBattleTowerPokemon is not ported")
    }

    /// `static void CreateEventMon(struct Pokemon *mon, u16 species, u8 level, u8 fixedIV, u8 hasFixedPersonality, u32 fixedPersonality, u8 otIdType, u32 fixedOtId)` (pokemon.c:2638)
    #[allow(unused_variables)]
    pub fn create_event_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, species: u16, level: u8, fixed_iv: u8, has_fixed_personality: u8, fixed_personality: u32, ot_id_type: u8, fixed_ot_id: u32) {
        self.unsupported("CreateEventMon is not ported")
    }

    /// `bool8 ShouldIgnoreDeoxysForm(u8 caseId, u8 battlerId)` (pokemon.c:2647)
    #[allow(unused_variables)]
    pub fn should_ignore_deoxys_form(&mut self, case_id: u8, battler_id: u8) -> bool {
        match case_id {
            1 => {
                // Player's side in battle
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI == 0 {
                    return false;
                }
                if self.get(self.main().in_battle()) == 0 {
                    return false;
                }
                let mp = self.get_multiplayer_id();
                if self.get(self.link_players(mp as usize).id()) == battler_id as u16 {
                    return false;
                }
            }
            2 | 4 => {}
            3 => {
                // Summary Screen
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI == 0 {
                    return false;
                }
                if self.get(self.main().in_battle()) == 0 {
                    return false;
                }
                if battler_id == 1 || battler_id == 4 || battler_id == 5 {
                    return true;
                }
                return false;
            }
            5 => {
                // In move animation, e.g. in Role Play or Snatch
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0 {
                    if self.get(self.main().in_battle()) == 0 {
                        return false;
                    }
                    if self.get(self.battle_type_flags()) & BATTLE_TYPE_MULTI != 0 {
                        let mp = self.get_multiplayer_id();
                        if self.get(self.link_players(mp as usize).id()) == battler_id as u16 {
                            return false;
                        }
                    } else if self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8 {
                        return false;
                    }
                } else {
                    if self.get(self.main().in_battle()) == 0 {
                        return false;
                    }
                    if self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8 {
                        return false;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// `static u16 GetDeoxysStat(struct Pokemon *mon, s32 statId)` (pokemon.c:2703)
    #[allow(unused_variables)]
    pub fn get_deoxys_stat(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, stat_id: i32) -> u16 {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK_IN_BATTLE != 0 || self.get_mon_data(mon, MON_DATA_SPECIES) != SPECIES_DEOXYS {
            return 0;
        }
        let iv_val = self.get_mon_data(mon, (MON_DATA_HP_IV as i32 + stat_id) as u32) as i32;
        let ev_val = self.get_mon_data(mon, (MON_DATA_HP_EV as i32 + stat_id) as u32) as i32;
        let base = self.r16(self.sym_addr_in("sDeoxysBaseStats", "pokemon.o") + 2 * stat_id as u32) as i32;
        let level = self.get(self.pmon(mon).level()) as i32;
        let mut stat_value = (((base * 2 + iv_val + ev_val / 4) * level) / 100 + 5) as u16;
        let nature = self.get_nature(mon);
        stat_value = self.modify_stat_by_nature(nature, stat_value, stat_id as u8);
        stat_value
    }

    /// `void SetDeoxysStats(void)` (pokemon.c:2720)
    #[allow(unused_variables)]
    pub fn set_deoxys_stats(&mut self) {
        for i in 0..PARTY_SIZE as usize {
            let mon = self.player_party(i).addr;
            if self.get_mon_data(mon, MON_DATA_SPECIES) != SPECIES_DEOXYS {
                continue;
            }
            for field in [MON_DATA_ATK, MON_DATA_DEF, MON_DATA_SPEED, MON_DATA_SPATK, MON_DATA_SPDEF] {
                let value = self.get_mon_data(mon, field);
                self.set_mon_data_u32(mon, field, value);
            }
        }
    }

    /// `u16 GetUnionRoomTrainerPic(void)` (pokemon.c:2748)
    #[allow(unused_variables)]
    pub fn get_union_room_trainer_pic(&mut self) -> u16 {
        self.unsupported("GetUnionRoomTrainerPic is not ported")
    }

    /// `u16 GetUnionRoomTrainerClass(void)` (pokemon.c:2763)
    #[allow(unused_variables)]
    pub fn get_union_room_trainer_class(&mut self) -> u16 {
        self.unsupported("GetUnionRoomTrainerClass is not ported")
    }

    /// `void CreateEnemyEventMon(void)` (pokemon.c:2778)
    #[allow(unused_variables)]
    pub fn create_enemy_event_mon(&mut self) {
        self.unsupported("CreateEnemyEventMon is not ported")
    }

    /// `static u16 CalculateBoxMonChecksum(struct BoxPokemon *boxMon)` (pokemon.c:2795)
    #[allow(unused_variables)]
    pub fn calculate_box_mon_checksum(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) -> u16 {
        let personality = self.get(self.bmon(box_mon).personality());
        let s0 = self.get_substruct(box_mon, personality, 0);
        let s1 = self.get_substruct(box_mon, personality, 1);
        let s2 = self.get_substruct(box_mon, personality, 2);
        let s3 = self.get_substruct(box_mon, personality, 3);
        let mut checksum: u16 = 0;
        for s in [s0, s1, s2, s3] {
            for i in 0..6 {
                checksum = checksum.wrapping_add(self.r16(s + 2 * i));
            }
        }
        checksum
    }

    /// `void CalculateMonStats(struct Pokemon *mon)` (pokemon.c:2828)
    #[allow(unused_variables)]
    pub fn calculate_mon_stats(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        let old_max_hp = self.get_mon_data(mon, MON_DATA_MAX_HP) as i32;
        let mut current_hp = self.get_mon_data(mon, MON_DATA_HP) as i32;
        let hp_iv = self.get_mon_data(mon, MON_DATA_HP_IV) as i32;
        let hp_ev = self.get_mon_data(mon, MON_DATA_HP_EV) as i32;
        let attack_iv = self.get_mon_data(mon, MON_DATA_ATK_IV) as i32;
        let attack_ev = self.get_mon_data(mon, MON_DATA_ATK_EV) as i32;
        let defense_iv = self.get_mon_data(mon, MON_DATA_DEF_IV) as i32;
        let defense_ev = self.get_mon_data(mon, MON_DATA_DEF_EV) as i32;
        let speed_iv = self.get_mon_data(mon, MON_DATA_SPEED_IV) as i32;
        let speed_ev = self.get_mon_data(mon, MON_DATA_SPEED_EV) as i32;
        let sp_attack_iv = self.get_mon_data(mon, MON_DATA_SPATK_IV) as i32;
        let sp_attack_ev = self.get_mon_data(mon, MON_DATA_SPATK_EV) as i32;
        let sp_defense_iv = self.get_mon_data(mon, MON_DATA_SPDEF_IV) as i32;
        let sp_defense_ev = self.get_mon_data(mon, MON_DATA_SPDEF_EV) as i32;
        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        let level = self.get_level_from_mon_exp(mon) as i32;
        let new_max_hp: i32;

        self.set_mon_data_u32(mon, MON_DATA_LEVEL, level as u32);

        if species as u32 == SPECIES_SHEDINJA {
            new_max_hp = 1;
        } else {
            let n = 2 * self.get(self.species_info(species as usize).base_hp()) as i32 + hp_iv;
            new_max_hp = (((n + hp_ev / 4) * level) / 100) + level + 10;
        }

        let scripting = self.battle_scripting();
        self.set(scripting.level_up_hp(), (new_max_hp - old_max_hp) as u8);
        if self.get(scripting.level_up_hp()) == 0 {
            self.set(scripting.level_up_hp(), 1);
        }

        self.set_mon_data_u32(mon, MON_DATA_MAX_HP, new_max_hp as u32);

        let si = self.species_info(species as usize);
        let stats = [
            (self.get(si.base_attack()), attack_iv, attack_ev, STAT_ATK, MON_DATA_ATK),
            (self.get(si.base_defense()), defense_iv, defense_ev, STAT_DEF, MON_DATA_DEF),
            (self.get(si.base_speed()), speed_iv, speed_ev, STAT_SPEED, MON_DATA_SPEED),
            (self.get(si.base_sp_attack()), sp_attack_iv, sp_attack_ev, STAT_SPATK, MON_DATA_SPATK),
            (self.get(si.base_sp_defense()), sp_defense_iv, sp_defense_ev, STAT_SPDEF, MON_DATA_SPDEF),
        ];
        for (base_stat, iv, ev, stat_index, field) in stats {
            // CALC_STAT
            let mut n: i32 = (((2 * base_stat as i32 + iv + ev / 4) * level) / 100) + 5;
            let nature = self.get_nature(mon);
            n = self.modify_stat_by_nature(nature, n as u16, stat_index as u8) as i32;
            self.set_mon_data_u32(mon, field, n as u32);
        }

        if species as u32 == SPECIES_SHEDINJA {
            if current_hp != 0 || old_max_hp == 0 {
                current_hp = 1;
            } else {
                return;
            }
        } else if current_hp == 0 && old_max_hp == 0 {
            current_hp = new_max_hp;
        } else if current_hp != 0 {
            // The Pomeg berry glitch: currentHP can become <= 0 here.
            current_hp += new_max_hp - old_max_hp;
        } else {
            return;
        }

        self.set_mon_data_u32(mon, MON_DATA_HP, current_hp as u32);
    }

    /// `void BoxMonToMon(const struct BoxPokemon *src, struct Pokemon *dest)` (pokemon.c:2898)
    #[allow(unused_variables)]
    pub fn box_mon_to_mon(&mut self, src: u32 /* struct BoxPokemon *src (an address) */, dest: u32 /* struct Pokemon *dest (an address) */) {
        let size = BoxPokemon::sizeof(self.l) as usize;
        self.memcpy(dest, src, size);
        self.set_mon_data_u32(dest, MON_DATA_STATUS, 0);
        self.set_mon_data_u32(dest, MON_DATA_HP, 0);
        self.set_mon_data_u32(dest, MON_DATA_MAX_HP, 0);
        self.set_mon_data_u32(dest, MON_DATA_MAIL, MAIL_NONE);
        self.calculate_mon_stats(dest);
    }

    /// `u8 GetLevelFromMonExp(struct Pokemon *mon)` (pokemon.c:2910)
    #[allow(unused_variables)]
    pub fn get_level_from_mon_exp(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        let exp = self.get_mon_data(mon, MON_DATA_EXP);
        self.level_from_exp(species, exp)
    }

    /// `u8 GetLevelFromBoxMonExp(struct BoxPokemon *boxMon)` (pokemon.c:2922)
    #[allow(unused_variables)]
    pub fn get_level_from_box_mon_exp(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) -> u8 {
        let species = self.get_box_mon_data(box_mon, MON_DATA_SPECIES) as u16;
        let exp = self.get_box_mon_data(box_mon, MON_DATA_EXP);
        self.level_from_exp(species, exp)
    }

    /// `u16 GiveMoveToMon(struct Pokemon *mon, u16 move)` (pokemon.c:2934)
    #[allow(unused_variables)]
    pub fn give_move_to_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_: u16) -> u16 {
        self.give_move_to_box_mon(mon, move_)
    }

    /// `static u16 GiveMoveToBoxMon(struct BoxPokemon *boxMon, u16 move)` (pokemon.c:2939)
    #[allow(unused_variables)]
    pub fn give_move_to_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, move_: u16) -> u16 {
        for i in 0..MAX_MON_MOVES {
            let existing_move = self.get_box_mon_data(box_mon, MON_DATA_MOVE1 + i) as u16;
            if existing_move == MOVE_NONE as u16 {
                let p = self.tmp_u16(move_);
                self.set_box_mon_data(box_mon, (MON_DATA_MOVE1 + i) as i32, p);
                let pp = self.battle_moves(move_ as usize).pp().addr;
                self.set_box_mon_data(box_mon, (MON_DATA_PP1 + i) as i32, pp);
                return move_;
            }
            if existing_move == move_ {
                return MON_ALREADY_KNOWS_MOVE as u16;
            }
        }
        MON_HAS_MAX_MOVES as u16
    }

    /// `u16 GiveMoveToBattleMon(struct BattlePokemon *mon, u16 move)` (pokemon.c:2957)
    #[allow(unused_variables)]
    pub fn give_move_to_battle_mon(&mut self, mon: u32 /* struct BattlePokemon *mon (an address) */, move_: u16) -> u16 {
        let m = self.bpk(mon);
        for i in 0..MAX_MON_MOVES as usize {
            if self.get(m.moves(i)) == MOVE_NONE as u16 {
                self.set(m.moves(i), move_);
                let pp = self.get(self.battle_moves(move_ as usize).pp());
                self.set(m.pp(i), pp);
                return move_;
            }
        }
        MON_HAS_MAX_MOVES as u16
    }

    /// `void SetMonMoveSlot(struct Pokemon *mon, u16 move, u8 slot)` (pokemon.c:2974)
    #[allow(unused_variables)]
    pub fn set_mon_move_slot(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_: u16, slot: u8) {
        let p = self.tmp_u16(move_);
        self.set_mon_data(mon, (MON_DATA_MOVE1 + slot as u32) as i32, p);
        let pp = self.battle_moves(move_ as usize).pp().addr;
        self.set_mon_data(mon, (MON_DATA_PP1 + slot as u32) as i32, pp);
    }

    /// `void SetBattleMonMoveSlot(struct BattlePokemon *mon, u16 move, u8 slot)` (pokemon.c:2980)
    #[allow(unused_variables)]
    pub fn set_battle_mon_move_slot(&mut self, mon: u32 /* struct BattlePokemon *mon (an address) */, move_: u16, slot: u8) {
        let m = self.bpk(mon);
        self.set(m.moves(slot as usize), move_);
        let pp = self.get(self.battle_moves(move_ as usize).pp());
        self.set(m.pp(slot as usize), pp);
    }

    /// `void GiveMonInitialMoveset(struct Pokemon *mon)` (pokemon.c:2986)
    #[allow(unused_variables)]
    pub fn give_mon_initial_moveset(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        self.unsupported("GiveMonInitialMoveset is not ported")
    }

    /// `void GiveBoxMonInitialMoveset(struct BoxPokemon *boxMon)` (pokemon.c:2991)
    #[allow(unused_variables)]
    pub fn give_box_mon_initial_moveset(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        self.unsupported("GiveBoxMonInitialMoveset is not ported")
    }

    /// `u16 MonTryLearningNewMove(struct Pokemon *mon, bool8 firstMove)` (pokemon.c:3014)
    #[allow(unused_variables)]
    pub fn mon_try_learning_new_move(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, first_move: bool) -> u16 {
        let mut ret_val: u32 = MOVE_NONE;
        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        let level = self.get_mon_data(mon, MON_DATA_LEVEL) as u8;
        let table_id = self.var::<u8>("sLearningMoveTableID");
        let learnset = self.get(self.level_up_learnsets(species as usize));

        // since you can learn more than one move per level the game needs to know whether you
        // decided to learn it or keep the old set to avoid asking you to learn the same move over
        // and over again
        if first_move {
            self.set(table_id, 0);
            while (self.r16(learnset + 2 * self.get(table_id) as u32) as u32 & LEVEL_UP_MOVE_LV) != ((level as u32) << 9) {
                self.update(table_id, |v| v.wrapping_add(1));
                if self.r16(learnset + 2 * self.get(table_id) as u32) as u32 == LEVEL_UP_END {
                    return MOVE_NONE as u16;
                }
            }
        }

        if (self.r16(learnset + 2 * self.get(table_id) as u32) as u32 & LEVEL_UP_MOVE_LV) == ((level as u32) << 9) {
            let m = (self.r16(learnset + 2 * self.get(table_id) as u32) as u32 & LEVEL_UP_MOVE_ID) as u16;
            self.set(self.move_to_learn(), m);
            self.update(table_id, |v| v.wrapping_add(1));
            let to_learn = self.get(self.move_to_learn());
            ret_val = self.give_move_to_mon(mon, to_learn) as u32;
        }

        ret_val as u16
    }

    /// `void DeleteFirstMoveAndGiveMoveToMon(struct Pokemon *mon, u16 move)` (pokemon.c:3046)
    #[allow(unused_variables)]
    pub fn delete_first_move_and_give_move_to_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_: u16) {
        let mut moves = [0u16; 4];
        let mut pp = [0u8; 4];
        for i in 0..(MAX_MON_MOVES - 1) as usize {
            moves[i] = self.get_mon_data(mon, MON_DATA_MOVE2 + i as u32) as u16;
            pp[i] = self.get_mon_data(mon, MON_DATA_PP2 + i as u32) as u8;
        }
        let mut pp_bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
        pp_bonuses >>= 2;
        moves[3] = move_;
        pp[3] = self.get(self.battle_moves(move_ as usize).pp());
        for i in 0..MAX_MON_MOVES as usize {
            let p = self.tmp_u16(moves[i]);
            self.set_mon_data(mon, (MON_DATA_MOVE1 + i as u32) as i32, p);
            let p = self.tmp_u8(pp[i]);
            self.set_mon_data(mon, (MON_DATA_PP1 + i as u32) as i32, p);
        }
        let p = self.tmp_u8(pp_bonuses);
        self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, p);
    }

    /// `void DeleteFirstMoveAndGiveMoveToBoxMon(struct BoxPokemon *boxMon, u16 move)` (pokemon.c:3073)
    #[allow(unused_variables)]
    pub fn delete_first_move_and_give_move_to_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, move_: u16) {
        let mut moves = [0u16; 4];
        let mut pp = [0u8; 4];
        for i in 0..(MAX_MON_MOVES - 1) as usize {
            moves[i] = self.get_box_mon_data(box_mon, MON_DATA_MOVE2 + i as u32) as u16;
            pp[i] = self.get_box_mon_data(box_mon, MON_DATA_PP2 + i as u32) as u8;
        }
        let mut pp_bonuses = self.get_box_mon_data(box_mon, MON_DATA_PP_BONUSES) as u8;
        pp_bonuses >>= 2;
        moves[3] = move_;
        pp[3] = self.get(self.battle_moves(move_ as usize).pp());
        for i in 0..MAX_MON_MOVES as usize {
            let p = self.tmp_u16(moves[i]);
            self.set_box_mon_data(box_mon, (MON_DATA_MOVE1 + i as u32) as i32, p);
            let p = self.tmp_u8(pp[i]);
            self.set_box_mon_data(box_mon, (MON_DATA_PP1 + i as u32) as i32, p);
        }
        let p = self.tmp_u8(pp_bonuses);
        self.set_box_mon_data(box_mon, MON_DATA_PP_BONUSES as i32, p);
    }

    /// `s32 CalculateBaseDamage(struct BattlePokemon *attacker, struct BattlePokemon *defender, u32 move, u16 sideStatus, u16 powerOverride, u8 typeOverride, u8 battlerIdAtk, u8 battlerIdDef)` (pokemon.c:3106)
    #[allow(unused_variables)]
    pub fn calculate_base_damage(&mut self, attacker: u32 /* struct BattlePokemon *attacker (an address) */, defender: u32 /* struct BattlePokemon *defender (an address) */, move_: u32, side_status: u16, power_override: u16, type_override: u8, battler_id_atk: u8, battler_id_def: u8) -> i32 {
        // FireRed's (pokemon.c:2386): the badge boosts are its ShouldGetStatBadgeBoost macro with
        // its own badge flags, and Soul Dew is refused only in BATTLE_TYPE_BATTLE_TOWER.
        let fr = self.firered();
        let atk = self.bpk(attacker);
        let def = self.bpk(defender);
        let mut damage: i32 = 0;
        let mut damage_helper: i32;
        let type_: u8;

        if power_override == 0 {
            let p = self.get(self.battle_moves(move_ as usize).power());
            self.set(self.battle_move_power(), p as u16);
        } else {
            self.set(self.battle_move_power(), power_override);
        }

        if type_override == 0 {
            type_ = self.get(self.battle_moves(move_ as usize).type_());
        } else {
            type_ = type_override & DYNAMIC_TYPE_MASK as u8;
        }

        let mut attack: u16 = self.get(atk.attack());
        let mut defense: u16 = self.get(def.defense());
        let mut sp_attack: u16 = self.get(atk.sp_attack());
        let mut sp_defense: u16 = self.get(def.sp_defense());

        // Get attacker hold item info
        let attacker_hold_effect: u8;
        let attacker_hold_effect_param: u8;
        if self.get(atk.item()) as u32 == ITEM_ENIGMA_BERRY {
            attacker_hold_effect = self.get(self.enigma_berries(battler_id_atk as usize).hold_effect());
            attacker_hold_effect_param = self.get(self.enigma_berries(battler_id_atk as usize).hold_effect_param());
        } else {
            let item = self.get(atk.item());
            attacker_hold_effect = self.item_id_get_hold_effect(item);
            attacker_hold_effect_param = self.item_id_get_hold_effect_param(item);
        }

        // Get defender hold item info
        let defender_hold_effect: u8;
        let _defender_hold_effect_param: u8;
        if self.get(def.item()) as u32 == ITEM_ENIGMA_BERRY {
            defender_hold_effect = self.get(self.enigma_berries(battler_id_def as usize).hold_effect());
            _defender_hold_effect_param = self.get(self.enigma_berries(battler_id_def as usize).hold_effect_param());
        } else {
            let item = self.get(def.item());
            defender_hold_effect = self.item_id_get_hold_effect(item);
            _defender_hold_effect_param = self.item_id_get_hold_effect_param(item);
        }

        let atk_ability = self.get(atk.ability()) as u32;
        if atk_ability == ABILITY_HUGE_POWER || atk_ability == ABILITY_PURE_POWER {
            attack = (attack as i32 * 2) as u16;
        }

        let (badge01, badge05, badge07) = if fr {
            (firered::FLAG_BADGE01_GET, firered::FLAG_BADGE05_GET, firered::FLAG_BADGE07_GET)
        } else {
            (em::FLAG_BADGE01_GET, em::FLAG_BADGE05_GET, em::FLAG_BADGE07_GET)
        };
        if self.should_get_stat_badge_boost(badge01 as u16, battler_id_atk) {
            attack = ((110 * attack as i32) / 100) as u16;
        }
        if self.should_get_stat_badge_boost(badge05 as u16, battler_id_def) {
            defense = ((110 * defense as i32) / 100) as u16;
        }
        if self.should_get_stat_badge_boost(badge07 as u16, battler_id_atk) {
            sp_attack = ((110 * sp_attack as i32) / 100) as u16;
        }
        if self.should_get_stat_badge_boost(badge07 as u16, battler_id_def) {
            sp_defense = ((110 * sp_defense as i32) / 100) as u16;
        }

        // Apply type-bonus hold item
        let table = self.sym_addr_in("sHoldEffectToType", "pokemon.o");
        let n = self.e.sym_in("sHoldEffectToType", Some("pokemon.o")).map_or(0, |s| s.size / 2);
        for i in 0..n {
            if attacker_hold_effect == self.r8(table + 2 * i) && type_ == self.r8(table + 2 * i + 1) {
                if (type_ as u32) < TYPE_MYSTERY {
                    attack = ((attack as i32 * (attacker_hold_effect_param as i32 + 100)) / 100) as u16;
                } else {
                    sp_attack = ((sp_attack as i32 * (attacker_hold_effect_param as i32 + 100)) / 100) as u16;
                }
                break;
            }
        }

        let flags = self.get(self.battle_type_flags());
        let atk_species = self.get(atk.species()) as u32;
        let def_species = self.get(def.species()) as u32;
        let soul_dew_refused = if fr { BATTLE_TYPE_BATTLE_TOWER } else { em::BATTLE_TYPE_FRONTIER };
        // Apply boosts from hold items
        if attacker_hold_effect as u32 == HOLD_EFFECT_CHOICE_BAND {
            attack = ((150 * attack as i32) / 100) as u16;
        }
        if attacker_hold_effect as u32 == HOLD_EFFECT_SOUL_DEW && flags & soul_dew_refused == 0 && (atk_species == SPECIES_LATIAS || atk_species == SPECIES_LATIOS) {
            sp_attack = ((150 * sp_attack as i32) / 100) as u16;
        }
        if defender_hold_effect as u32 == HOLD_EFFECT_SOUL_DEW && flags & soul_dew_refused == 0 && (def_species == SPECIES_LATIAS || def_species == SPECIES_LATIOS) {
            sp_defense = ((150 * sp_defense as i32) / 100) as u16;
        }
        if attacker_hold_effect as u32 == HOLD_EFFECT_DEEP_SEA_TOOTH && atk_species == SPECIES_CLAMPERL {
            sp_attack = (sp_attack as i32 * 2) as u16;
        }
        if defender_hold_effect as u32 == HOLD_EFFECT_DEEP_SEA_SCALE && def_species == SPECIES_CLAMPERL {
            sp_defense = (sp_defense as i32 * 2) as u16;
        }
        if attacker_hold_effect as u32 == HOLD_EFFECT_LIGHT_BALL && atk_species == SPECIES_PIKACHU {
            sp_attack = (sp_attack as i32 * 2) as u16;
        }
        if defender_hold_effect as u32 == HOLD_EFFECT_METAL_POWDER && def_species == SPECIES_DITTO {
            defense = (defense as i32 * 2) as u16;
        }
        if attacker_hold_effect as u32 == HOLD_EFFECT_THICK_CLUB && (atk_species == SPECIES_CUBONE || atk_species == SPECIES_MAROWAK) {
            attack = (attack as i32 * 2) as u16;
        }

        // Apply abilities / field sports
        let def_ability = self.get(def.ability()) as u32;
        if def_ability == ABILITY_THICK_FAT && (type_ as u32 == TYPE_FIRE || type_ as u32 == TYPE_ICE) {
            sp_attack /= 2;
        }
        if atk_ability == ABILITY_HUSTLE {
            attack = ((150 * attack as i32) / 100) as u16;
        }
        if atk_ability == ABILITY_PLUS && self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_MINUS as u8, 0, 0) != 0 {
            sp_attack = ((150 * sp_attack as i32) / 100) as u16;
        }
        if atk_ability == ABILITY_MINUS && self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_PLUS as u8, 0, 0) != 0 {
            sp_attack = ((150 * sp_attack as i32) / 100) as u16;
        }
        if atk_ability == ABILITY_GUTS && self.get(atk.status1()) != 0 {
            attack = ((150 * attack as i32) / 100) as u16;
        }
        if def_ability == ABILITY_MARVEL_SCALE && self.get(def.status1()) != 0 {
            defense = ((150 * defense as i32) / 100) as u16;
        }
        if type_ as u32 == TYPE_ELECTRIC && self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, 0, ABILITYEFFECT_MUD_SPORT as u8, 0) != 0 {
            self.update(self.battle_move_power(), |p| p / 2);
        }
        if type_ as u32 == TYPE_FIRE && self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, 0, ABILITYEFFECT_WATER_SPORT as u8, 0) != 0 {
            self.update(self.battle_move_power(), |p| p / 2);
        }
        let low_hp = self.get(atk.hp()) as i32 <= self.get(atk.max_hp()) as i32 / 3;
        let boost = |p: u16| ((150 * p as i32) / 100) as u16;
        if type_ as u32 == TYPE_GRASS && atk_ability == ABILITY_OVERGROW && low_hp {
            self.update(self.battle_move_power(), boost);
        }
        if type_ as u32 == TYPE_FIRE && atk_ability == ABILITY_BLAZE && low_hp {
            self.update(self.battle_move_power(), boost);
        }
        if type_ as u32 == TYPE_WATER && atk_ability == ABILITY_TORRENT && low_hp {
            self.update(self.battle_move_power(), boost);
        }
        if type_ as u32 == TYPE_BUG && atk_ability == ABILITY_SWARM && low_hp {
            self.update(self.battle_move_power(), boost);
        }

        // Self-destruct / Explosion cut defense in half
        let cur = self.get(self.current_move());
        if self.get(self.battle_moves(cur as usize).effect()) as u32 == EFFECT_EXPLOSION {
            defense /= 2;
        }

        let crit = self.get(self.crit_multiplier());
        let move_power = |b: &Battle| b.get(b.battle_move_power()) as i32;
        let level_factor = 2 * self.get(atk.level()) as i32 / 5 + 2;

        if (type_ as u32) < TYPE_MYSTERY {
            if crit == 2 {
                // Critical hit, if attacker has lost attack stat stages then ignore stat drop
                if self.get(atk.stat_stages(STAT_ATK as usize)) as i32 > DEFAULT_STAT_STAGE as i32 {
                    damage = self.apply_stat_mod(atk, attack, STAT_ATK);
                } else {
                    damage = attack as i32;
                }
            } else {
                damage = self.apply_stat_mod(atk, attack, STAT_ATK);
            }

            damage = damage.wrapping_mul(move_power(self));
            damage = damage.wrapping_mul(level_factor);

            if crit == 2 {
                // Critical hit, if defender has gained defense stat stages then ignore stat increase
                if (self.get(def.stat_stages(STAT_DEF as usize)) as i32) < DEFAULT_STAT_STAGE as i32 {
                    damage_helper = self.apply_stat_mod(def, defense, STAT_DEF);
                } else {
                    damage_helper = defense as i32;
                }
            } else {
                damage_helper = self.apply_stat_mod(def, defense, STAT_DEF);
            }

            damage = self.div_i32(damage, damage_helper, "CalculateBaseDamage");
            damage /= 50;

            // Burn cuts attack in half
            if self.get(atk.status1()) & STATUS1_BURN != 0 && atk_ability != ABILITY_GUTS {
                damage /= 2;
            }

            // Apply Reflect
            if side_status as u32 & SIDE_STATUS_REFLECT != 0 && crit == 1 {
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 && self.count_alive_mons_in_battle(BATTLE_ALIVE_DEF_SIDE as u8) == 2 {
                    damage = 2 * (damage / 3);
                } else {
                    damage /= 2;
                }
            }

            // Moves hitting both targets do half damage in double battles
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
                && self.get(self.battle_moves(move_ as usize).target()) as u32 == MOVE_TARGET_BOTH
                && self.count_alive_mons_in_battle(BATTLE_ALIVE_DEF_SIDE as u8) == 2
            {
                damage /= 2;
            }

            // Moves always do at least 1 damage.
            if damage == 0 {
                damage = 1;
            }
        }

        if type_ as u32 == TYPE_MYSTERY {
            damage = 0; // is ??? type. does 0 damage.
        }

        if (type_ as u32) > TYPE_MYSTERY {
            if crit == 2 {
                // Critical hit, if attacker has lost sp. attack stat stages then ignore stat drop
                if self.get(atk.stat_stages(STAT_SPATK as usize)) as i32 > DEFAULT_STAT_STAGE as i32 {
                    damage = self.apply_stat_mod(atk, sp_attack, STAT_SPATK);
                } else {
                    damage = sp_attack as i32;
                }
            } else {
                damage = self.apply_stat_mod(atk, sp_attack, STAT_SPATK);
            }

            damage = damage.wrapping_mul(move_power(self));
            damage = damage.wrapping_mul(level_factor);

            if crit == 2 {
                // Critical hit, if defender has gained sp. defense stat stages then ignore stat increase
                if (self.get(def.stat_stages(STAT_SPDEF as usize)) as i32) < DEFAULT_STAT_STAGE as i32 {
                    damage_helper = self.apply_stat_mod(def, sp_defense, STAT_SPDEF);
                } else {
                    damage_helper = sp_defense as i32;
                }
            } else {
                damage_helper = self.apply_stat_mod(def, sp_defense, STAT_SPDEF);
            }

            damage = self.div_i32(damage, damage_helper, "CalculateBaseDamage");
            damage /= 50;

            // Apply Lightscreen
            if side_status as u32 & SIDE_STATUS_LIGHTSCREEN != 0 && crit == 1 {
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0 && self.count_alive_mons_in_battle(BATTLE_ALIVE_DEF_SIDE as u8) == 2 {
                    damage = 2 * (damage / 3);
                } else {
                    damage /= 2;
                }
            }

            // Moves hitting both targets do half damage in double battles
            if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
                && self.get(self.battle_moves(move_ as usize).target()) as u32 == MOVE_TARGET_BOTH
                && self.count_alive_mons_in_battle(BATTLE_ALIVE_DEF_SIDE as u8) == 2
            {
                damage /= 2;
            }

            // Are effects of weather negated with cloud nine or air lock (WEATHER_HAS_EFFECT2)
            let weather_has_effect = self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_CLOUD_NINE as u8, 0, 0) == 0
                && self.ability_battle_effects(ABILITYEFFECT_FIELD_SPORT as u8, 0, ABILITY_AIR_LOCK as u8, 0, 0) == 0;
            if weather_has_effect {
                let weather = self.get(self.battle_weather()) as u32;
                // Rain weakens Fire, boosts Water
                if weather & B_WEATHER_RAIN_TEMPORARY != 0 {
                    match type_ as u32 {
                        TYPE_FIRE => damage /= 2,
                        TYPE_WATER => damage = (15i32.wrapping_mul(damage)) / 10,
                        _ => {}
                    }
                }

                // Any weather except sun weakens solar beam
                if weather & (B_WEATHER_RAIN | B_WEATHER_SANDSTORM | B_WEATHER_HAIL) != 0 && self.get(self.current_move()) as u32 == MOVE_SOLAR_BEAM {
                    damage /= 2;
                }

                // Sun boosts Fire, weakens Water
                if weather & B_WEATHER_SUN != 0 {
                    match type_ as u32 {
                        TYPE_FIRE => damage = (15i32.wrapping_mul(damage)) / 10,
                        TYPE_WATER => damage /= 2,
                        _ => {}
                    }
                }
            }

            // Flash fire triggered
            let rf = self.deref::<ResourceFlags>(self.battle_resources().flags());
            if self.get(rf.flags(battler_id_atk as usize)) & RESOURCE_FLAG_FLASH_FIRE != 0 && type_ as u32 == TYPE_FIRE {
                damage = (15i32.wrapping_mul(damage)) / 10;
            }
        }

        damage.wrapping_add(2)
    }

    /// `u8 CountAliveMonsInBattle(u8 caseId)` (pokemon.c:3374)
    #[allow(unused_variables)]
    pub fn count_alive_mons_in_battle(&mut self, case_id: u8) -> u8 {
        let mut ret_val: u8 = 0;
        let absent = self.get(self.absent_battler_flags()) as u32;
        match case_id as u32 {
            BATTLE_ALIVE_EXCEPT_ACTIVE => {
                let active = self.get(self.active_battler()) as u32;
                for i in 0..MAX_BATTLERS_COUNT {
                    if i != active && absent & (1 << i) == 0 {
                        ret_val = ret_val.wrapping_add(1);
                    }
                }
            }
            BATTLE_ALIVE_ATK_SIDE => {
                for i in 0..MAX_BATTLERS_COUNT {
                    let a = self.get(self.battler_attacker());
                    if self.get_battler_side(i as u8) == self.get_battler_side(a) && absent & (1 << i) == 0 {
                        ret_val = ret_val.wrapping_add(1);
                    }
                }
            }
            BATTLE_ALIVE_DEF_SIDE => {
                for i in 0..MAX_BATTLERS_COUNT {
                    let t = self.get(self.battler_target());
                    if self.get_battler_side(i as u8) == self.get_battler_side(t) && absent & (1 << i) == 0 {
                        ret_val = ret_val.wrapping_add(1);
                    }
                }
            }
            _ => {}
        }
        ret_val
    }

    /// `static bool8 ShouldGetStatBadgeBoost(u16 badgeFlag, u8 battlerId)` (pokemon.c:3407)
    #[allow(unused_variables)]
    ///
    /// FireRed's is a macro (pokemon.c:2381): `!(gBattleTypeFlags & (BATTLE_TYPE_LINK |
    /// BATTLE_TYPE_EREADER_TRAINER)) && FlagGet(flag) && GetBattlerSide(battler) ==
    /// B_SIDE_PLAYER` (FlagGet first: it can record into the quest log).
    pub fn should_get_stat_badge_boost(&mut self, badge_flag: u16, battler_id: u8) -> bool {
        let flags = self.get(self.battle_type_flags());
        if self.firered() {
            return flags & (BATTLE_TYPE_LINK | BATTLE_TYPE_EREADER_TRAINER) == 0
                && self.flag_get(badge_flag)
                && self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8;
        }
        if flags & (BATTLE_TYPE_LINK | BATTLE_TYPE_EREADER_TRAINER | em::BATTLE_TYPE_RECORDED_LINK | em::BATTLE_TYPE_FRONTIER) != 0 {
            false
        } else if self.get_battler_side(battler_id) != B_SIDE_PLAYER as u8 {
            false
        } else if flags & BATTLE_TYPE_TRAINER != 0 && self.get(self.trainer_battle_opponent_a()) as u32 == TRAINER_SECRET_BASE {
            false
        } else {
            self.flag_get(badge_flag)
        }
    }

    /// `u8 GetDefaultMoveTarget(u8 battlerId)` (pokemon.c:3421)
    #[allow(unused_variables)]
    pub fn get_default_move_target(&mut self, battler_id: u8) -> u8 {
        let opposing = (self.get_battler_position(battler_id) & BIT_SIDE as u8) ^ BIT_SIDE as u8;

        if self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE == 0 {
            return self.get_battler_at_position(opposing);
        }
        if self.count_alive_mons_in_battle(BATTLE_ALIVE_EXCEPT_ACTIVE as u8) > 1 {
            let position = if self.random("GetDefaultMoveTarget") & 1 == 0 { opposing ^ BIT_FLANK as u8 } else { opposing };
            self.get_battler_at_position(position)
        } else if self.get(self.absent_battler_flags()) as u32 & (1 << opposing) != 0 {
            self.get_battler_at_position(opposing ^ BIT_FLANK as u8)
        } else {
            self.get_battler_at_position(opposing)
        }
    }

    /// `u8 GetMonGender(struct Pokemon *mon)` (pokemon.c:3447)
    #[allow(unused_variables)]
    pub fn get_mon_gender(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.get_box_mon_gender(mon)
    }

    /// `u8 GetBoxMonGender(struct BoxPokemon *boxMon)` (pokemon.c:3452)
    #[allow(unused_variables)]
    pub fn get_box_mon_gender(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) -> u8 {
        let species = self.get_box_mon_data(box_mon, MON_DATA_SPECIES) as u16;
        let personality = self.get_box_mon_data(box_mon, MON_DATA_PERSONALITY);
        self.get_gender_from_species_and_personality(species, personality)
    }

    /// `u8 GetGenderFromSpeciesAndPersonality(u16 species, u32 personality)` (pokemon.c:3471)
    #[allow(unused_variables)]
    pub fn get_gender_from_species_and_personality(&mut self, species: u16, personality: u32) -> u8 {
        let ratio = self.get(self.species_info(species as usize).gender_ratio()) as u32;
        match ratio {
            MON_MALE | MON_FEMALE | MON_GENDERLESS => return ratio as u8,
            _ => {}
        }
        if ratio > (personality & 0xFF) { MON_FEMALE as u8 } else { MON_MALE as u8 }
    }

    /// `void SetMultiuseSpriteTemplateToPokemon(u16 speciesTag, u8 battlerPosition)` (pokemon.c:3487)
    #[allow(unused_variables)]
    pub fn set_multiuse_sprite_template_to_pokemon(&mut self, species_tag: u16, battler_position: u8) {
        // display: gMultiuseSpriteTemplate
    }

    /// `void SetMultiuseSpriteTemplateToTrainerBack(u16 trainerPicId, u8 battlerPosition)` (pokemon.c:3507)
    #[allow(unused_variables)]
    pub fn set_multiuse_sprite_template_to_trainer_back(&mut self, trainer_pic_id: u16, battler_position: u8) {
        // display: gMultiuseSpriteTemplate
    }

    /// `void SetMultiuseSpriteTemplateToTrainerFront(u16 trainerPicId, u8 battlerPosition)` (pokemon.c:3525)
    #[allow(unused_variables)]
    pub fn set_multiuse_sprite_template_to_trainer_front(&mut self, trainer_pic_id: u16, battler_position: u8) {
        // display: gMultiuseSpriteTemplate
    }

    /// `static void EncryptBoxMon(struct BoxPokemon *boxMon)` (pokemon.c:3536)
    #[allow(unused_variables)]
    pub fn encrypt_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        if !self.e.encrypted {
            // The stp builds store party data plain (EncryptBoxMon is emptied).
            return;
        }
        let b = self.bmon(box_mon);
        let raw = b.secure().raw(0).addr;
        for i in 0..12u32 {
            let p = self.get(b.personality());
            let v = self.r32(raw + 4 * i) ^ p;
            self.w32(raw + 4 * i, v);
            let o = self.get(b.ot_id());
            let v = self.r32(raw + 4 * i) ^ o;
            self.w32(raw + 4 * i, v);
        }
    }

    /// `static void DecryptBoxMon(struct BoxPokemon *boxMon)` (pokemon.c:3546)
    #[allow(unused_variables)]
    pub fn decrypt_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        if !self.e.encrypted {
            // The stp builds store party data plain (DecryptBoxMon is emptied).
            return;
        }
        let b = self.bmon(box_mon);
        let raw = b.secure().raw(0).addr;
        for i in 0..12u32 {
            let o = self.get(b.ot_id());
            let v = self.r32(raw + 4 * i) ^ o;
            self.w32(raw + 4 * i, v);
            let p = self.get(b.personality());
            let v = self.r32(raw + 4 * i) ^ p;
            self.w32(raw + 4 * i, v);
        }
    }

    /// `static union PokemonSubstruct *GetSubstruct(struct BoxPokemon *boxMon, u32 personality, u8 substructType)` (pokemon.c:3603) (returns `union PokemonSubstruct *`: an address)
    #[allow(unused_variables)]
    pub fn get_substruct(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, personality: u32, substruct_type: u8) -> u32 {
        // The stp builds always use order 0 (`switch (0)`); the cartridges order the substructs by
        // personality % 24.
        let order = if self.e.encrypted { (personality % 24) as usize } else { 0 };
        if substruct_type > 3 {
            return 0; // NULL
        }
        let idx = SUBSTRUCT_ORDER[order][substruct_type as usize];
        self.bmon(box_mon).secure().substructs(idx as usize).addr
    }

    /// `u32 GetMonData3(struct Pokemon *mon, s32 field, u8 *data)` (pokemon.c:3643)
    #[allow(unused_variables)]
    pub fn get_mon_data3(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, field: i32, data: u32 /* u8 *data (an address) */) -> u32 {
        let m = self.pmon(mon);
        let ret: u32;
        match field as u32 {
            MON_DATA_STATUS => ret = self.get(m.status()),
            MON_DATA_LEVEL => ret = self.get(m.level()) as u32,
            MON_DATA_HP => ret = self.get(m.hp()) as u32,
            MON_DATA_MAX_HP => ret = self.get(m.max_hp()) as u32,
            MON_DATA_ATK => {
                let r = self.get_deoxys_stat(mon, STAT_ATK as i32) as u32;
                ret = if r == 0 { self.get(m.attack()) as u32 } else { r };
            }
            MON_DATA_DEF => {
                let r = self.get_deoxys_stat(mon, STAT_DEF as i32) as u32;
                ret = if r == 0 { self.get(m.defense()) as u32 } else { r };
            }
            MON_DATA_SPEED => {
                let r = self.get_deoxys_stat(mon, STAT_SPEED as i32) as u32;
                ret = if r == 0 { self.get(m.speed()) as u32 } else { r };
            }
            MON_DATA_SPATK => {
                let r = self.get_deoxys_stat(mon, STAT_SPATK as i32) as u32;
                ret = if r == 0 { self.get(m.sp_attack()) as u32 } else { r };
            }
            MON_DATA_SPDEF => {
                let r = self.get_deoxys_stat(mon, STAT_SPDEF as i32) as u32;
                ret = if r == 0 { self.get(m.sp_defense()) as u32 } else { r };
            }
            MON_DATA_ATK2 => ret = self.get(m.attack()) as u32,
            MON_DATA_DEF2 => ret = self.get(m.defense()) as u32,
            MON_DATA_SPEED2 => ret = self.get(m.speed()) as u32,
            MON_DATA_SPATK2 => ret = self.get(m.sp_attack()) as u32,
            MON_DATA_SPDEF2 => ret = self.get(m.sp_defense()) as u32,
            MON_DATA_MAIL => ret = self.get(m.mail()) as u32,
            _ => ret = self.get_box_mon_data3(mon, field, data),
        }
        ret
    }

    /// `u32 GetBoxMonData3(struct BoxPokemon *boxMon, s32 field, u8 *data)` (pokemon.c:3717)
    #[allow(unused_variables)]
    pub fn get_box_mon_data3(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, field: i32, data: u32 /* u8 *data (an address) */) -> u32 {
        let b = self.bmon(box_mon);
        let mut ret_val: u32 = 0;
        let mut s0 = 0u32;
        let mut s1 = 0u32;
        let mut s2 = 0u32;
        let mut s3 = 0u32;

        // Any field greater than MON_DATA_ENCRYPT_SEPARATOR is encrypted and must be treated as such
        if field > MON_DATA_ENCRYPT_SEPARATOR as i32 {
            let p = self.get(b.personality());
            s0 = self.get_substruct(box_mon, p, 0);
            s1 = self.get_substruct(box_mon, p, 1);
            s2 = self.get_substruct(box_mon, p, 2);
            s3 = self.get_substruct(box_mon, p, 3);

            self.decrypt_box_mon(box_mon);

            // The bad-egg check (removed in the stp builds).
            if self.e.encrypted && self.calculate_box_mon_checksum(box_mon) != self.get(b.checksum()) {
                self.set(b.is_bad_egg(), 1);
                self.set(b.is_egg(), 1);
                self.set(PokemonSubstruct3::at(s3, self.l).is_egg(), 1);
            }
        }
        let sub0 = PokemonSubstruct0::at(s0, self.l);
        let sub1 = PokemonSubstruct1::at(s1, self.l);
        let sub2 = PokemonSubstruct2::at(s2, self.l);
        let sub3 = PokemonSubstruct3::at(s3, self.l);

        match field as u32 {
            MON_DATA_PERSONALITY => ret_val = self.get(b.personality()),
            MON_DATA_OT_ID => ret_val = self.get(b.ot_id()),
            MON_DATA_NICKNAME => {
                if self.get(b.is_bad_egg()) != 0 {
                    let bad_egg = self.sym_addr("gText_BadEgg");
                    ret_val = 0;
                    while ret_val < POKEMON_NAME_LENGTH && self.r8(bad_egg + ret_val) != EOS {
                        let c = self.r8(bad_egg + ret_val);
                        self.w8(data + ret_val, c);
                        ret_val += 1;
                    }
                    self.w8(data + ret_val, EOS);
                } else if self.get(b.is_egg()) != 0 {
                    let egg = self.sym_addr("gText_EggNickname");
                    self.string_copy(data, egg);
                    ret_val = self.string_length(data) as u32;
                } else if self.get(b.language()) as u32 == LANGUAGE_JAPANESE {
                    self.w8(data, EXT_CTRL_CODE_BEGIN);
                    self.w8(data + 1, EXT_CTRL_CODE_JPN);
                    ret_val = 2;
                    let mut i = 0usize;
                    // FRLG changed i < 5 to i < 6
                    let n = if self.firered() { 6 } else { 5 };
                    while i < n && self.get(b.nickname(i)) != EOS {
                        let c = self.get(b.nickname(i));
                        self.w8(data + ret_val, c);
                        ret_val += 1;
                        i += 1;
                    }
                    self.w8(data + ret_val, EXT_CTRL_CODE_BEGIN);
                    ret_val += 1;
                    self.w8(data + ret_val, EXT_CTRL_CODE_ENG);
                    ret_val += 1;
                    self.w8(data + ret_val, EOS);
                } else {
                    ret_val = 0;
                    while ret_val < POKEMON_NAME_LENGTH {
                        let c = self.get(b.nickname(ret_val as usize));
                        self.w8(data + ret_val, c);
                        ret_val += 1;
                    }
                    self.w8(data + ret_val, EOS);
                }
            }
            MON_DATA_LANGUAGE => ret_val = self.get(b.language()) as u32,
            MON_DATA_SANITY_IS_BAD_EGG => ret_val = self.get(b.is_bad_egg()),
            MON_DATA_SANITY_HAS_SPECIES => ret_val = self.get(b.has_species()),
            MON_DATA_SANITY_IS_EGG => ret_val = self.get(b.is_egg()),
            MON_DATA_OT_NAME => {
                ret_val = 0;
                while ret_val < PLAYER_NAME_LENGTH {
                    let c = self.get(b.ot_name(ret_val as usize));
                    self.w8(data + ret_val, c);
                    ret_val += 1;
                }
                self.w8(data + ret_val, EOS);
            }
            MON_DATA_MARKINGS => ret_val = self.get(b.markings()) as u32,
            MON_DATA_CHECKSUM => ret_val = self.get(b.checksum()) as u32,
            MON_DATA_ENCRYPT_SEPARATOR => ret_val = self.get(b.unknown()) as u32,
            MON_DATA_SPECIES => {
                ret_val = if self.get(b.is_bad_egg()) != 0 { self.species_egg() } else { self.get(sub0.species()) as u32 };
            }
            MON_DATA_HELD_ITEM => ret_val = self.get(sub0.held_item()) as u32,
            MON_DATA_EXP => ret_val = self.get(sub0.experience()),
            MON_DATA_PP_BONUSES => ret_val = self.get(sub0.pp_bonuses()) as u32,
            MON_DATA_FRIENDSHIP => ret_val = self.get(sub0.friendship()) as u32,
            MON_DATA_MOVE1..=MON_DATA_MOVE4 => ret_val = self.get(sub1.moves((field as u32 - MON_DATA_MOVE1) as usize)) as u32,
            MON_DATA_PP1..=MON_DATA_PP4 => ret_val = self.get(sub1.pp((field as u32 - MON_DATA_PP1) as usize)) as u32,
            MON_DATA_HP_EV => ret_val = self.get(sub2.hp_ev()) as u32,
            MON_DATA_ATK_EV => ret_val = self.get(sub2.attack_ev()) as u32,
            MON_DATA_DEF_EV => ret_val = self.get(sub2.defense_ev()) as u32,
            MON_DATA_SPEED_EV => ret_val = self.get(sub2.speed_ev()) as u32,
            MON_DATA_SPATK_EV => ret_val = self.get(sub2.sp_attack_ev()) as u32,
            MON_DATA_SPDEF_EV => ret_val = self.get(sub2.sp_defense_ev()) as u32,
            MON_DATA_COOL => ret_val = self.get(sub2.cool()) as u32,
            MON_DATA_BEAUTY => ret_val = self.get(sub2.beauty()) as u32,
            MON_DATA_CUTE => ret_val = self.get(sub2.cute()) as u32,
            MON_DATA_SMART => ret_val = self.get(sub2.smart()) as u32,
            MON_DATA_TOUGH => ret_val = self.get(sub2.tough()) as u32,
            MON_DATA_SHEEN => ret_val = self.get(sub2.sheen()) as u32,
            MON_DATA_POKERUS => ret_val = self.get(sub3.pokerus()) as u32,
            MON_DATA_MET_LOCATION => ret_val = self.get(sub3.met_location()) as u32,
            MON_DATA_MET_LEVEL => ret_val = self.get(sub3.met_level()),
            MON_DATA_MET_GAME => ret_val = self.get(sub3.met_game()),
            MON_DATA_POKEBALL => ret_val = self.get(sub3.pokeball()),
            MON_DATA_OT_GENDER => ret_val = self.get(sub3.ot_gender()),
            MON_DATA_HP_IV => ret_val = self.get(sub3.hp_iv()),
            MON_DATA_ATK_IV => ret_val = self.get(sub3.attack_iv()),
            MON_DATA_DEF_IV => ret_val = self.get(sub3.defense_iv()),
            MON_DATA_SPEED_IV => ret_val = self.get(sub3.speed_iv()),
            MON_DATA_SPATK_IV => ret_val = self.get(sub3.sp_attack_iv()),
            MON_DATA_SPDEF_IV => ret_val = self.get(sub3.sp_defense_iv()),
            MON_DATA_IS_EGG => ret_val = self.get(sub3.is_egg()),
            MON_DATA_ABILITY_NUM => ret_val = self.get(sub3.ability_num()),
            MON_DATA_COOL_RIBBON => ret_val = self.get(sub3.cool_ribbon()),
            MON_DATA_BEAUTY_RIBBON => ret_val = self.get(sub3.beauty_ribbon()),
            MON_DATA_CUTE_RIBBON => ret_val = self.get(sub3.cute_ribbon()),
            MON_DATA_SMART_RIBBON => ret_val = self.get(sub3.smart_ribbon()),
            MON_DATA_TOUGH_RIBBON => ret_val = self.get(sub3.tough_ribbon()),
            MON_DATA_CHAMPION_RIBBON => ret_val = self.get(sub3.champion_ribbon()),
            MON_DATA_WINNING_RIBBON => ret_val = self.get(sub3.winning_ribbon()),
            MON_DATA_VICTORY_RIBBON => ret_val = self.get(sub3.victory_ribbon()),
            MON_DATA_ARTIST_RIBBON => ret_val = self.get(sub3.artist_ribbon()),
            MON_DATA_EFFORT_RIBBON => ret_val = self.get(sub3.effort_ribbon()),
            MON_DATA_MARINE_RIBBON => ret_val = self.get(sub3.marine_ribbon()),
            MON_DATA_LAND_RIBBON => ret_val = self.get(sub3.land_ribbon()),
            MON_DATA_SKY_RIBBON => ret_val = self.get(sub3.sky_ribbon()),
            MON_DATA_COUNTRY_RIBBON => ret_val = self.get(sub3.country_ribbon()),
            MON_DATA_NATIONAL_RIBBON => ret_val = self.get(sub3.national_ribbon()),
            MON_DATA_EARTH_RIBBON => ret_val = self.get(sub3.earth_ribbon()),
            MON_DATA_WORLD_RIBBON => ret_val = self.get(sub3.world_ribbon()),
            MON_DATA_UNUSED_RIBBONS => ret_val = self.get(sub3.unused_ribbons()),
            MON_DATA_MODERN_FATEFUL_ENCOUNTER => ret_val = self.get(sub3.modern_fateful_encounter()),
            MON_DATA_SPECIES_OR_EGG => {
                ret_val = self.get(sub0.species()) as u32;
                if self.get(sub0.species()) != 0 && (self.get(sub3.is_egg()) != 0 || self.get(b.is_bad_egg()) != 0) {
                    ret_val = self.species_egg();
                }
            }
            MON_DATA_IVS => {
                ret_val = self.get(sub3.hp_iv())
                    | (self.get(sub3.attack_iv()) << 5)
                    | (self.get(sub3.defense_iv()) << 10)
                    | (self.get(sub3.speed_iv()) << 15)
                    | (self.get(sub3.sp_attack_iv()) << 20)
                    | (self.get(sub3.sp_defense_iv()) << 25);
            }
            MON_DATA_KNOWN_MOVES => {
                if self.get(sub0.species()) != 0 && self.get(sub3.is_egg()) == 0 {
                    let mut i = 0u32;
                    while self.r16(data + 2 * i) as u32 != MOVES_COUNT {
                        let m = self.r16(data + 2 * i);
                        if self.get(sub1.moves(0)) == m || self.get(sub1.moves(1)) == m || self.get(sub1.moves(2)) == m || self.get(sub1.moves(3)) == m {
                            ret_val |= self.r32(self.sym_addr("gBitTable") + 4 * i);
                        }
                        i += 1;
                    }
                }
            }
            MON_DATA_RIBBON_COUNT => {
                ret_val = 0;
                if self.get(sub0.species()) != 0 && self.get(sub3.is_egg()) == 0 {
                    ret_val += self.get(sub3.cool_ribbon());
                    ret_val += self.get(sub3.beauty_ribbon());
                    ret_val += self.get(sub3.cute_ribbon());
                    ret_val += self.get(sub3.smart_ribbon());
                    ret_val += self.get(sub3.tough_ribbon());
                    ret_val += self.get(sub3.champion_ribbon());
                    ret_val += self.get(sub3.winning_ribbon());
                    ret_val += self.get(sub3.victory_ribbon());
                    ret_val += self.get(sub3.artist_ribbon());
                    ret_val += self.get(sub3.effort_ribbon());
                    ret_val += self.get(sub3.marine_ribbon());
                    ret_val += self.get(sub3.land_ribbon());
                    ret_val += self.get(sub3.sky_ribbon());
                    ret_val += self.get(sub3.country_ribbon());
                    ret_val += self.get(sub3.national_ribbon());
                    ret_val += self.get(sub3.earth_ribbon());
                    ret_val += self.get(sub3.world_ribbon());
                }
            }
            MON_DATA_RIBBONS => {
                ret_val = 0;
                if self.get(sub0.species()) != 0 && self.get(sub3.is_egg()) == 0 {
                    ret_val = self.get(sub3.champion_ribbon())
                        | (self.get(sub3.cool_ribbon()) << 1)
                        | (self.get(sub3.beauty_ribbon()) << 4)
                        | (self.get(sub3.cute_ribbon()) << 7)
                        | (self.get(sub3.smart_ribbon()) << 10)
                        | (self.get(sub3.tough_ribbon()) << 13)
                        | (self.get(sub3.winning_ribbon()) << 16)
                        | (self.get(sub3.victory_ribbon()) << 17)
                        | (self.get(sub3.artist_ribbon()) << 18)
                        | (self.get(sub3.effort_ribbon()) << 19)
                        | (self.get(sub3.marine_ribbon()) << 20)
                        | (self.get(sub3.land_ribbon()) << 21)
                        | (self.get(sub3.sky_ribbon()) << 22)
                        | (self.get(sub3.country_ribbon()) << 23)
                        | (self.get(sub3.national_ribbon()) << 24)
                        | (self.get(sub3.earth_ribbon()) << 25)
                        | (self.get(sub3.world_ribbon()) << 26);
                }
            }
            _ => {}
        }

        if field > MON_DATA_ENCRYPT_SEPARATOR as i32 {
            self.encrypt_box_mon(box_mon);
        }

        ret_val
    }

    /// `void SetMonData(struct Pokemon *mon, s32 field, const void *dataArg)` (pokemon.c:4072)
    #[allow(unused_variables)]
    pub fn set_mon_data(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, field: i32, data_arg: u32 /* void *dataArg (an address) */) {
        let m = self.pmon(mon);
        let data = data_arg;
        match field as u32 {
            MON_DATA_STATUS => {
                let v = self.set32(data);
                self.set(m.status(), v);
            }
            MON_DATA_LEVEL => {
                let v = self.r8(data);
                self.set(m.level(), v);
            }
            MON_DATA_HP => {
                let v = self.set16(data);
                self.set(m.hp(), v);
            }
            MON_DATA_MAX_HP => {
                let v = self.set16(data);
                self.set(m.max_hp(), v);
            }
            MON_DATA_ATK => {
                let v = self.set16(data);
                self.set(m.attack(), v);
            }
            MON_DATA_DEF => {
                let v = self.set16(data);
                self.set(m.defense(), v);
            }
            MON_DATA_SPEED => {
                let v = self.set16(data);
                self.set(m.speed(), v);
            }
            MON_DATA_SPATK => {
                let v = self.set16(data);
                self.set(m.sp_attack(), v);
            }
            MON_DATA_SPDEF => {
                let v = self.set16(data);
                self.set(m.sp_defense(), v);
            }
            MON_DATA_MAIL => {
                let v = self.r8(data);
                self.set(m.mail(), v);
            }
            MON_DATA_SPECIES_OR_EGG => {}
            // FireRed also writes the stats for MON_DATA_ATK2..SPDEF2 (pokemon.c:3339).
            MON_DATA_ATK2 if self.firered() => {
                let v = self.set16(data);
                self.set(m.attack(), v);
            }
            MON_DATA_DEF2 if self.firered() => {
                let v = self.set16(data);
                self.set(m.defense(), v);
            }
            MON_DATA_SPEED2 if self.firered() => {
                let v = self.set16(data);
                self.set(m.speed(), v);
            }
            MON_DATA_SPATK2 if self.firered() => {
                let v = self.set16(data);
                self.set(m.sp_attack(), v);
            }
            MON_DATA_SPDEF2 if self.firered() => {
                let v = self.set16(data);
                self.set(m.sp_defense(), v);
            }
            _ => self.set_box_mon_data(mon, field, data),
        }
    }

    /// `void SetBoxMonData(struct BoxPokemon *boxMon, s32 field, const void *dataArg)` (pokemon.c:4116)
    #[allow(unused_variables)]
    pub fn set_box_mon_data(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, field: i32, data_arg: u32 /* void *dataArg (an address) */) {
        let b = self.bmon(box_mon);
        let data = data_arg;
        let mut s0 = 0u32;
        let mut s1 = 0u32;
        let mut s2 = 0u32;
        let mut s3 = 0u32;

        if field > MON_DATA_ENCRYPT_SEPARATOR as i32 {
            let p = self.get(b.personality());
            s0 = self.get_substruct(box_mon, p, 0);
            s1 = self.get_substruct(box_mon, p, 1);
            s2 = self.get_substruct(box_mon, p, 2);
            s3 = self.get_substruct(box_mon, p, 3);

            self.decrypt_box_mon(box_mon);

            // The bad-egg check (removed in the stp builds).
            if self.e.encrypted && self.calculate_box_mon_checksum(box_mon) != self.get(b.checksum()) {
                self.set(b.is_bad_egg(), 1);
                self.set(b.is_egg(), 1);
                self.set(PokemonSubstruct3::at(s3, self.l).is_egg(), 1);
                self.encrypt_box_mon(box_mon);
                return;
            }
        }
        let sub0 = PokemonSubstruct0::at(s0, self.l);
        let sub1 = PokemonSubstruct1::at(s1, self.l);
        let sub2 = PokemonSubstruct2::at(s2, self.l);
        let sub3 = PokemonSubstruct3::at(s3, self.l);

        match field as u32 {
            MON_DATA_PERSONALITY => {
                let v = self.set32(data);
                self.set(b.personality(), v);
            }
            MON_DATA_OT_ID => {
                let v = self.set32(data);
                self.set(b.ot_id(), v);
            }
            MON_DATA_NICKNAME => {
                for i in 0..POKEMON_NAME_LENGTH {
                    let c = self.r8(data + i);
                    self.set(b.nickname(i as usize), c);
                }
            }
            MON_DATA_LANGUAGE => {
                let v = self.r8(data);
                self.set(b.language(), v);
            }
            MON_DATA_SANITY_IS_BAD_EGG => {
                let v = self.r8(data) as u32;
                self.set(b.is_bad_egg(), v);
            }
            MON_DATA_SANITY_HAS_SPECIES => {
                let v = self.r8(data) as u32;
                self.set(b.has_species(), v);
            }
            MON_DATA_SANITY_IS_EGG => {
                let v = self.r8(data) as u32;
                self.set(b.is_egg(), v);
            }
            MON_DATA_OT_NAME => {
                for i in 0..PLAYER_NAME_LENGTH {
                    let c = self.r8(data + i);
                    self.set(b.ot_name(i as usize), c);
                }
            }
            MON_DATA_MARKINGS => {
                let v = self.r8(data);
                self.set(b.markings(), v);
            }
            MON_DATA_CHECKSUM => {
                let v = self.set16(data);
                self.set(b.checksum(), v);
            }
            MON_DATA_ENCRYPT_SEPARATOR => {
                let v = self.set16(data);
                self.set(b.unknown(), v);
            }
            MON_DATA_SPECIES => {
                let v = self.set16(data);
                self.set(sub0.species(), v);
                if self.get(sub0.species()) != 0 {
                    self.set(b.has_species(), 1);
                } else {
                    self.set(b.has_species(), 0);
                }
            }
            MON_DATA_HELD_ITEM => {
                let v = self.set16(data);
                self.set(sub0.held_item(), v);
            }
            MON_DATA_EXP => {
                let v = self.set32(data);
                self.set(sub0.experience(), v);
            }
            MON_DATA_PP_BONUSES => {
                let v = self.r8(data);
                self.set(sub0.pp_bonuses(), v);
            }
            MON_DATA_FRIENDSHIP => {
                let v = self.r8(data);
                self.set(sub0.friendship(), v);
            }
            MON_DATA_MOVE1..=MON_DATA_MOVE4 => {
                let v = self.set16(data);
                self.set(sub1.moves((field as u32 - MON_DATA_MOVE1) as usize), v);
            }
            MON_DATA_PP1..=MON_DATA_PP4 => {
                let v = self.r8(data);
                self.set(sub1.pp((field as u32 - MON_DATA_PP1) as usize), v);
            }
            MON_DATA_HP_EV => {
                let v = self.r8(data);
                self.set(sub2.hp_ev(), v);
            }
            MON_DATA_ATK_EV => {
                let v = self.r8(data);
                self.set(sub2.attack_ev(), v);
            }
            MON_DATA_DEF_EV => {
                let v = self.r8(data);
                self.set(sub2.defense_ev(), v);
            }
            MON_DATA_SPEED_EV => {
                let v = self.r8(data);
                self.set(sub2.speed_ev(), v);
            }
            MON_DATA_SPATK_EV => {
                let v = self.r8(data);
                self.set(sub2.sp_attack_ev(), v);
            }
            MON_DATA_SPDEF_EV => {
                let v = self.r8(data);
                self.set(sub2.sp_defense_ev(), v);
            }
            MON_DATA_COOL => {
                let v = self.r8(data);
                self.set(sub2.cool(), v);
            }
            MON_DATA_BEAUTY => {
                let v = self.r8(data);
                self.set(sub2.beauty(), v);
            }
            MON_DATA_CUTE => {
                let v = self.r8(data);
                self.set(sub2.cute(), v);
            }
            MON_DATA_SMART => {
                let v = self.r8(data);
                self.set(sub2.smart(), v);
            }
            MON_DATA_TOUGH => {
                let v = self.r8(data);
                self.set(sub2.tough(), v);
            }
            MON_DATA_SHEEN => {
                let v = self.r8(data);
                self.set(sub2.sheen(), v);
            }
            MON_DATA_POKERUS => {
                let v = self.r8(data);
                self.set(sub3.pokerus(), v);
            }
            MON_DATA_MET_LOCATION => {
                let v = self.r8(data);
                self.set(sub3.met_location(), v);
            }
            MON_DATA_MET_LEVEL => {
                let v = self.r8(data) as u32;
                self.set(sub3.met_level(), v);
            }
            MON_DATA_MET_GAME => {
                let v = self.r8(data) as u32;
                self.set(sub3.met_game(), v);
            }
            MON_DATA_POKEBALL => {
                let v = self.r8(data) as u32;
                self.set(sub3.pokeball(), v);
            }
            MON_DATA_OT_GENDER => {
                let v = self.r8(data) as u32;
                self.set(sub3.ot_gender(), v);
            }
            MON_DATA_HP_IV => {
                let v = self.r8(data) as u32;
                self.set(sub3.hp_iv(), v);
            }
            MON_DATA_ATK_IV => {
                let v = self.r8(data) as u32;
                self.set(sub3.attack_iv(), v);
            }
            MON_DATA_DEF_IV => {
                let v = self.r8(data) as u32;
                self.set(sub3.defense_iv(), v);
            }
            MON_DATA_SPEED_IV => {
                let v = self.r8(data) as u32;
                self.set(sub3.speed_iv(), v);
            }
            MON_DATA_SPATK_IV => {
                let v = self.r8(data) as u32;
                self.set(sub3.sp_attack_iv(), v);
            }
            MON_DATA_SPDEF_IV => {
                let v = self.r8(data) as u32;
                self.set(sub3.sp_defense_iv(), v);
            }
            MON_DATA_IS_EGG => {
                let v = self.r8(data) as u32;
                self.set(sub3.is_egg(), v);
                if self.get(sub3.is_egg()) != 0 {
                    self.set(b.is_egg(), 1);
                } else {
                    self.set(b.is_egg(), 0);
                }
            }
            MON_DATA_ABILITY_NUM => {
                let v = self.r8(data) as u32;
                self.set(sub3.ability_num(), v);
            }
            MON_DATA_COOL_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.cool_ribbon(), v);
            }
            MON_DATA_BEAUTY_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.beauty_ribbon(), v);
            }
            MON_DATA_CUTE_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.cute_ribbon(), v);
            }
            MON_DATA_SMART_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.smart_ribbon(), v);
            }
            MON_DATA_TOUGH_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.tough_ribbon(), v);
            }
            MON_DATA_CHAMPION_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.champion_ribbon(), v);
            }
            MON_DATA_WINNING_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.winning_ribbon(), v);
            }
            MON_DATA_VICTORY_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.victory_ribbon(), v);
            }
            MON_DATA_ARTIST_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.artist_ribbon(), v);
            }
            MON_DATA_EFFORT_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.effort_ribbon(), v);
            }
            MON_DATA_MARINE_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.marine_ribbon(), v);
            }
            MON_DATA_LAND_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.land_ribbon(), v);
            }
            MON_DATA_SKY_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.sky_ribbon(), v);
            }
            MON_DATA_COUNTRY_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.country_ribbon(), v);
            }
            MON_DATA_NATIONAL_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.national_ribbon(), v);
            }
            MON_DATA_EARTH_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.earth_ribbon(), v);
            }
            MON_DATA_WORLD_RIBBON => {
                let v = self.r8(data) as u32;
                self.set(sub3.world_ribbon(), v);
            }
            MON_DATA_UNUSED_RIBBONS => {
                let v = self.r8(data) as u32;
                self.set(sub3.unused_ribbons(), v);
            }
            MON_DATA_MODERN_FATEFUL_ENCOUNTER => {
                let v = self.r8(data) as u32;
                self.set(sub3.modern_fateful_encounter(), v);
            }
            MON_DATA_IVS => {
                // FireRed (no BUGFIX): `u32 ivs = *data;` reads one byte.
                let ivs = if self.firered() { self.r8(data) as u32 } else { self.set32(data) };
                let mask = 31u32; // MAX_IV_MASK
                self.set(sub3.hp_iv(), ivs & mask);
                self.set(sub3.attack_iv(), (ivs >> 5) & mask);
                self.set(sub3.defense_iv(), (ivs >> 10) & mask);
                self.set(sub3.speed_iv(), (ivs >> 15) & mask);
                self.set(sub3.sp_attack_iv(), (ivs >> 20) & mask);
                self.set(sub3.sp_defense_iv(), (ivs >> 25) & mask);
            }
            _ => {}
        }

        if field > MON_DATA_ENCRYPT_SEPARATOR as i32 {
            let c = self.calculate_box_mon_checksum(box_mon);
            self.set(b.checksum(), c);
            self.encrypt_box_mon(box_mon);
        }
    }

    /// `void CopyMon(void *dest, void *src, size_t size)` (pokemon.c:4378)
    #[allow(unused_variables)]
    pub fn copy_mon(&mut self, dest: u32 /* void *dest (an address) */, src: u32 /* void *src (an address) */, size: u32 /* size_t size */) {
        self.memcpy(dest, src, size as usize);
    }

    /// `u8 GiveMonToPlayer(struct Pokemon *mon)` (pokemon.c:4383)
    #[allow(unused_variables)]
    pub fn give_mon_to_player(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("GiveMonToPlayer is not ported")
    }

    /// `static u8 SendMonToPC(struct Pokemon *mon)` (pokemon.c:4405)
    #[allow(unused_variables)]
    pub fn send_mon_to_pc(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("SendMonToPC is not ported")
    }

    /// `u8 CalculatePlayerPartyCount(void)` (pokemon.c:4439)
    #[allow(unused_variables)]
    pub fn calculate_player_party_count(&mut self) -> u8 {
        let count = self.player_party_count();
        self.set(count, 0);
        while (self.get(count) as u32) < PARTY_SIZE && self.get_mon_data(self.player_party(self.get(count) as usize).addr, MON_DATA_SPECIES) != SPECIES_NONE {
            self.update(count, |c| c.wrapping_add(1));
        }
        self.get(count)
    }

    /// `u8 CalculateEnemyPartyCount(void)` (pokemon.c:4452)
    #[allow(unused_variables)]
    pub fn calculate_enemy_party_count(&mut self) -> u8 {
        let count = self.enemy_party_count();
        self.set(count, 0);
        while (self.get(count) as u32) < PARTY_SIZE && self.get_mon_data(self.enemy_party(self.get(count) as usize).addr, MON_DATA_SPECIES) != SPECIES_NONE {
            self.update(count, |c| c.wrapping_add(1));
        }
        self.get(count)
    }

    /// `u8 GetMonsStateToDoubles(void)` (pokemon.c:4465)
    #[allow(unused_variables)]
    pub fn get_mons_state_to_doubles(&mut self) -> u8 {
        let mut alive_count: i32 = 0;
        self.calculate_player_party_count();
        let count = self.get(self.player_party_count());
        if count == 1 {
            return count; // PLAYER_HAS_ONE_MON
        }
        for i in 0..self.get(self.player_party_count()) as usize {
            let mon = self.player_party(i).addr;
            if self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != self.species_egg()
                && self.get_mon_data(mon, MON_DATA_HP) != 0
                && self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) != SPECIES_NONE
            {
                alive_count += 1;
            }
        }
        if alive_count > 1 { PLAYER_HAS_TWO_USABLE_MONS as u8 } else { PLAYER_HAS_ONE_USABLE_MON as u8 }
    }

    /// `u8 GetMonsStateToDoubles_2(void)` (pokemon.c:4485)
    #[allow(unused_variables)]
    pub fn get_mons_state_to_doubles_2(&mut self) -> u8 {
        let mut alive_count: i32 = 0;
        for i in 0..PARTY_SIZE as usize {
            let mon = self.player_party(i).addr;
            let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG);
            if species != self.species_egg() && species != SPECIES_NONE && self.get_mon_data(mon, MON_DATA_HP) != 0 {
                alive_count += 1;
            }
        }
        if alive_count == 1 {
            return PLAYER_HAS_ONE_MON as u8; // may have more than one, but only one is alive
        }
        if alive_count > 1 { PLAYER_HAS_TWO_USABLE_MONS as u8 } else { PLAYER_HAS_ONE_USABLE_MON as u8 }
    }

    /// `u8 GetAbilityBySpecies(u16 species, u8 abilityNum)` (pokemon.c:4504)
    #[allow(unused_variables)]
    pub fn get_ability_by_species(&mut self, species: u16, ability_num: u8) -> u8 {
        let si = self.species_info(species as usize);
        let a = if ability_num != 0 { self.get(si.abilities(1)) } else { self.get(si.abilities(0)) };
        self.set(self.last_used_ability(), a);
        self.get(self.last_used_ability())
    }

    /// `u8 GetMonAbility(struct Pokemon *mon)` (pokemon.c:4514)
    #[allow(unused_variables)]
    pub fn get_mon_ability(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        let ability_num = self.get_mon_data(mon, MON_DATA_ABILITY_NUM) as u8;
        self.get_ability_by_species(species, ability_num)
    }

    /// `void CreateSecretBaseEnemyParty(struct SecretBase *secretBaseRecord)` (pokemon.c:4521)
    #[allow(unused_variables)]
    pub fn create_secret_base_enemy_party(&mut self, secret_base_record: u32 /* struct SecretBase *secretBaseRecord (an address) */) {
        self.unsupported("CreateSecretBaseEnemyParty is not ported")
    }

    /// `u8 GetSecretBaseTrainerPicIndex(void)` (pokemon.c:4555)
    #[allow(unused_variables)]
    pub fn get_secret_base_trainer_pic_index(&mut self) -> u8 {
        self.unsupported("GetSecretBaseTrainerPicIndex is not ported")
    }

    /// `u8 GetSecretBaseTrainerClass(void)` (pokemon.c:4561)
    #[allow(unused_variables)]
    pub fn get_secret_base_trainer_class(&mut self) -> u8 {
        self.unsupported("GetSecretBaseTrainerClass is not ported")
    }

    /// `bool8 IsPlayerPartyAndPokemonStorageFull(void)` (pokemon.c:4567)
    #[allow(unused_variables)]
    pub fn is_player_party_and_pokemon_storage_full(&mut self) -> bool {
        for i in 0..PARTY_SIZE as usize {
            if self.get_mon_data(self.player_party(i).addr, MON_DATA_SPECIES) == SPECIES_NONE {
                return false;
            }
        }
        self.is_pokemon_storage_full()
    }

    /// `bool8 IsPokemonStorageFull(void)` (pokemon.c:4578)
    #[allow(unused_variables)]
    pub fn is_pokemon_storage_full(&mut self) -> bool {
        self.unsupported("IsPokemonStorageFull is not ported")
    }

    /// `void GetSpeciesName(u8 *name, u16 species)` (pokemon.c:4590)
    #[allow(unused_variables)]
    pub fn get_species_name(&mut self, name: u32 /* u8 *name (an address) */, species: u16) {
        let names = self.sym_addr("gSpeciesNames");
        let num_species = self.num_species();
        let mut i: u32 = 0;
        while i <= POKEMON_NAME_LENGTH {
            let c = if species as u32 > num_species { self.r8(names + i) } else { self.r8(names + 11 * species as u32 + i) };
            self.w8(name + i, c);
            if self.r8(name + i) == EOS {
                break;
            }
            i += 1;
        }
        self.w8(name + i, EOS);
    }

    /// `u8 CalculatePPWithBonus(u16 move, u8 ppBonuses, u8 moveIndex)` (pokemon.c:4608)
    #[allow(unused_variables)]
    pub fn calculate_pp_with_bonus(&mut self, move_: u16, pp_bonuses: u8, move_index: u8) -> u8 {
        let base_pp = self.get(self.battle_moves(move_ as usize).pp()) as i32;
        let mask = self.r8(self.sym_addr("gPPUpGetMask") + move_index as u32) as i32;
        (base_pp + ((base_pp * 20 * ((mask & pp_bonuses as i32) >> (2 * move_index as i32))) / 100)) as u8
    }

    /// `void RemoveMonPPBonus(struct Pokemon *mon, u8 moveIndex)` (pokemon.c:4614)
    #[allow(unused_variables)]
    pub fn remove_mon_pp_bonus(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_index: u8) {
        let mut pp_bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
        pp_bonuses &= self.r8(self.sym_addr("gPPUpClearMask") + move_index as u32);
        let p = self.tmp_u8(pp_bonuses);
        self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, p);
    }

    /// `void RemoveBattleMonPPBonus(struct BattlePokemon *mon, u8 moveIndex)` (pokemon.c:4621)
    #[allow(unused_variables)]
    pub fn remove_battle_mon_pp_bonus(&mut self, mon: u32 /* struct BattlePokemon *mon (an address) */, move_index: u8) {
        let mask = self.r8(self.sym_addr("gPPUpClearMask") + move_index as u32);
        self.update(self.bpk(mon).pp_bonuses(), |b| b & mask);
    }

    /// `void CopyPlayerPartyMonToBattleData(u8 battlerId, u8 partyIndex)` (pokemon.c:4626)
    #[allow(unused_variables)]
    pub fn copy_player_party_mon_to_battle_data(&mut self, battler_id: u8, party_index: u8) {
        let mon = self.player_party(party_index as usize).addr;
        let bm = self.battle_mons(battler_id as usize);

        let v = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        self.set(bm.species(), v);
        let v = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
        self.set(bm.item(), v);
        for i in 0..MAX_MON_MOVES as usize {
            let v = self.get_mon_data(mon, MON_DATA_MOVE1 + i as u32) as u16;
            self.set(bm.moves(i), v);
            let v = self.get_mon_data(mon, MON_DATA_PP1 + i as u32) as u8;
            self.set(bm.pp(i), v);
        }
        let v = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
        self.set(bm.pp_bonuses(), v);
        let v = self.get_mon_data(mon, MON_DATA_FRIENDSHIP) as u8;
        self.set(bm.friendship(), v);
        let v = self.get_mon_data(mon, MON_DATA_EXP);
        self.set(bm.experience(), v);
        let v = self.get_mon_data(mon, MON_DATA_HP_IV);
        self.set(bm.hp_iv(), v);
        let v = self.get_mon_data(mon, MON_DATA_ATK_IV);
        self.set(bm.attack_iv(), v);
        let v = self.get_mon_data(mon, MON_DATA_DEF_IV);
        self.set(bm.defense_iv(), v);
        let v = self.get_mon_data(mon, MON_DATA_SPEED_IV);
        self.set(bm.speed_iv(), v);
        let v = self.get_mon_data(mon, MON_DATA_SPATK_IV);
        self.set(bm.sp_attack_iv(), v);
        let v = self.get_mon_data(mon, MON_DATA_SPDEF_IV);
        self.set(bm.sp_defense_iv(), v);
        let v = self.get_mon_data(mon, MON_DATA_PERSONALITY);
        self.set(bm.personality(), v);
        let v = self.get_mon_data(mon, MON_DATA_STATUS);
        self.set(bm.status1(), v);
        let v = self.get_mon_data(mon, MON_DATA_LEVEL) as u8;
        self.set(bm.level(), v);
        let v = self.get_mon_data(mon, MON_DATA_HP) as u16;
        self.set(bm.hp(), v);
        let v = self.get_mon_data(mon, MON_DATA_MAX_HP) as u16;
        self.set(bm.max_hp(), v);
        let v = self.get_mon_data(mon, MON_DATA_ATK) as u16;
        self.set(bm.attack(), v);
        let v = self.get_mon_data(mon, MON_DATA_DEF) as u16;
        self.set(bm.defense(), v);
        let v = self.get_mon_data(mon, MON_DATA_SPEED) as u16;
        self.set(bm.speed(), v);
        let v = self.get_mon_data(mon, MON_DATA_SPATK) as u16;
        self.set(bm.sp_attack(), v);
        let v = self.get_mon_data(mon, MON_DATA_SPDEF) as u16;
        self.set(bm.sp_defense(), v);
        let v = self.get_mon_data(mon, MON_DATA_IS_EGG);
        self.set(bm.is_egg(), v);
        let v = self.get_mon_data(mon, MON_DATA_ABILITY_NUM);
        self.set(bm.ability_num(), v);
        let v = self.get_mon_data(mon, MON_DATA_OT_ID);
        self.set(bm.ot_id(), v);
        let species = self.get(bm.species()) as usize;
        let t = self.get(self.species_info(species).types(0));
        self.set(bm.type1(), t);
        let t = self.get(self.species_info(species).types(1));
        self.set(bm.type2(), t);
        let ability_num = self.get(bm.ability_num()) as u8;
        let a = self.get_ability_by_species(species as u16, ability_num);
        self.set(bm.ability(), a);
        let nickname = self.tmp(12); // POKEMON_NAME_BUFFER_SIZE
        self.get_mon_data3(mon, MON_DATA_NICKNAME as i32, nickname);
        self.string_copy_nickname(bm.nickname(0).addr, nickname);
        self.get_mon_data3(mon, MON_DATA_OT_NAME as i32, bm.ot_name(0).addr);

        let side = self.get_battler_side(battler_id);
        let hp = self.get(bm.hp());
        self.set(self.battle_struct().hp_on_switchout(side as usize), hp);

        for i in 0..NUM_BATTLE_STATS as usize {
            self.set(bm.stat_stages(i), DEFAULT_STAT_STAGE as i8);
        }

        self.set(bm.status2(), 0);
        self.update_sent_pokes_to_opponent_value(battler_id);
        self.clear_temporary_species_sprite_data(battler_id, false);
    }

    /// `bool8 ExecuteTableBasedItemEffect(struct Pokemon *mon, u16 item, u8 partyIndex, u8 moveIndex)` (pokemon.c:4681)
    #[allow(unused_variables)]
    pub fn execute_table_based_item_effect(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, item: u16, party_index: u8, move_index: u8) -> bool {
        self.pokemon_use_item_effects(mon, item, party_index, move_index, false)
    }

    /// `bool8 PokemonUseItemEffects(struct Pokemon *mon, u16 item, u8 partyIndex, u8 moveIndex, bool8 usedByAI)` (pokemon.c:4713)
    #[allow(unused_variables)]
    pub fn pokemon_use_item_effects(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, item: u16, party_index: u8, move_index: u8, used_by_ai: bool) -> bool {
        self.pokemon_use_item_effects_impl(mon, item, party_index, move_index, used_by_ai)
    }

    /// `bool8 HealStatusConditions(struct Pokemon *mon, u32 battlePartyId, u32 healMask, u8 battlerId)` (pokemon.c:5264)
    #[allow(unused_variables)]
    pub fn heal_status_conditions(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battle_party_id: u32, heal_mask: u32, battler_id: u8) -> bool {
        let mut status = self.get_mon_data(mon, MON_DATA_STATUS);
        if status & heal_mask != 0 {
            status &= !heal_mask;
            let p = self.tmp_u32(status);
            self.set_mon_data(mon, MON_DATA_STATUS as i32, p);
            if self.get(self.main().in_battle()) != 0 && battler_id as u32 != MAX_BATTLERS_COUNT {
                self.update(self.battle_mons(battler_id as usize).status1(), |s| s & !heal_mask);
            }
            false
        } else {
            true
        }
    }

    /// `u8 GetItemEffectParamOffset(u16 itemId, u8 effectByte, u8 effectBit)` (pokemon.c:5282)
    #[allow(unused_variables)]
    pub fn get_item_effect_param_offset(&mut self, item_id: u16, effect_byte: u8, effect_bit: u8) -> u8 {
        let mut effect_bit = effect_bit;
        let mut offset: u8 = ITEM_EFFECT_ARG_START as u8;
        let mut temp = self.r32(self.sym_addr("gItemEffectTable") + 4 * (item_id as u32).wrapping_sub(ITEM_POTION));

        if temp == 0 && item_id as u32 != ITEM_ENIGMA_BERRY {
            return 0;
        }
        if item_id as u32 == ITEM_ENIGMA_BERRY {
            let a = self.get(self.active_battler());
            temp = self.enigma_berries(a as usize).item_effect(0).addr;
        }
        let item_effect = temp;

        for i in 0..ITEM_EFFECT_ARG_START as u8 {
            match i {
                0..=3 => {
                    if i == effect_byte {
                        return 0;
                    }
                }
                4 => {
                    let mut effect_flags = self.r8(item_effect + 4);
                    if effect_flags as u32 & ITEM4_PP_UP != 0 {
                        effect_flags &= !(ITEM4_PP_UP as u8);
                    }
                    let mut j: u8 = 0;
                    while effect_flags != 0 {
                        if effect_flags & 1 != 0 {
                            match j {
                                2 | 0 => {
                                    // ITEM4_HEAL_HP (falls through to ITEM4_EV_HP)
                                    if j == 2 && effect_flags as u32 & (ITEM4_REVIVE >> 2) != 0 {
                                        effect_flags &= !((ITEM4_REVIVE >> 2) as u8);
                                    }
                                    if i == effect_byte && effect_flags & effect_bit != 0 {
                                        return offset;
                                    }
                                    offset = offset.wrapping_add(1);
                                }
                                1 | 3 => {
                                    // ITEM4_EV_ATK, ITEM4_HEAL_PP
                                    if i == effect_byte && effect_flags & effect_bit != 0 {
                                        return offset;
                                    }
                                    offset = offset.wrapping_add(1);
                                }
                                7 => {
                                    // ITEM4_EVO_STONE
                                    if i == effect_byte {
                                        return 0;
                                    }
                                }
                                _ => {}
                            }
                        }
                        j = j.wrapping_add(1);
                        effect_flags >>= 1;
                        if i == effect_byte {
                            effect_bit >>= 1;
                        }
                    }
                }
                5 => {
                    let mut effect_flags = self.r8(item_effect + 5);
                    let mut j: u8 = 0;
                    while effect_flags != 0 {
                        if effect_flags & 1 != 0 {
                            match j {
                                0..=6 => {
                                    if i == effect_byte && effect_flags & effect_bit != 0 {
                                        return offset;
                                    }
                                    offset = offset.wrapping_add(1);
                                }
                                7 => {
                                    // ITEM5_FRIENDSHIP_HIGH
                                    if i == effect_byte {
                                        return 0;
                                    }
                                }
                                _ => {}
                            }
                        }
                        j = j.wrapping_add(1);
                        effect_flags >>= 1;
                        if i == effect_byte {
                            effect_bit >>= 1;
                        }
                    }
                }
                _ => {}
            }
        }
        offset
    }

    /// `static void BufferStatRoseMessage(s32 statIdx)` (pokemon.c:5396)
    #[allow(unused_variables)]
    pub fn buffer_stat_rose_message(&mut self, stat_idx: i32) {
        let m = self.get(self.battler_in_menu_id());
        self.set(self.battler_target(), m);
        // display: the stat-rose message text (gBattleTextBuff1/2, gDisplayedStringBattle)
    }

    /// `u8 *UseStatIncreaseItem(u16 itemId)` (pokemon.c:5404) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn use_stat_increase_item(&mut self, item_id: u16) -> u32 {
        let item_effect = if item_id as u32 == ITEM_ENIGMA_BERRY {
            if self.get(self.main().in_battle()) != 0 {
                let m = self.get(self.battler_in_menu_id());
                self.enigma_berries(m as usize).item_effect(0).addr
            } else {
                self.sb1_enigma_item_effect()
            }
        } else {
            self.r32(self.sym_addr("gItemEffectTable") + 4 * (item_id as u32).wrapping_sub(ITEM_POTION))
        };

        let m = self.get(self.battler_in_menu_id());
        self.set(self.potential_item_effect_battler(), m);

        for i in 0..3u32 {
            if self.r8(item_effect + i) as u32 & (ITEM0_X_ATTACK | ITEM1_X_SPEED | ITEM2_X_SPATK) != 0 {
                self.buffer_stat_rose_message((i * 2) as i32);
            }
            if self.r8(item_effect + i) as u32 & (ITEM0_DIRE_HIT | ITEM1_X_DEFEND | ITEM2_X_ACCURACY) != 0 {
                if i != 0 {
                    self.buffer_stat_rose_message((i * 2 + 1) as i32);
                } else {
                    let m = self.get(self.battler_in_menu_id());
                    self.set(self.battler_attacker(), m);
                    // display: gText_PkmnGettingPumped
                }
            }
        }

        if self.r8(item_effect + 3) as u32 & ITEM3_GUARD_SPEC != 0 {
            let m = self.get(self.battler_in_menu_id());
            self.set(self.battler_attacker(), m);
            // display: gText_PkmnShroudedInMist
        }

        self.g.displayed_string_battle
    }

    /// `u8 GetNature(struct Pokemon *mon)` (pokemon.c:5451)
    #[allow(unused_variables)]
    pub fn get_nature(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        (self.get_mon_data(mon, MON_DATA_PERSONALITY) % NUM_NATURES) as u8
    }

    /// `u8 GetNatureFromPersonality(u32 personality)` (pokemon.c:5456)
    #[allow(unused_variables)]
    pub fn get_nature_from_personality(&mut self, personality: u32) -> u8 {
        (personality % NUM_NATURES) as u8
    }

    /// `u16 GetEvolutionTargetSpecies(struct Pokemon *mon, u8 mode, u16 evolutionItem)` (pokemon.c:5461)
    #[allow(unused_variables)]
    pub fn get_evolution_target_species(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, mode: u8, evolution_item: u16) -> u16 {
        self.unsupported("GetEvolutionTargetSpecies is not ported")
    }

    /// `u16 HoennPokedexNumToSpecies(u16 hoennNum)` (pokemon.c:5581)
    #[allow(unused_variables)]
    pub fn hoenn_pokedex_num_to_species(&mut self, hoenn_num: u16) -> u16 {
        self.dex_search("sSpeciesToHoennPokedexNum", hoenn_num)
    }

    /// `u16 NationalPokedexNumToSpecies(u16 nationalNum)` (pokemon.c:5599)
    #[allow(unused_variables)]
    pub fn national_pokedex_num_to_species(&mut self, national_num: u16) -> u16 {
        self.dex_search("sSpeciesToNationalPokedexNum", national_num)
    }

    /// `u16 NationalToHoennOrder(u16 nationalNum)` (pokemon.c:5617)
    #[allow(unused_variables)]
    pub fn national_to_hoenn_order(&mut self, national_num: u16) -> u16 {
        self.dex_search("sHoennToNationalOrder", national_num)
    }

    /// `u16 SpeciesToNationalPokedexNum(u16 species)` (pokemon.c:5635)
    #[allow(unused_variables)]
    pub fn species_to_national_pokedex_num(&mut self, species: u16) -> u16 {
        if species == 0 {
            return 0;
        }
        self.r16(self.sym_addr_in("sSpeciesToNationalPokedexNum", "pokemon.o") + 2 * (species as u32 - 1))
    }

    /// `u16 SpeciesToHoennPokedexNum(u16 species)` (pokemon.c:5643)
    #[allow(unused_variables)]
    pub fn species_to_hoenn_pokedex_num(&mut self, species: u16) -> u16 {
        if species == 0 {
            return 0;
        }
        self.r16(self.sym_addr_in("sSpeciesToHoennPokedexNum", "pokemon.o") + 2 * (species as u32 - 1))
    }

    /// `u16 HoennToNationalOrder(u16 hoennNum)` (pokemon.c:5651)
    #[allow(unused_variables)]
    pub fn hoenn_to_national_order(&mut self, hoenn_num: u16) -> u16 {
        if hoenn_num == 0 {
            return 0;
        }
        self.r16(self.sym_addr_in("sHoennToNationalOrder", "pokemon.o") + 2 * (hoenn_num as u32 - 1))
    }

    /// `u16 SpeciesToCryId(u16 species)` (pokemon.c:5659)
    #[allow(unused_variables)]
    pub fn species_to_cry_id(&mut self, species: u16) -> u16 {
        self.unsupported("SpeciesToCryId is not ported")
    }

    /// `static void UNUSED DrawSpindaSpotsUnused(u16 species, u32 personality, u8 *dest)` (pokemon.c:5756)
    #[allow(unused_variables)]
    pub fn draw_spinda_spots_unused(&mut self, species: u16, personality: u32, dest: u32 /* u8 *dest (an address) */) {
        self.unsupported("DrawSpindaSpotsUnused is not ported")
    }

    /// `void DrawSpindaSpots(u16 species, u32 personality, u8 *dest, bool8 isFrontPic)` (pokemon.c:5764)
    #[allow(unused_variables)]
    pub fn draw_spinda_spots(&mut self, species: u16, personality: u32, dest: u32 /* u8 *dest (an address) */, is_front_pic: bool) {
        self.unsupported("DrawSpindaSpots is not ported")
    }

    /// `void EvolutionRenameMon(struct Pokemon *mon, u16 oldSpecies, u16 newSpecies)` (pokemon.c:5770)
    #[allow(unused_variables)]
    pub fn evolution_rename_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, old_species: u16, new_species: u16) {
        self.unsupported("EvolutionRenameMon is not ported")
    }

    /// `u8 GetPlayerFlankId(void)` (pokemon.c:5781)
    #[allow(unused_variables)]
    pub fn get_player_flank_id(&mut self) -> u8 {
        let mp = self.get_multiplayer_id();
        match self.get(self.link_players(mp as usize).id()) {
            1 | 2 => 1,
            _ => 0,
        }
    }

    /// `u16 GetLinkTrainerFlankId(u8 linkPlayerId)` (pokemon.c:5798)
    #[allow(unused_variables)]
    pub fn get_link_trainer_flank_id(&mut self, link_player_id: u8) -> u16 {
        match self.get(self.link_players(link_player_id as usize).id()) {
            1 | 2 => 1,
            _ => 0,
        }
    }

    /// `s32 GetBattlerMultiplayerId(u16 id)` (pokemon.c:5815)
    #[allow(unused_variables)]
    pub fn get_battler_multiplayer_id(&mut self, id: u16) -> i32 {
        let mut multiplayer_id: i32 = 0;
        while multiplayer_id < 4 {
            // MAX_LINK_PLAYERS
            if self.get(self.link_players(multiplayer_id as usize).id()) == id {
                break;
            }
            multiplayer_id += 1;
        }
        multiplayer_id
    }

    /// `u8 GetTrainerEncounterMusicId(u16 trainerOpponentId)` (pokemon.c:5824)
    #[allow(unused_variables)]
    pub fn get_trainer_encounter_music_id(&mut self, trainer_opponent_id: u16) -> u8 {
        // FireRed's (pokemon.c:5386): TRAINER_ENCOUNTER_MUSIC only.
        if self.firered() {
            return self.get(self.trainers(trainer_opponent_id as usize).encounter_music_gender()) & 0x7F;
        }
        if self.in_battle_pyramid() != 0 {
            self.get_trainer_encounter_music_id_in_battle_pyramid(trainer_opponent_id)
        } else if self.in_trainer_hill_challenge() {
            self.get_trainer_encounter_music_id_in_trainer_hill(trainer_opponent_id)
        } else {
            self.get(self.trainers(trainer_opponent_id as usize).encounter_music_gender()) & 0x7F
        }
    }

    /// `u16 ModifyStatByNature(u8 nature, u16 stat, u8 statIndex)` (pokemon.c:5834)
    #[allow(unused_variables)]
    pub fn modify_stat_by_nature(&mut self, nature: u8, stat: u16, stat_index: u8) -> u16 {
        // Don't modify HP, Accuracy, or Evasion by nature
        if stat_index as u32 <= STAT_HP || stat_index as u32 > NUM_NATURE_STATS {
            return stat;
        }
        // FireRed's table is the static sNatureStatTable.
        let table = if self.firered() { self.sym_addr_in("sNatureStatTable", "pokemon.o") } else { self.sym_addr("gNatureStatTable") };
        let rel = self.r8(table + nature as u32 * NUM_NATURE_STATS + (stat_index as u32 - 1)) as i8;
        // retVal is a u16: the multiplication is truncated before the division.
        let mut ret_val: u16;
        match rel {
            1 => {
                ret_val = (stat as i32 * 110) as u16;
                ret_val /= 100;
            }
            -1 => {
                ret_val = (stat as i32 * 90) as u16;
                ret_val /= 100;
            }
            _ => ret_val = stat,
        }
        ret_val
    }

    /// `void AdjustFriendship(struct Pokemon *mon, u8 event)` (pokemon.c:5876)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:5426) has no ShouldSkipFriendshipChange, its own table
    /// (`sFriendshipEventDeltas`, with the MASSAGE row: the callers pass FireRed's event ids) and
    /// trainer classes: [`Battle::fr_adjust_friendship`].
    pub fn adjust_friendship(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, event: u8) {
        if self.firered() {
            return self.fr_adjust_friendship(mon, event);
        }
        if self.should_skip_friendship_change() {
            return;
        }

        let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
        let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;

        let hold_effect: u8 = if held_item as u32 == ITEM_ENIGMA_BERRY {
            if self.get(self.main().in_battle()) != 0 {
                self.get(self.enigma_berries(0).hold_effect())
            } else {
                self.r8(self.sb1_enigma_hold_effect())
            }
        } else {
            self.item_id_get_hold_effect(held_item)
        };

        if species != 0 && species as u32 != self.species_egg() {
            let mut friendship_level: usize = 0;
            let mut friendship: i16 = self.get_mon_data(mon, MON_DATA_FRIENDSHIP) as i16;

            if friendship > 99 {
                friendship_level += 1;
            }
            if friendship > 199 {
                friendship_level += 1;
            }

            if (event as u32 != FRIENDSHIP_EVENT_WALKING || self.random("AdjustFriendship") & 1 == 0)
                && (event as u32 != FRIENDSHIP_EVENT_LEAGUE_BATTLE || self.is_league_battle())
            {
                let mut mod_: i8 = self.r8(self.sym_addr_in("sFriendshipEventModifiers", "pokemon.o") + 3 * event as u32 + friendship_level as u32) as i8;
                if mod_ > 0 && hold_effect as u32 == HOLD_EFFECT_FRIENDSHIP_UP {
                    mod_ = ((150 * mod_ as i32) / 100) as i8;
                }
                friendship = (friendship as i32 + mod_ as i32) as i16;
                if mod_ > 0 {
                    if self.get_mon_data(mon, MON_DATA_POKEBALL) == ITEM_LUXURY_BALL {
                        friendship = friendship.wrapping_add(1);
                    }
                    if self.get_mon_data(mon, MON_DATA_MET_LOCATION) == self.get_current_region_map_section_id() as u32 {
                        friendship = friendship.wrapping_add(1);
                    }
                }
                if friendship < 0 {
                    friendship = 0;
                }
                if friendship as i32 > MAX_FRIENDSHIP as i32 {
                    friendship = MAX_FRIENDSHIP as i16;
                }
                let p = self.tmp_u16(friendship as u16);
                self.set_mon_data(mon, MON_DATA_FRIENDSHIP as i32, p);
            }
        }
    }

    /// `void MonGainEVs(struct Pokemon *mon, u16 defeatedSpecies)` (pokemon.c:5932)
    #[allow(unused_variables)]
    pub fn mon_gain_e_vs(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, defeated_species: u16) {
        let mut evs = [0u8; 6];
        let mut ev_increase: u16 = 0;
        let mut total_evs: u16 = 0;

        for i in 0..NUM_STATS as usize {
            evs[i] = self.get_mon_data(mon, MON_DATA_HP_EV + i as u32) as u8;
            total_evs = total_evs.wrapping_add(evs[i] as u16);
        }

        for i in 0..NUM_STATS as usize {
            if total_evs as u32 >= MAX_TOTAL_EVS {
                break;
            }

            let multiplier: i32 = if self.check_party_has_had_pokerus(mon, 0) != 0 { 2 } else { 1 };

            let si = self.species_info(defeated_species as usize);
            match i as u32 {
                STAT_HP => ev_increase = (self.get(si.ev_yield_hp()) as i32 * multiplier) as u16,
                STAT_ATK => ev_increase = (self.get(si.ev_yield_attack()) as i32 * multiplier) as u16,
                STAT_DEF => ev_increase = (self.get(si.ev_yield_defense()) as i32 * multiplier) as u16,
                STAT_SPEED => ev_increase = (self.get(si.ev_yield_speed()) as i32 * multiplier) as u16,
                STAT_SPATK => ev_increase = (self.get(si.ev_yield_sp_attack()) as i32 * multiplier) as u16,
                STAT_SPDEF => ev_increase = (self.get(si.ev_yield_sp_defense()) as i32 * multiplier) as u16,
                _ => {}
            }

            let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
            let hold_effect: u8 = if held_item as u32 == ITEM_ENIGMA_BERRY {
                if self.get(self.main().in_battle()) != 0 {
                    self.get(self.enigma_berries(0).hold_effect())
                } else {
                    self.r8(self.sb1_enigma_hold_effect())
                }
            } else {
                self.item_id_get_hold_effect(held_item)
            };

            if hold_effect as u32 == HOLD_EFFECT_MACHO_BRACE {
                ev_increase = ev_increase.wrapping_mul(2);
            }

            if total_evs as i32 + ev_increase as i16 as i32 > MAX_TOTAL_EVS as i32 {
                ev_increase = ((ev_increase as i16 as i32 + MAX_TOTAL_EVS as i32) - (total_evs as i32 + ev_increase as i32)) as u16;
            }

            if evs[i] as i32 + ev_increase as i16 as i32 > MAX_PER_STAT_EVS as i32 {
                let val1: i32 = ev_increase as i16 as i32 + MAX_PER_STAT_EVS as i32;
                let val2: i32 = evs[i] as i32 + ev_increase as i32;
                ev_increase = (val1 - val2) as u16;
            }

            evs[i] = evs[i].wrapping_add(ev_increase as u8);
            total_evs = total_evs.wrapping_add(ev_increase);
            let p = self.tmp_u8(evs[i]);
            self.set_mon_data(mon, (MON_DATA_HP_EV + i as u32) as i32, p);
        }
    }

    /// `u16 GetMonEVCount(struct Pokemon *mon)` (pokemon.c:6011)
    #[allow(unused_variables)]
    pub fn get_mon_ev_count(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u16 {
        let mut count: u16 = 0;
        for i in 0..NUM_STATS {
            count = count.wrapping_add(self.get_mon_data(mon, MON_DATA_HP_EV + i) as u16);
        }
        count
    }

    /// `void RandomlyGivePartyPokerus(struct Pokemon *party)` (pokemon.c:6022)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:5598) is an empty stub.
    pub fn randomly_give_party_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */) {
        if self.firered() {
            return;
        }
        let psize = Pokemon::sizeof(self.l);
        let mut rnd = self.random("RandomlyGivePartyPokerus");
        if rnd == 0x4000 || rnd == 0x8000 || rnd == 0xC000 {
            let mut mon;
            loop {
                loop {
                    rnd = self.random("RandomlyGivePartyPokerus") % PARTY_SIZE as u16;
                    mon = party + rnd as u32 * psize;
                    if self.get_mon_data(mon, MON_DATA_SPECIES) != 0 {
                        break;
                    }
                }
                if self.get_mon_data(mon, MON_DATA_IS_EGG) == 0 {
                    break;
                }
            }

            if self.check_party_has_had_pokerus(party, (1u32 << rnd) as u8) == 0 {
                let mut rnd2: u8;
                loop {
                    rnd2 = self.random("RandomlyGivePartyPokerus") as u8;
                    if rnd2 & 0x7 != 0 {
                        break;
                    }
                }
                if rnd2 & 0xF0 != 0 {
                    rnd2 &= 0x7;
                }
                rnd2 |= rnd2 << 4;
                rnd2 &= 0xF3;
                rnd2 = rnd2.wrapping_add(1);
                let p = self.tmp_u8(rnd2);
                self.set_mon_data(party + rnd as u32 * psize, MON_DATA_POKERUS as i32, p);
            }
        }
    }

    /// `u8 CheckPartyPokerus(struct Pokemon *party, u8 selection)` (pokemon.c:6062)
    #[allow(unused_variables)]
    pub fn check_party_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */, selection: u8) -> u8 {
        self.check_party_pokerus_impl(party, selection, 0xF)
    }

    /// `u8 CheckPartyHasHadPokerus(struct Pokemon *party, u8 selection)` (pokemon.c:6090)
    #[allow(unused_variables)]
    pub fn check_party_has_had_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */, selection: u8) -> u8 {
        self.check_party_pokerus_impl(party, selection, 0xFF)
    }

    /// `void UpdatePartyPokerusTime(u16 days)` (pokemon.c:6118)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:5663) is an empty stub.
    pub fn update_party_pokerus_time(&mut self, days: u16) {
        if self.firered() {
            return;
        }
        for i in 0..PARTY_SIZE as usize {
            let mon = self.player_party(i).addr;
            if self.get_mon_data(mon, MON_DATA_SPECIES) != 0 {
                let mut pokerus = self.get_mon_data(mon, MON_DATA_POKERUS) as u8;
                if pokerus & 0xF != 0 {
                    if ((pokerus & 0xF) as u16) < days || days > 4 {
                        pokerus &= 0xF0;
                    } else {
                        pokerus = pokerus.wrapping_sub(days as u8);
                    }
                    if pokerus == 0 {
                        pokerus = 0x10;
                    }
                    let p = self.tmp_u8(pokerus);
                    self.set_mon_data(mon, MON_DATA_POKERUS as i32, p);
                }
            }
        }
    }

    /// `void PartySpreadPokerus(struct Pokemon *party)` (pokemon.c:6142)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:5668) is an empty stub.
    pub fn party_spread_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */) {
        if self.firered() {
            return;
        }
        let psize = Pokemon::sizeof(self.l);
        if self.random("PartySpreadPokerus") % 3 == 0 {
            let mut i: u32 = 0;
            while i < PARTY_SIZE {
                if self.get_mon_data(party + i * psize, MON_DATA_SPECIES) != 0 {
                    let pokerus = self.get_mon_data(party + i * psize, MON_DATA_POKERUS) as u8;
                    let cur_pokerus = pokerus;
                    if pokerus != 0 && pokerus & 0xF != 0 {
                        // Spread to adjacent party members.
                        if i != 0 && self.get_mon_data(party + (i - 1) * psize, MON_DATA_POKERUS) & 0xF0 == 0 {
                            let p = self.tmp_u8(cur_pokerus);
                            self.set_mon_data(party + (i - 1) * psize, MON_DATA_POKERUS as i32, p);
                        }
                        if i != PARTY_SIZE - 1 && self.get_mon_data(party + (i + 1) * psize, MON_DATA_POKERUS) & 0xF0 == 0 {
                            let p = self.tmp_u8(cur_pokerus);
                            self.set_mon_data(party + (i + 1) * psize, MON_DATA_POKERUS as i32, p);
                            i += 1;
                        }
                    }
                }
                i += 1;
            }
        }
    }

    /// `bool8 TryIncrementMonLevel(struct Pokemon *mon)` (pokemon.c:6172)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:5684): [`Battle::fr_try_increment_mon_level`].
    pub fn try_increment_mon_level(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> bool {
        if self.firered() {
            return self.fr_try_increment_mon_level(mon);
        }
        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        let next_level = (self.get_mon_data(mon, MON_DATA_LEVEL) as u8).wrapping_add(1);
        let mut exp_points = self.get_mon_data(mon, MON_DATA_EXP);
        let gr = self.get(self.species_info(species as usize).growth_rate()) as usize;
        let max_exp = self.get(self.experience_tables(gr, MAX_LEVEL as usize));
        if exp_points > max_exp {
            exp_points = max_exp;
            let p = self.tmp_u32(exp_points);
            self.set_mon_data(mon, MON_DATA_EXP as i32, p);
        }
        if next_level as u32 > MAX_LEVEL || exp_points < self.get(self.experience_tables(gr, next_level as usize)) {
            false
        } else {
            let p = self.tmp_u8(next_level);
            self.set_mon_data(mon, MON_DATA_LEVEL as i32, p);
            true
        }
    }

    /// `u32 CanMonLearnTMHM(struct Pokemon *mon, u8 tm)` (pokemon.c:6193)
    #[allow(unused_variables)]
    pub fn can_mon_learn_tmhm(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, tm: u8) -> u32 {
        self.unsupported("CanMonLearnTMHM is not ported")
    }

    /// `u32 CanSpeciesLearnTMHM(u16 species, u8 tm)` (pokemon.c:6223)
    #[allow(unused_variables)]
    pub fn can_species_learn_tmhm(&mut self, species: u16, tm: u8) -> u32 {
        self.unsupported("CanSpeciesLearnTMHM is not ported")
    }

    /// `u8 GetMoveRelearnerMoves(struct Pokemon *mon, u16 *moves)` (pokemon.c:6251)
    #[allow(unused_variables)]
    pub fn get_move_relearner_moves(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, moves: u32 /* u16 *moves (an address) */) -> u8 {
        self.unsupported("GetMoveRelearnerMoves is not ported")
    }

    /// `u8 GetLevelUpMovesBySpecies(u16 species, u16 *moves)` (pokemon.c:6290)
    #[allow(unused_variables)]
    pub fn get_level_up_moves_by_species(&mut self, species: u16, moves: u32 /* u16 *moves (an address) */) -> u8 {
        self.unsupported("GetLevelUpMovesBySpecies is not ported")
    }

    /// `u8 GetNumberOfRelearnableMoves(struct Pokemon *mon)` (pokemon.c:6301)
    #[allow(unused_variables)]
    pub fn get_number_of_relearnable_moves(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("GetNumberOfRelearnableMoves is not ported")
    }

    /// `u16 SpeciesToPokedexNum(u16 species)` (pokemon.c:6344)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:5821): the national number, or 0xFFFF past Mew without the
    /// National Dex (the stp build: nor `FLAG_STP_ALLOW_EVOLUTION`).
    pub fn species_to_pokedex_num(&mut self, species: u16) -> u16 {
        if self.firered() {
            let species = self.species_to_national_pokedex_num(species);
            if !self.is_national_pokedex_enabled()
                && !(self.e.stp && self.flag_get(firered::FLAG_STP_ALLOW_EVOLUTION as u16))
                && species as u32 > firered::KANTO_SPECIES_END
            {
                return 0xFFFF;
            }
            return species;
        }
        if self.is_national_pokedex_enabled() {
            self.species_to_national_pokedex_num(species)
        } else {
            let s = self.species_to_hoenn_pokedex_num(species);
            if s as u32 <= self.hoenn_dex_count() { s } else { 0xFFFF }
        }
    }

    /// `bool32 IsSpeciesInHoennDex(u16 species)` (pokemon.c:6359)
    #[allow(unused_variables)]
    pub fn is_species_in_hoenn_dex(&mut self, species: u16) -> bool {
        self.species_to_hoenn_pokedex_num(species) as u32 <= self.hoenn_dex_count()
    }

    /// `void ClearBattleMonForms(void)` (pokemon.c:6367)
    #[allow(unused_variables)]
    pub fn clear_battle_mon_forms(&mut self) {
        for i in 0..MAX_BATTLERS_COUNT as usize {
            self.set(self.battle_mon_forms(i), 0);
        }
    }

    /// `u16 GetBattleBGM(void)` (pokemon.c:6374)
    #[allow(unused_variables)]
    pub fn get_battle_bgm(&mut self) -> u16 {
        // display: music
        0
    }

    /// `void PlayBattleBGM(void)` (pokemon.c:6431)
    #[allow(unused_variables)]
    pub fn play_battle_bgm(&mut self) {
        // display: music (ResetMapMusic, m4aMPlayAllStop, PlayBGM)
    }

    /// `void PlayMapChosenOrBattleBGM(u16 songId)` (pokemon.c:6438)
    #[allow(unused_variables)]
    pub fn play_map_chosen_or_battle_bgm(&mut self, song_id: u16) {
        // display: music
    }

    /// `void CreateTask_PlayMapChosenOrBattleBGM(u16 songId)` (pokemon.c:6451)
    #[allow(unused_variables)]
    pub fn create_task_play_map_chosen_or_battle_bgm(&mut self, song_id: u16) {
        // display: music
    }

    /// `static void Task_PlayMapChosenOrBattleBGM(u8 taskId)` (pokemon.c:6462)
    #[allow(unused_variables)]
    pub fn task_play_map_chosen_or_battle_bgm(&mut self, task_id: u8) {
        // display: music
    }

    /// `bool32 IsHMMove2(u16 move)` (pokemon.c:6514)
    #[allow(unused_variables)]
    pub fn is_hm_move2(&mut self, move_: u16) -> bool {
        let table = self.sym_addr_in("sHMMoves", "pokemon.o");
        let mut i = 0u32;
        while self.r16(table + 2 * i) != 0xFFFF {
            // HM_MOVES_END
            let m = self.r16(table + 2 * i);
            i += 1;
            if m == move_ {
                return true;
            }
        }
        false
    }

    /// `bool8 IsMonSpriteNotFlipped(u16 species)` (pokemon.c:6525)
    #[allow(unused_variables)]
    pub fn is_mon_sprite_not_flipped(&mut self, species: u16) -> bool {
        self.get(self.species_info(species as usize).no_flip()) != 0
    }

    /// `s8 GetMonFlavorRelation(struct Pokemon *mon, u8 flavor)` (pokemon.c:6530)
    #[allow(unused_variables)]
    pub fn get_mon_flavor_relation(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, flavor: u8) -> i8 {
        let nature = self.get_nature(mon);
        let table = self.flavor_table();
        self.r8(table + nature as u32 * 5 + flavor as u32) as i8
    }

    /// `s8 GetFlavorRelationByPersonality(u32 personality, u8 flavor)` (pokemon.c:6536)
    #[allow(unused_variables)]
    pub fn get_flavor_relation_by_personality(&mut self, personality: u32, flavor: u8) -> i8 {
        let nature = self.get_nature_from_personality(personality);
        let table = self.flavor_table();
        self.r8(table + nature as u32 * 5 + flavor as u32) as i8
    }

    /// `bool8 IsTradedMon(struct Pokemon *mon)` (pokemon.c:6542)
    #[allow(unused_variables)]
    pub fn is_traded_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> bool {
        let ot_name = self.tmp(PLAYER_NAME_LENGTH as usize + 1);
        self.get_mon_data3(mon, MON_DATA_OT_NAME as i32, ot_name);
        let ot_id = self.get_mon_data(mon, MON_DATA_OT_ID);
        self.is_other_trainer(ot_id, ot_name)
    }

    /// `bool8 IsOtherTrainer(u32 otId, u8 *otName)` (pokemon.c:6551)
    #[allow(unused_variables)]
    pub fn is_other_trainer(&mut self, ot_id: u32, ot_name: u32 /* u8 *otName (an address) */) -> bool {
        let sb2 = self.sb2();
        if ot_id == self.r32(sb2 + SB2_PLAYER_TRAINER_ID) {
            let mut i = 0u32;
            while self.r8(ot_name + i) != EOS {
                if self.r8(ot_name + i) != self.r8(sb2 + SB2_PLAYER_NAME + i) {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        true
    }

    /// `void MonRestorePP(struct Pokemon *mon)` (pokemon.c:6569)
    #[allow(unused_variables)]
    pub fn mon_restore_pp(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        self.box_mon_restore_pp(mon);
    }

    /// `void BoxMonRestorePP(struct BoxPokemon *boxMon)` (pokemon.c:6574)
    #[allow(unused_variables)]
    pub fn box_mon_restore_pp(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        for i in 0..MAX_MON_MOVES {
            if self.get_box_mon_data(box_mon, MON_DATA_MOVE1 + i) != 0 {
                let m = self.get_box_mon_data(box_mon, MON_DATA_MOVE1 + i) as u16;
                let bonus = self.get_box_mon_data(box_mon, MON_DATA_PP_BONUSES) as u16;
                let pp = self.calculate_pp_with_bonus(m, bonus as u8, i as u8);
                let p = self.tmp_u8(pp);
                self.set_box_mon_data(box_mon, (MON_DATA_PP1 + i) as i32, p);
            }
        }
    }

    /// `void SetMonPreventsSwitchingString(void)` (pokemon.c:6590)
    #[allow(unused_variables)]
    pub fn set_mon_prevents_switching_string(&mut self) {
        let bs = self.battle_struct();
        let a = self.get(bs.ability_preventing_switchout());
        self.set(self.last_used_ability(), a);
        // display: the "X prevents switching" text (gBattleTextBuff1/2, gStringVar4)
    }

    /// `static s32 GetWildMonTableIdInAlteringCave(u16 species)` (pokemon.c:6609)
    #[allow(unused_variables)]
    pub fn get_wild_mon_table_id_in_altering_cave(&mut self, species: u16) -> i32 {
        let table = self.sym_addr_in("sAlteringCaveWildMonHeldItems", "pokemon.o");
        let n = self.e.sym_in("sAlteringCaveWildMonHeldItems", Some("pokemon.o")).map_or(0, |s| s.size / 4);
        for i in 0..n {
            if self.r16(table + 4 * i) == species {
                return i as i32;
            }
        }
        0
    }

    /// `void SetWildMonHeldItem(void)` (pokemon.c:6618)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon.c:6018): [`Battle::fr_set_wild_mon_held_item`].
    pub fn set_wild_mon_held_item(&mut self) {
        if self.firered() {
            return self.fr_set_wild_mon_held_item();
        }
        if self.get(self.battle_type_flags()) & (BATTLE_TYPE_LEGENDARY | BATTLE_TYPE_TRAINER | em::BATTLE_TYPE_PYRAMID | em::BATTLE_TYPE_PIKE) == 0 {
            let rnd = self.random("SetWildMonHeldItem") % 100;
            let enemy0 = self.enemy_party(0).addr;
            let species = self.get_mon_data(enemy0, MON_DATA_SPECIES) as u16;
            let mut chance_no_item: u16 = 45;
            let mut chance_not_rare: u16 = 95;
            let player0 = self.player_party(0).addr;
            if self.get_mon_data(player0, MON_DATA_SANITY_IS_EGG) == 0 && self.get_mon_ability(player0) as u32 == ABILITY_COMPOUND_EYES {
                chance_no_item = 20;
                chance_not_rare = 80;
            }
            let si = self.species_info(species as usize);
            if self.r16(self.sym_addr("gMapHeader") + MAP_HEADER_LAYOUT_ID) == LAYOUT_ALTERING_CAVE {
                let altering_cave_id = self.get_wild_mon_table_id_in_altering_cave(species);
                if altering_cave_id != 0 {
                    // In active Altering Cave, use special item list
                    if rnd < chance_not_rare {
                        return;
                    }
                    let item = self.sym_addr_in("sAlteringCaveWildMonHeldItems", "pokemon.o") + 4 * altering_cave_id as u32 + 2;
                    self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, item);
                } else {
                    // In inactive Altering Cave, use normal items
                    if rnd < chance_no_item {
                        return;
                    }
                    if rnd < chance_not_rare {
                        self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_common().addr);
                    } else {
                        self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_rare().addr);
                    }
                }
            } else if self.get(si.item_common()) == self.get(si.item_rare()) && self.get(si.item_common()) as u32 != ITEM_NONE {
                // Both held items are the same, 100% chance to hold item
                self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_common().addr);
            } else {
                if rnd < chance_no_item {
                    return;
                }
                if rnd < chance_not_rare {
                    self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_common().addr);
                } else {
                    self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_rare().addr);
                }
            }
        }
    }

    /// `bool8 IsMonShiny(struct Pokemon *mon)` (pokemon.c:6673)
    #[allow(unused_variables)]
    pub fn is_mon_shiny(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> bool {
        let ot_id = self.get_mon_data(mon, MON_DATA_OT_ID);
        let personality = self.get_mon_data(mon, MON_DATA_PERSONALITY);
        self.is_shiny_ot_id_personality(ot_id, personality)
    }

    /// `bool8 IsShinyOtIdPersonality(u32 otId, u32 personality)` (pokemon.c:6680)
    #[allow(unused_variables)]
    pub fn is_shiny_ot_id_personality(&mut self, ot_id: u32, personality: u32) -> bool {
        let shiny_value = (ot_id >> 16) ^ (ot_id & 0xFFFF) ^ (personality >> 16) ^ (personality & 0xFFFF);
        shiny_value < SHINY_ODDS
    }

    /// `static void Task_AnimateAfterDelay(u8 taskId)` (pokemon.c:6724)
    #[allow(unused_variables)]
    pub fn task_animate_after_delay(&mut self, task_id: u8) {
        // display
    }

    /// `static void Task_PokemonSummaryAnimateAfterDelay(u8 taskId)` (pokemon.c:6733)
    #[allow(unused_variables)]
    pub fn task_pokemon_summary_animate_after_delay(&mut self, task_id: u8) {
        // display
    }

    /// `void BattleAnimateFrontSprite(struct Sprite *sprite, u16 species, bool8 noCry, u8 panMode)` (pokemon.c:6743)
    #[allow(unused_variables)]
    pub fn battle_animate_front_sprite(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16, no_cry: bool, pan_mode: u8) {
        // display: sprite animation (and the cry)
    }

    /// `void DoMonFrontSpriteAnimation(struct Sprite *sprite, u16 species, bool8 noCry, u8 panModeAnimFlag)` (pokemon.c:6751)
    #[allow(unused_variables)]
    pub fn do_mon_front_sprite_animation(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16, no_cry: bool, pan_mode_anim_flag: u8) {
        // display: sprite animation (and the cry)
    }

    /// `void PokemonSummaryDoMonAnimation(struct Sprite *sprite, u16 species, bool8 oneFrame)` (pokemon.c:6798)
    #[allow(unused_variables)]
    pub fn pokemon_summary_do_mon_animation(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16, one_frame: bool) {
        // display
    }

    /// `void StopPokemonAnimationDelayTask(void)` (pokemon.c:6819)
    #[allow(unused_variables)]
    pub fn stop_pokemon_animation_delay_task(&mut self) {
        // display
    }

    /// `void BattleAnimateBackSprite(struct Sprite *sprite, u16 species)` (pokemon.c:6826)
    #[allow(unused_variables)]
    pub fn battle_animate_back_sprite(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16) {
        // display: sprite animation
    }

    /// `static u8 UNUSED GetOwnOpposingLinkMultiBattlerId(bool8 rightSide)` (pokemon.c:6841)
    #[allow(unused_variables)]
    pub fn get_own_opposing_link_multi_battler_id(&mut self, right_side: bool) -> u8 {
        self.unsupported("GetOwnOpposingLinkMultiBattlerId is not ported")
    }

    /// `u8 GetOpposingLinkMultiBattlerId(bool8 rightSide, u8 multiplayerId)` (pokemon.c:6865)
    #[allow(unused_variables)]
    pub fn get_opposing_link_multi_battler_id(&mut self, right_side: bool, multiplayer_id: u8) -> u8 {
        self.unsupported("GetOpposingLinkMultiBattlerId is not ported")
    }

    /// `u16 FacilityClassToPicIndex(u16 facilityClass)` (pokemon.c:6888)
    #[allow(unused_variables)]
    pub fn facility_class_to_pic_index(&mut self, facility_class: u16) -> u16 {
        self.r8(self.sym_addr("gFacilityClassToPicIndex") + facility_class as u32) as u16
    }

    /// `u16 PlayerGenderToFrontTrainerPicId(u8 playerGender)` (pokemon.c:6893)
    #[allow(unused_variables)]
    pub fn player_gender_to_front_trainer_pic_id(&mut self, player_gender: u8) -> u16 {
        self.em_only("PlayerGenderToFrontTrainerPicId");
        if player_gender as u32 != MALE {
            self.facility_class_to_pic_index(FACILITY_CLASS_MAY as u16)
        } else {
            self.facility_class_to_pic_index(FACILITY_CLASS_BRENDAN as u16)
        }
    }

    /// `void HandleSetPokedexFlag(u16 nationalNum, u8 caseId, u32 personality)` (pokemon.c:6901)
    #[allow(unused_variables)]
    pub fn handle_set_pokedex_flag(&mut self, national_num: u16, case_id: u8, personality: u32) {
        let get_flag_case_id = if case_id == FLAG_SET_SEEN { FLAG_GET_SEEN } else { FLAG_GET_CAUGHT };
        if self.get_set_pokedex_flag(national_num, get_flag_case_id) == 0 {
            // don't set if it's already set
            self.get_set_pokedex_flag(national_num, case_id);
            if self.national_pokedex_num_to_species(national_num) as u32 == SPECIES_UNOWN {
                let sb2 = self.sb2();
                self.w32(sb2 + SB2_POKEDEX_UNOWN_PERSONALITY, personality);
            }
            if self.national_pokedex_num_to_species(national_num) as u32 == SPECIES_SPINDA {
                let sb2 = self.sb2();
                self.w32(sb2 + SB2_POKEDEX_SPINDA_PERSONALITY, personality);
            }
        }
    }

    /// `bool8 HasTwoFramesAnimation(u16 species)` (pokemon.c:6928)
    #[allow(unused_variables)]
    pub fn has_two_frames_animation(&mut self, species: u16) -> bool {
        let s = species as u32;
        s != SPECIES_CASTFORM && s != SPECIES_DEOXYS && s != SPECIES_SPINDA && s != SPECIES_UNOWN
    }

    /// `static bool8 ShouldSkipFriendshipChange(void)` (pokemon.c:6936)
    #[allow(unused_variables)]
    ///
    /// Emerald only: FireRed has no such function, and its callers' FireRed paths do not call it.
    pub fn should_skip_friendship_change(&mut self) -> bool {
        self.em_only("ShouldSkipFriendshipChange");
        let in_battle = self.get(self.main().in_battle()) != 0;
        if in_battle && self.get(self.battle_type_flags()) & em::BATTLE_TYPE_FRONTIER != 0 {
            return true;
        }
        if !in_battle && (self.in_battle_pike() || self.in_battle_pyramid() != 0) {
            return true;
        }
        false
    }

    /// `static void InitMonSpritesGfx_Battle(struct MonSpritesGfxManager* gfx)` (pokemon.c:6962)
    #[allow(unused_variables)]
    pub fn init_mon_sprites_gfx_battle(&mut self, gfx: u32 /* struct MonSpritesGfxManager* gfx (an address) */) {
        self.unsupported("InitMonSpritesGfx_Battle is not ported")
    }

    /// `static void InitMonSpritesGfx_FullParty(struct MonSpritesGfxManager* gfx)` (pokemon.c:6975)
    #[allow(unused_variables)]
    pub fn init_mon_sprites_gfx_full_party(&mut self, gfx: u32 /* struct MonSpritesGfxManager* gfx (an address) */) {
        self.unsupported("InitMonSpritesGfx_FullParty is not ported")
    }

    /// `struct MonSpritesGfxManager *CreateMonSpritesGfxManager(u8 managerId, u8 mode)` (pokemon.c:6990) (returns `struct MonSpritesGfxManager *`: an address)
    #[allow(unused_variables)]
    pub fn create_mon_sprites_gfx_manager(&mut self, manager_id: u8, mode: u8) -> u32 {
        self.unsupported("CreateMonSpritesGfxManager is not ported")
    }

    /// `void DestroyMonSpritesGfxManager(u8 managerId)` (pokemon.c:7087)
    #[allow(unused_variables)]
    pub fn destroy_mon_sprites_gfx_manager(&mut self, manager_id: u8) {
        self.unsupported("DestroyMonSpritesGfxManager is not ported")
    }

    /// `u8 *MonSpritesGfxManager_GetSpritePtr(u8 managerId, u8 spriteNum)` (pokemon.c:7111) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn mon_sprites_gfx_manager_get_sprite_ptr(&mut self, manager_id: u8, sprite_num: u8) -> u32 {
        self.unsupported("MonSpritesGfxManager_GetSpritePtr is not ported")
    }

}

/// characters.h.
pub(crate) const EOS: u8 = 0xFF;
pub(crate) const EXT_CTRL_CODE_BEGIN: u8 = 0xFC;
const EXT_CTRL_CODE_JPN: u8 = 0x15;
const EXT_CTRL_CODE_ENG: u8 = 0x16;

/// `GetSubstruct`'s orders: the substruct index of types 0..3 for each `personality % 24`.
const SUBSTRUCT_ORDER: [[u8; 4]; 24] = [
    [0, 1, 2, 3],
    [0, 1, 3, 2],
    [0, 2, 1, 3],
    [0, 3, 1, 2],
    [0, 2, 3, 1],
    [0, 3, 2, 1],
    [1, 0, 2, 3],
    [1, 0, 3, 2],
    [2, 0, 1, 3],
    [3, 0, 1, 2],
    [2, 0, 3, 1],
    [3, 0, 2, 1],
    [1, 2, 0, 3],
    [1, 3, 0, 2],
    [2, 1, 0, 3],
    [3, 1, 0, 2],
    [2, 3, 0, 1],
    [3, 2, 0, 1],
    [1, 2, 3, 0],
    [1, 3, 2, 0],
    [2, 1, 3, 0],
    [3, 1, 2, 0],
    [2, 3, 1, 0],
    [3, 2, 1, 0],
];

/// `struct MapHeader`'s `mapLayoutId` (both Emerald builds).
pub(crate) const MAP_HEADER_LAYOUT_ID: u32 = 18;
/// `LAYOUT_ALTERING_CAVE` (Emerald).
const LAYOUT_ALTERING_CAVE: u16 = 420;
/// `pokedex.h`'s `FLAG_GET_SEEN` .. `FLAG_SET_CAUGHT`.
pub(crate) const FLAG_GET_SEEN: u8 = 0;
pub(crate) const FLAG_GET_CAUGHT: u8 = 1;
pub(crate) const FLAG_SET_SEEN: u8 = 2;
pub(crate) const FLAG_SET_CAUGHT: u8 = 3;
/// Emerald's `FACILITY_CLASS_MAY` / `FACILITY_CLASS_BRENDAN`.
const FACILITY_CLASS_MAY: u32 = crate::consts::emerald::FACILITY_CLASS_MAY;
const FACILITY_CLASS_BRENDAN: u32 = crate::consts::emerald::FACILITY_CLASS_BRENDAN;

/// The pokemon.c helpers the port adds (macros and shared code of the functions above).
impl<'e> Battle<'e> {
    #[inline]
    pub(crate) fn pmon(&self, a: u32) -> Pokemon {
        Pokemon::at(a, self.l)
    }

    #[inline]
    pub(crate) fn bmon(&self, a: u32) -> BoxPokemon {
        BoxPokemon::at(a, self.l)
    }

    #[inline]
    pub(crate) fn bpk(&self, a: u32) -> BattlePokemon {
        BattlePokemon::at(a, self.l)
    }

    /// `NUM_SPECIES` (= `SPECIES_EGG`) of this build: `sSpeciesToNationalPokedexNum` has
    /// `NUM_SPECIES - 1` entries (413 in the stp build, 412 in the cartridge).
    pub(crate) fn num_species(&self) -> u32 {
        match self.e.sym_in("sSpeciesToNationalPokedexNum", Some("pokemon.o")) {
            Some(s) => s.size / 2 + 1,
            None => self.unsupported("sSpeciesToNationalPokedexNum is not in this build's symbols"),
        }
    }

    /// `SPECIES_EGG` (= `NUM_SPECIES`).
    #[inline]
    pub(crate) fn species_egg(&self) -> u32 {
        self.num_species()
    }

    /// `HOENN_DEX_COUNT`: `HOENN_DEX_BACKPORT` (203) in the stp build, `HOENN_DEX_DEOXYS` (202) in
    /// the cartridge (the stp build has the one more species).
    fn hoenn_dex_count(&self) -> u32 {
        if self.num_species() > 412 { 203 } else { 202 }
    }

    /// Emerald only (save block offsets, Emerald's constants): FireRed hands the battle over.
    #[inline]
    pub(crate) fn em_only(&self, what: &str) {
        if !self.emerald() {
            self.unsupported(format!("{what}: FireRed's version is not ported"));
        }
    }

    /// `SET16`: `data[0] + (data[1] << 8)`.
    #[inline]
    fn set16(&self, data: u32) -> u16 {
        (self.r8(data) as u32 + ((self.r8(data + 1) as u32) << 8)) as u16
    }

    /// `SET32`.
    #[inline]
    fn set32(&self, data: u32) -> u32 {
        self.r8(data) as u32 + ((self.r8(data + 1) as u32) << 8) + ((self.r8(data + 2) as u32) << 16) + ((self.r8(data + 3) as u32) << 24)
    }

    /// The level loop of `GetLevelFromMonExp` / `GetLevelFromBoxMonExp`.
    fn level_from_exp(&self, species: u16, exp: u32) -> u8 {
        let gr = self.get(self.species_info(species as usize).growth_rate()) as usize;
        let mut level: i32 = 1;
        while level as u32 <= MAX_LEVEL && self.get(self.experience_tables(gr, level as usize)) <= exp {
            level += 1;
        }
        (level - 1) as u8
    }

    /// `APPLY_STAT_MOD(var, mon, stat, statIndex)`: the value `var` gets.
    fn apply_stat_mod(&self, mon: BattlePokemon, stat: u16, stat_index: u32) -> i32 {
        let stage = self.get(mon.stat_stages(stat_index as usize)) as u8 as usize;
        let mut v = stat as i32 * self.get(self.stat_stage_ratios(stage, 0)) as i32;
        let d = self.get(self.stat_stage_ratios(stage, 1)) as i32;
        v = self.div_i32(v, d, "APPLY_STAT_MOD");
        v
    }

    /// C's signed division (`__divsi3`).
    #[inline]
    pub(crate) fn div_i32(&self, a: i32, b: i32, func: &str) -> i32 {
        if b == 0 {
            self.unsupported(format!("division by zero in {func}"));
        }
        a.wrapping_div(b)
    }

    /// `IS_LEAGUE_BATTLE`.
    fn is_league_battle(&self) -> bool {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_TRAINER == 0 {
            return false;
        }
        let a = self.get(self.trainer_battle_opponent_a());
        let c = self.get(self.trainers(a as usize).trainer_class()) as u32;
        c == crate::consts::emerald::TRAINER_CLASS_ELITE_FOUR || c == crate::consts::emerald::TRAINER_CLASS_LEADER || c == crate::consts::emerald::TRAINER_CLASS_CHAMPION
    }

    /// `gPokeblockFlavorCompatibilityTable` (Emerald) / the static
    /// `sPokeblockFlavorCompatibilityTable` (FireRed).
    fn flavor_table(&self) -> u32 {
        if self.firered() {
            self.sym_addr_in("sPokeblockFlavorCompatibilityTable", "pokemon.o")
        } else {
            self.sym_addr("gPokeblockFlavorCompatibilityTable")
        }
    }

    /// FireRed's `AdjustFriendship` (pokemon.c:5426).
    fn fr_adjust_friendship(&mut self, mon: u32, event: u8) {
        let species = self.get_mon_data(mon, MON_DATA_SPECIES_OR_EGG) as u16;
        let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
        let hold_effect: u8 = if held_item as u32 == ITEM_ENIGMA_BERRY {
            if self.get(self.main().in_battle()) != 0 {
                self.get(self.enigma_berries(0).hold_effect())
            } else {
                self.r8(self.sb1_enigma_hold_effect())
            }
        } else {
            self.item_id_get_hold_effect(held_item)
        };

        if species != 0 && species as u32 != self.species_egg() {
            // Friendship level refers to the column in sFriendshipEventDeltas.
            let mut friendship_level: u8 = 0;
            let mut friendship: i16 = self.get_mon_data(mon, MON_DATA_FRIENDSHIP) as i16;
            if friendship >= 100 {
                friendship_level += 1;
            }
            if friendship >= 200 {
                friendship_level += 1;
            }

            if event as u32 == FRIENDSHIP_EVENT_WALKING {
                // 50% chance every 128 steps
                if self.random("AdjustFriendship") & 1 != 0 {
                    return;
                }
            }
            if event as u32 == FRIENDSHIP_EVENT_LEAGUE_BATTLE {
                // Only if it's a trainer battle with league progression significance
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_TRAINER == 0 {
                    return;
                }
                let a = self.get(self.trainer_battle_opponent_a());
                let c = self.get(self.trainers(a as usize).trainer_class()) as u32;
                if !(c == firered::TRAINER_CLASS_LEADER || c == firered::TRAINER_CLASS_ELITE_FOUR || c == firered::TRAINER_CLASS_CHAMPION) {
                    return;
                }
            }

            let table = self.sym_addr_in("sFriendshipEventDeltas", "pokemon.o");
            let mut delta: i8 = self.r8(table + 3 * event as u32 + friendship_level as u32) as i8;
            if delta > 0 && hold_effect as u32 == HOLD_EFFECT_FRIENDSHIP_UP {
                // 50% increase, rounding down
                delta = ((150 * delta as i32) / 100) as i8;
            }

            friendship = (friendship as i32 + delta as i32) as i16;
            if delta > 0 {
                if self.get_mon_data(mon, MON_DATA_POKEBALL) == ITEM_LUXURY_BALL {
                    friendship = friendship.wrapping_add(1);
                }
                if self.get_mon_data(mon, MON_DATA_MET_LOCATION) == self.get_current_region_map_section_id() as u32 {
                    friendship = friendship.wrapping_add(1);
                }
            }

            if friendship < 0 {
                friendship = 0;
            }
            if friendship as i32 > MAX_FRIENDSHIP as i32 {
                friendship = MAX_FRIENDSHIP as i16;
            }

            let p = self.tmp_u16(friendship as u16);
            self.set_mon_data(mon, MON_DATA_FRIENDSHIP as i32, p);
        }
    }

    /// FireRed's `SetWildMonHeldItem` (pokemon.c:6018).
    fn fr_set_wild_mon_held_item(&mut self) {
        if self.get(self.battle_type_flags()) & (firered::BATTLE_TYPE_POKEDUDE | BATTLE_TYPE_LEGENDARY | BATTLE_TYPE_TRAINER) == 0 {
            let rnd = self.random("SetWildMonHeldItem") % 100;
            let enemy0 = self.enemy_party(0).addr;
            let species = self.get_mon_data(enemy0, MON_DATA_SPECIES) as u16;
            let si = self.species_info(species as usize);
            if self.get(si.item_common()) == self.get(si.item_rare()) {
                // Both held items are the same, 100% chance to hold item
                self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_common().addr);
                return;
            }

            if rnd > 44 {
                if rnd <= 94 {
                    self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_common().addr);
                } else {
                    self.set_mon_data(enemy0, MON_DATA_HELD_ITEM as i32, si.item_rare().addr);
                }
            }
        }
    }

    /// FireRed's `TryIncrementMonLevel` (pokemon.c:5684) and its `SetMonExpWithMaxLevelCheck`.
    fn fr_try_increment_mon_level(&mut self, mon: u32) -> bool {
        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as u16;
        let level = self.get_mon_data(mon, MON_DATA_LEVEL) as u8;
        let new_level = level.wrapping_add(1);
        let exp = self.get_mon_data(mon, MON_DATA_EXP);
        let gr = self.get(self.species_info(species as usize).growth_rate()) as usize;

        if (level as u32) < MAX_LEVEL {
            if exp > self.get(self.experience_tables(gr, new_level as usize)) {
                let p = self.tmp_u8(new_level);
                self.set_mon_data(mon, MON_DATA_LEVEL as i32, p);
                self.fr_set_mon_exp_with_max_level_check(mon, gr, exp);
                true
            } else {
                false
            }
        } else {
            self.fr_set_mon_exp_with_max_level_check(mon, gr, exp);
            false
        }
    }

    /// FireRed's `SetMonExpWithMaxLevelCheck` (pokemon.c:5674); `gr`: the species' growth rate.
    fn fr_set_mon_exp_with_max_level_check(&mut self, mon: u32, gr: usize, data: u32) {
        let max = self.get(self.experience_tables(gr, MAX_LEVEL as usize));
        if data > max {
            let p = self.tmp_u32(max);
            self.set_mon_data(mon, MON_DATA_EXP as i32, p);
        }
    }

    /// FireRed's EV cases of `PokemonUseItemEffects` (ITEM4_EV_HP/ATK, ITEM5_EV_*): raises only
    /// (`itemEffect[idx]` is a `u8`); `None` is `return TRUE`.
    fn fr_item_ev_change(&mut self, mon: u32, ev_field: u32, item_effect: u32, idx: &mut u8, ret_val: &mut bool) -> Option<()> {
        let ev_count = self.get_mon_ev_count(mon) as u32;

        // Has EV increase limit already been reached?
        if ev_count >= MAX_TOTAL_EVS {
            return None;
        }
        let mut data: u32 = self.get_mon_data(mon, ev_field);
        if data < EV_ITEM_RAISE_LIMIT {
            let e = self.r8(item_effect + *idx as u32) as u32;
            // Limit the increase
            let mut ev_delta: u32 = if data.wrapping_add(e) > EV_ITEM_RAISE_LIMIT {
                EV_ITEM_RAISE_LIMIT.wrapping_sub(data.wrapping_add(e)).wrapping_add(e)
            } else {
                e
            };
            if ev_count.wrapping_add(ev_delta) > MAX_TOTAL_EVS {
                ev_delta = ev_delta.wrapping_add(MAX_TOTAL_EVS.wrapping_sub(ev_count.wrapping_add(ev_delta)));
            }

            // Update EVs and stats
            data = data.wrapping_add(ev_delta);
            let p = self.tmp_u32(data);
            self.set_mon_data(mon, ev_field as i32, p);
            self.calculate_mon_stats(mon);
            *idx = idx.wrapping_add(1);
            *ret_val = false;
        }
        Some(())
    }

    /// The search loop of `HoennPokedexNumToSpecies`, `NationalPokedexNumToSpecies` and
    /// `NationalToHoennOrder` over a `u16[NUM_SPECIES - 1]` table of pokemon.c.
    fn dex_search(&self, table: &str, num: u16) -> u16 {
        if num == 0 {
            return 0;
        }
        let t = self.sym_addr_in(table, "pokemon.o");
        let last = self.num_species() - 1;
        let mut i: u32 = 0;
        while i < last && self.r16(t + 2 * i) != num {
            i += 1;
        }
        if i == last {
            return 0;
        }
        (i + 1) as u16
    }

    /// `CheckPartyPokerus` (`mask` 0xF) and `CheckPartyHasHadPokerus` (`mask` 0xFF).
    fn check_party_pokerus_impl(&mut self, party: u32, selection: u8, mask: u32) -> u8 {
        let psize = Pokemon::sizeof(self.l);
        let mut ret_val: u8 = 0;
        let mut party_index: u32 = 0;
        let mut cur_bit: u32 = 1;
        let mut selection = selection;
        if selection != 0 {
            loop {
                if selection & 1 != 0 && self.get_mon_data(party + party_index * psize, MON_DATA_POKERUS) & mask != 0 {
                    ret_val |= cur_bit as u8;
                }
                party_index += 1;
                cur_bit <<= 1;
                selection >>= 1;
                if selection == 0 {
                    break;
                }
            }
        } else if self.get_mon_data(party, MON_DATA_POKERUS) & mask != 0 {
            ret_val = 1;
        }
        ret_val
    }

    /// `UPDATE_FRIENDSHIP_FROM_ITEM()` of `PokemonUseItemEffects`.
    #[allow(clippy::too_many_arguments)]
    ///
    /// FireRed's (pokemon.c:3962): `if (retVal == 0 && friendshipChange == 0)`, and `retVal` is
    /// left as it is.
    fn update_friendship_from_item(&mut self, mon: u32, ret_val: &mut bool, friendship_only: bool, friendship_change: &mut i8, item_effect: u32, item_effect_param: u8, hold_effect: u8) {
        let fr = self.firered();
        let go = if fr { !*ret_val && *friendship_change == 0 } else { (!*ret_val || friendship_only) && !self.should_skip_friendship_change() && *friendship_change == 0 };
        if go {
            *friendship_change = self.r8(item_effect + item_effect_param as u32) as i8;
            let mut friendship = self.get_mon_data(mon, MON_DATA_FRIENDSHIP) as i32;
            if *friendship_change > 0 && hold_effect as u32 == HOLD_EFFECT_FRIENDSHIP_UP {
                friendship += 150 * *friendship_change as i32 / 100;
            } else {
                friendship += *friendship_change as i32;
            }
            if *friendship_change > 0 {
                if self.get_mon_data(mon, MON_DATA_POKEBALL) == ITEM_LUXURY_BALL {
                    friendship += 1;
                }
                if self.get_mon_data(mon, MON_DATA_MET_LOCATION) == self.get_current_region_map_section_id() as u32 {
                    friendship += 1;
                }
            }
            if friendship < 0 {
                friendship = 0;
            }
            if friendship > MAX_FRIENDSHIP as i32 {
                friendship = MAX_FRIENDSHIP as i32;
            }
            let p = self.tmp_u32(friendship as u32);
            self.set_mon_data(mon, MON_DATA_FRIENDSHIP as i32, p);
            if !fr {
                *ret_val = false;
            }
        }
    }

    /// `MOVE_IS_PERMANENT(battler, moveSlot)`.
    fn move_is_permanent(&self, battler: u8, move_slot: u32) -> bool {
        self.get(self.battle_mons(battler as usize).status2()) & STATUS2_TRANSFORMED == 0
            && self.get(self.disable_structs(battler as usize).mimicked_moves()) & (1 << move_slot) == 0
    }

    /// The EV case of `PokemonUseItemEffects` (ITEM4_EV_HP/ATK and ITEM5_EV_*): `None` is
    /// `return TRUE`, `Some(advance)` says whether the loop goes on to the update (`break` is
    /// `Some(false)` with nothing written).
    #[allow(clippy::too_many_arguments)]
    fn item_ev_change(&mut self, mon: u32, ev_field: u32, item_effect: u32, item_effect_param: &mut u8, friendship_only: &mut bool, ret_val: &mut bool) -> Option<()> {
        let ev_count = self.get_mon_ev_count(mon);
        let mut temp2: u32 = self.r8(item_effect + *item_effect_param as u32) as u32;
        let mut data_signed = self.get_mon_data(mon, ev_field) as i32;
        let ev_change = temp2 as u8 as i8;

        if ev_change > 0 {
            // Has EV increase limit already been reached?
            if ev_count as u32 >= MAX_TOTAL_EVS {
                return None;
            }
            if data_signed >= EV_ITEM_RAISE_LIMIT as i32 {
                return Some(());
            }

            // Limit the increase
            if data_signed + ev_change as i32 > EV_ITEM_RAISE_LIMIT as i32 {
                temp2 = (EV_ITEM_RAISE_LIMIT as i32 - (data_signed + ev_change as i32) + ev_change as i32) as u32;
            } else {
                temp2 = ev_change as i32 as u32;
            }

            if (ev_count as u32).wrapping_add(temp2) > MAX_TOTAL_EVS {
                temp2 = temp2.wrapping_add(MAX_TOTAL_EVS.wrapping_sub((ev_count as u32).wrapping_add(temp2)));
            }

            data_signed = data_signed.wrapping_add(temp2 as i32);
        } else {
            if data_signed == 0 {
                // No EVs to lose, but make sure friendship updates anyway
                *friendship_only = true;
                *item_effect_param = item_effect_param.wrapping_add(1);
                return Some(());
            }
            data_signed += ev_change as i32;
            if data_signed < 0 {
                data_signed = 0;
            }
        }

        // Update EVs and stats
        let p = self.tmp_u32(data_signed as u32);
        self.set_mon_data(mon, ev_field as i32, p);
        self.calculate_mon_stats(mon);
        *item_effect_param = item_effect_param.wrapping_add(1);
        *ret_val = false;
        Some(())
    }

    /// `PokemonUseItemEffects`.
    ///
    /// FireRed's (pokemon.c:3987) differs in `IS_POKEMON_ITEM`, the EV items (raises only), PP Max
    /// (no 5-PP minimum) and the friendship macro; marked `fr` below.
    fn pokemon_use_item_effects_impl(&mut self, mon: u32, item: u16, party_index: u8, move_index: u8, used_by_ai: bool) -> bool {
        let fr = self.firered();
        let mut data_unsigned: u32;
        let mut ret_val = true;
        let mut item_effect_param: u8 = ITEM_EFFECT_ARG_START as u8;
        let mut temp1: u32;
        let mut temp2: u32;
        let mut friendship_change: i8 = 0;
        let mut battler_id: u8 = MAX_BATTLERS_COUNT as u8;
        let mut friendship_only = false;
        let in_battle = |b: &Battle| b.get(b.main().in_battle()) != 0;
        let ev_constants = self.sym_addr_in("sGetMonDataEVConstants", "pokemon.o");
        let pp_up_get_mask = self.sym_addr("gPPUpGetMask");
        let pp_up_clear_mask = self.sym_addr("gPPUpClearMask");
        let pp_up_add_values = self.sym_addr("gPPUpAddValues");

        // Get item hold effect
        let held_item = self.get_mon_data(mon, MON_DATA_HELD_ITEM) as u16;
        let hold_effect: u8 = if held_item as u32 == ITEM_ENIGMA_BERRY {
            if in_battle(self) {
                let m = self.get(self.battler_in_menu_id());
                self.get(self.enigma_berries(m as usize).hold_effect())
            } else {
                self.r8(self.sb1_enigma_hold_effect())
            }
        } else {
            self.item_id_get_hold_effect(held_item)
        };

        // Get battler id (if relevant)
        let m = self.get(self.battler_in_menu_id());
        self.set(self.potential_item_effect_battler(), m);
        if in_battle(self) {
            self.set(self.active_battler(), m);
            let active = self.get(self.active_battler());
            let mut i: i32 = (self.get_battler_side(active) != B_SIDE_PLAYER as u8) as i32;
            while i < self.get(self.battlers_count()) as i32 {
                if self.get(self.battler_party_indexes(i as usize)) == party_index as u16 {
                    battler_id = i as u8;
                    break;
                }
                i += 2;
            }
        } else {
            self.set(self.active_battler(), 0);
            battler_id = MAX_BATTLERS_COUNT as u8;
        }

        // Skip using the item if it won't do anything
        let has_effect = if self.e.encrypted {
            // pret: ITEM_HAS_EFFECT(item) is (item >= ITEM_POTION && item <= MAX_BERRY_INDEX)
            // (FireRed's IS_POKEMON_ITEM the same)
            item as u32 >= ITEM_POTION && item as u32 <= ITEM_ENIGMA_BERRY
        } else if fr {
            // stp FireRed: IS_POKEMON_ITEM(item) is (item >= ITEM_POTION && item <= ITEMS_COUNT)
            item as u32 >= ITEM_POTION && item as u32 <= firered::ITEMS_COUNT
        } else {
            // stp: (item >= ITEM_POTION && item < ITEMS_COUNT)
            item as u32 >= ITEM_POTION && (item as u32) < crate::consts::emerald::ITEMS_COUNT
        };
        if !has_effect {
            return true;
        }
        let table = self.sym_addr("gItemEffectTable");
        if self.r32(table + 4 * (item as u32 - ITEM_POTION)) == 0 && item as u32 != ITEM_ENIGMA_BERRY {
            return true;
        }

        // Get item effect
        let item_effect: u32 = if item as u32 == ITEM_ENIGMA_BERRY {
            if in_battle(self) {
                let a = self.get(self.active_battler());
                self.enigma_berries(a as usize).item_effect(0).addr
            } else {
                self.sb1_enigma_item_effect()
            }
        } else {
            self.r32(table + 4 * (item as u32 - ITEM_POTION))
        };

        // Do item effect
        for i in 0..ITEM_EFFECT_ARG_START {
            let e = self.r8(item_effect + i) as u32;
            match i {
                // Handle ITEM0 effects (infatuation, Dire Hit, X Attack). ITEM0_SACRED_ASH is handled in party_menu.c
                0 => {
                    // Cure infatuation
                    if e & ITEM0_INFATUATION != 0
                        && in_battle(self)
                        && battler_id as u32 != MAX_BATTLERS_COUNT
                        && self.get(self.battle_mons(battler_id as usize).status2()) & STATUS2_INFATUATION != 0
                    {
                        self.update(self.battle_mons(battler_id as usize).status2(), |s| s & !STATUS2_INFATUATION);
                        ret_val = false;
                    }

                    // Dire Hit
                    let a = self.get(self.active_battler()) as usize;
                    if e & ITEM0_DIRE_HIT != 0 && self.get(self.battle_mons(a).status2()) & STATUS2_FOCUS_ENERGY == 0 {
                        self.update(self.battle_mons(a).status2(), |s| s | STATUS2_FOCUS_ENERGY);
                        ret_val = false;
                    }

                    // X Attack
                    if self.item_stat_boost(e & ITEM0_X_ATTACK, STAT_ATK, 0) {
                        ret_val = false;
                    }
                }
                // Handle ITEM1 effects (in-battle stat boosting effects)
                1 => {
                    // X Defend
                    if self.item_stat_boost(e & ITEM1_X_DEFEND, STAT_DEF, 4) {
                        ret_val = false;
                    }
                    // X Speed
                    if self.item_stat_boost(e & ITEM1_X_SPEED, STAT_SPEED, 0) {
                        ret_val = false;
                    }
                }
                // Handle ITEM2 effects (more stat boosting effects)
                2 => {
                    // X Accuracy
                    if self.item_stat_boost(e & ITEM2_X_ACCURACY, STAT_ACC, 4) {
                        ret_val = false;
                    }
                    // X Sp Attack
                    if self.item_stat_boost(e & ITEM2_X_SPATK, STAT_SPATK, 0) {
                        ret_val = false;
                    }
                }
                // Handle ITEM3 effects (Guard Spec, Rare Candy, cure status)
                3 => {
                    // Guard Spec
                    let a = self.get(self.active_battler());
                    let side = self.get_battler_side(a) as usize;
                    if e & ITEM3_GUARD_SPEC != 0 && self.get(self.side_timers(side).mist_timer()) == 0 {
                        let side = self.get_battler_side(a) as usize;
                        self.set(self.side_timers(side).mist_timer(), 5);
                        ret_val = false;
                    }

                    // Rare Candy
                    if e & ITEM3_LEVEL_UP != 0 && self.get_mon_data(mon, MON_DATA_LEVEL) != MAX_LEVEL {
                        let species = self.get_mon_data(mon, MON_DATA_SPECIES) as usize;
                        let gr = self.get(self.species_info(species).growth_rate()) as usize;
                        let lvl = self.get_mon_data(mon, MON_DATA_LEVEL) as usize;
                        data_unsigned = self.get(self.experience_tables(gr, lvl + 1));
                        let p = self.tmp_u32(data_unsigned);
                        self.set_mon_data(mon, MON_DATA_EXP as i32, p);
                        self.calculate_mon_stats(mon);
                        ret_val = false;
                    }

                    // Cure status
                    if e & ITEM3_SLEEP != 0 && !self.heal_status_conditions(mon, party_index as u32, STATUS1_SLEEP, battler_id) {
                        if battler_id as u32 != MAX_BATTLERS_COUNT {
                            self.update(self.battle_mons(battler_id as usize).status2(), |s| s & !STATUS2_NIGHTMARE);
                        }
                        ret_val = false;
                    }
                    if e & ITEM3_POISON != 0 && !self.heal_status_conditions(mon, party_index as u32, STATUS1_PSN_ANY | STATUS1_TOXIC_COUNTER, battler_id) {
                        ret_val = false;
                    }
                    if e & ITEM3_BURN != 0 && !self.heal_status_conditions(mon, party_index as u32, STATUS1_BURN, battler_id) {
                        ret_val = false;
                    }
                    if e & ITEM3_FREEZE != 0 && !self.heal_status_conditions(mon, party_index as u32, STATUS1_FREEZE, battler_id) {
                        ret_val = false;
                    }
                    if e & ITEM3_PARALYSIS != 0 && !self.heal_status_conditions(mon, party_index as u32, STATUS1_PARALYSIS, battler_id) {
                        ret_val = false;
                    }
                    if e & ITEM3_CONFUSION != 0
                        && in_battle(self)
                        && battler_id as u32 != MAX_BATTLERS_COUNT
                        && self.get(self.battle_mons(battler_id as usize).status2()) & STATUS2_CONFUSION != 0
                    {
                        self.update(self.battle_mons(battler_id as usize).status2(), |s| s & !STATUS2_CONFUSION);
                        ret_val = false;
                    }
                }
                // Handle ITEM4 effects (Change HP/Atk EVs, HP heal, PP heal, PP up, Revive, and evolution stones)
                4 => {
                    let mut effect_flags: u8 = e as u8;

                    // PP Up
                    if effect_flags as u32 & ITEM4_PP_UP != 0 {
                        effect_flags &= !(ITEM4_PP_UP as u8);
                        let mask = self.r8(pp_up_get_mask + move_index as u32) as u32;
                        data_unsigned = (self.get_mon_data(mon, MON_DATA_PP_BONUSES) & mask) >> (move_index as u32 * 2);
                        let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_index as u32) as u16;
                        let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                        temp1 = self.calculate_pp_with_bonus(mv, bonuses, move_index) as u32;
                        if data_unsigned <= 2 && temp1 > 4 {
                            data_unsigned = self.get_mon_data(mon, MON_DATA_PP_BONUSES) + self.r8(pp_up_add_values + move_index as u32) as u32;
                            let p = self.tmp_u32(data_unsigned);
                            self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, p);

                            let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_index as u32) as u16;
                            data_unsigned = (self.calculate_pp_with_bonus(mv, data_unsigned as u8, move_index) as u32).wrapping_sub(temp1);
                            data_unsigned = self.get_mon_data(mon, MON_DATA_PP1 + move_index as u32).wrapping_add(data_unsigned);
                            let p = self.tmp_u32(data_unsigned);
                            self.set_mon_data(mon, (MON_DATA_PP1 + move_index as u32) as i32, p);
                            ret_val = false;
                        }
                    }
                    temp1 = 0;

                    // Loop through and try each of the remaining ITEM4 effects
                    while effect_flags != 0 {
                        if effect_flags & 1 != 0 {
                            match temp1 {
                                0 | 1 => {
                                    // ITEM4_EV_HP, ITEM4_EV_ATK
                                    if fr {
                                        let field = self.r8(ev_constants + temp1) as u32;
                                        if self.fr_item_ev_change(mon, field, item_effect, &mut item_effect_param, &mut ret_val).is_none() {
                                            return true;
                                        }
                                    } else {
                                        let field = self.r8(ev_constants + temp1) as u32;
                                        if self.item_ev_change(mon, field, item_effect, &mut item_effect_param, &mut friendship_only, &mut ret_val).is_none() {
                                            return true;
                                        }
                                    }
                                }
                                2 => 'heal: {
                                    // ITEM4_HEAL_HP
                                    // If Revive, update number of times revive has been used
                                    if effect_flags as u32 & (ITEM4_REVIVE >> 2) != 0 {
                                        if self.get_mon_data(mon, MON_DATA_HP) != 0 {
                                            item_effect_param = item_effect_param.wrapping_add(1);
                                            break 'heal;
                                        }
                                        if in_battle(self) {
                                            let active = self.get(self.active_battler());
                                            if battler_id as u32 != MAX_BATTLERS_COUNT {
                                                self.update(self.absent_battler_flags(), |f| f & !(1u8 << battler_id));
                                                let bpi = self.get(self.battler_party_indexes(battler_id as usize)) as u8;
                                                let pid = self.get_party_id_from_battle_party_id(bpi);
                                                self.copy_player_party_mon_to_battle_data(battler_id, pid);
                                                if self.get_battler_side(active) == B_SIDE_PLAYER as u8 && self.get(self.battle_results().num_revives_used()) < 255 {
                                                    self.update(self.battle_results().num_revives_used(), |n| n + 1);
                                                }
                                            } else {
                                                self.update(self.absent_battler_flags(), |f| f & !(1u8 << ((active ^ 2) & 7)));
                                                if self.get_battler_side(active) == B_SIDE_PLAYER as u8 && self.get(self.battle_results().num_revives_used()) < 255 {
                                                    self.update(self.battle_results().num_revives_used(), |n| n + 1);
                                                }
                                            }
                                        }
                                    } else if self.get_mon_data(mon, MON_DATA_HP) == 0 {
                                        item_effect_param = item_effect_param.wrapping_add(1);
                                        break 'heal;
                                    }

                                    // Get amount of HP to restore
                                    data_unsigned = self.r8(item_effect + item_effect_param as u32) as u32;
                                    item_effect_param = item_effect_param.wrapping_add(1);
                                    match data_unsigned {
                                        // ITEM6_HEAL_HP_FULL is ((u8) -1) (consts.rs has -1)
                                        x if x == ITEM6_HEAL_HP_FULL as u8 as u32 => {
                                            data_unsigned = self.get_mon_data(mon, MON_DATA_MAX_HP).wrapping_sub(self.get_mon_data(mon, MON_DATA_HP));
                                        }
                                        x if x == ITEM6_HEAL_HP_HALF as u8 as u32 => {
                                            data_unsigned = self.get_mon_data(mon, MON_DATA_MAX_HP) / 2;
                                            if data_unsigned == 0 {
                                                data_unsigned = 1;
                                            }
                                        }
                                        x if x == ITEM6_HEAL_HP_LVL_UP as u8 as u32 => {
                                            data_unsigned = self.get(self.battle_scripting().level_up_hp()) as u32;
                                        }
                                        _ => {}
                                    }

                                    // Only restore HP if not at max health
                                    if self.get_mon_data(mon, MON_DATA_MAX_HP) != self.get_mon_data(mon, MON_DATA_HP) {
                                        if !used_by_ai {
                                            // Restore HP
                                            data_unsigned = self.get_mon_data(mon, MON_DATA_HP).wrapping_add(data_unsigned);
                                            if data_unsigned > self.get_mon_data(mon, MON_DATA_MAX_HP) {
                                                data_unsigned = self.get_mon_data(mon, MON_DATA_MAX_HP);
                                            }
                                            let p = self.tmp_u32(data_unsigned);
                                            self.set_mon_data(mon, MON_DATA_HP as i32, p);

                                            // Update battler (if applicable)
                                            if in_battle(self) && battler_id as u32 != MAX_BATTLERS_COUNT {
                                                self.set(self.battle_mons(battler_id as usize).hp(), data_unsigned as u16);
                                                let active = self.get(self.active_battler());
                                                if effect_flags as u32 & (ITEM4_REVIVE >> 2) == 0 && self.get_battler_side(active) == B_SIDE_PLAYER as u8 {
                                                    if self.get(self.battle_results().num_healing_items_used()) < 255 {
                                                        self.update(self.battle_results().num_healing_items_used(), |n| n + 1);
                                                    }
                                                    temp2 = active as u32;
                                                    self.set(self.active_battler(), battler_id);
                                                    self.btl_controller_emit_get_mon_data(BUFFER_A as u8, REQUEST_ALL_BATTLE as u8, 0);
                                                    let a = self.get(self.active_battler());
                                                    self.mark_battler_for_controller_exec(a);
                                                    self.set(self.active_battler(), temp2 as u8);
                                                }
                                            }
                                        } else {
                                            self.set(self.battle_move_damage(), (data_unsigned as i32).wrapping_neg());
                                        }
                                        ret_val = false;
                                    }
                                    effect_flags &= !((ITEM4_REVIVE >> 2) as u8);
                                }
                                3 => {
                                    // ITEM4_HEAL_PP
                                    if effect_flags as u32 & (ITEM4_HEAL_PP_ONE >> 3) == 0 {
                                        // Heal PP for all moves
                                        temp2 = 0;
                                        while (temp2 as i32) < MAX_MON_MOVES as i32 {
                                            data_unsigned = self.get_mon_data(mon, MON_DATA_PP1 + temp2);
                                            let mut move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + temp2) as u16;
                                            let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                            if data_unsigned != self.calculate_pp_with_bonus(move_id, bonuses, temp2 as u8) as u32 {
                                                data_unsigned = data_unsigned.wrapping_add(self.r8(item_effect + item_effect_param as u32) as u32);
                                                move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + temp2) as u16; // Redundant
                                                let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                                if data_unsigned > self.calculate_pp_with_bonus(move_id, bonuses, temp2 as u8) as u32 {
                                                    move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + temp2) as u16; // Redundant
                                                    let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                                    data_unsigned = self.calculate_pp_with_bonus(move_id, bonuses, temp2 as u8) as u32;
                                                }
                                                let p = self.tmp_u32(data_unsigned);
                                                self.set_mon_data(mon, (MON_DATA_PP1 + temp2) as i32, p);

                                                // Heal battler PP too (if applicable)
                                                if in_battle(self) && battler_id as u32 != MAX_BATTLERS_COUNT && self.move_is_permanent(battler_id, temp2) {
                                                    self.set(self.battle_mons(battler_id as usize).pp(temp2 as usize), data_unsigned as u8);
                                                }
                                                ret_val = false;
                                            }
                                            temp2 += 1;
                                        }
                                        item_effect_param = item_effect_param.wrapping_add(1);
                                    } else {
                                        // Heal PP for one move
                                        let mi = move_index as u32;
                                        data_unsigned = self.get_mon_data(mon, MON_DATA_PP1 + mi);
                                        let mut move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + mi) as u16;
                                        let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                        if data_unsigned != self.calculate_pp_with_bonus(move_id, bonuses, move_index) as u32 {
                                            data_unsigned = data_unsigned.wrapping_add(self.r8(item_effect + item_effect_param as u32) as u32);
                                            item_effect_param = item_effect_param.wrapping_add(1);
                                            move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + mi) as u16; // Redundant
                                            let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                            if data_unsigned > self.calculate_pp_with_bonus(move_id, bonuses, move_index) as u32 {
                                                move_id = self.get_mon_data(mon, MON_DATA_MOVE1 + mi) as u16; // Redundant
                                                let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                                data_unsigned = self.calculate_pp_with_bonus(move_id, bonuses, move_index) as u32;
                                            }
                                            let p = self.tmp_u32(data_unsigned);
                                            self.set_mon_data(mon, (MON_DATA_PP1 + mi) as i32, p);

                                            // Heal battler PP too (if applicable)
                                            if in_battle(self) && battler_id as u32 != MAX_BATTLERS_COUNT && self.move_is_permanent(battler_id, mi) {
                                                self.set(self.battle_mons(battler_id as usize).pp(mi as usize), data_unsigned as u8);
                                            }
                                            ret_val = false;
                                        }
                                    }
                                }
                                // cases 4-6 are ITEM4_HEAL_PP_ONE, ITEM4_PP_UP, and ITEM4_REVIVE, which
                                // are already handled above by other cases or before the loop
                                7 => {
                                    // ITEM4_EVO_STONE
                                    let target_species = self.get_evolution_target_species(mon, EVO_MODE_ITEM_USE as u8, item);
                                    if target_species as u32 != SPECIES_NONE {
                                        self.begin_evolution_scene(mon, target_species, false, party_index);
                                        return false;
                                    }
                                }
                                _ => {}
                            }
                        }
                        temp1 += 1;
                        effect_flags >>= 1;
                    }
                }
                // Handle ITEM5 effects (Change Def/SpDef/SpAtk/Speed EVs, PP Max, and friendship changes)
                5 => {
                    let mut effect_flags: u8 = e as u8;
                    temp1 = 0;

                    // Loop through and try each of the ITEM5 effects
                    while effect_flags != 0 {
                        if effect_flags & 1 != 0 {
                            match temp1 {
                                0..=3 => {
                                    // ITEM5_EV_DEF, ITEM5_EV_SPEED, ITEM5_EV_SPDEF, ITEM5_EV_SPATK
                                    if fr {
                                        let field = self.r8(ev_constants + temp1 + 2) as u32;
                                        if self.fr_item_ev_change(mon, field, item_effect, &mut item_effect_param, &mut ret_val).is_none() {
                                            return true;
                                        }
                                    } else {
                                        let field = self.r8(ev_constants + temp1 + 2) as u32;
                                        if self.item_ev_change(mon, field, item_effect, &mut item_effect_param, &mut friendship_only, &mut ret_val).is_none() {
                                            return true;
                                        }
                                    }
                                }
                                4 if fr => {
                                    // ITEM5_PP_MAX (FireRed: no 5-PP minimum; the PP read inside)
                                    let mask = self.r8(pp_up_get_mask + move_index as u32) as u32;
                                    data_unsigned = (self.get_mon_data(mon, MON_DATA_PP_BONUSES) & mask) >> (move_index as u32 * 2);
                                    // Check if 3 PP Ups have been applied already
                                    if data_unsigned < 3 {
                                        let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_index as u32) as u16;
                                        let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                        let ev_delta = self.calculate_pp_with_bonus(mv, bonuses, move_index) as u32;
                                        data_unsigned = self.get_mon_data(mon, MON_DATA_PP_BONUSES);
                                        data_unsigned &= self.r8(pp_up_clear_mask + move_index as u32) as u32;
                                        data_unsigned = data_unsigned.wrapping_add(self.r8(pp_up_add_values + move_index as u32) as u32 * 3); // Apply 3 PP Ups (max)

                                        let p = self.tmp_u32(data_unsigned);
                                        self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, p);
                                        let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_index as u32) as u16;
                                        data_unsigned = (self.calculate_pp_with_bonus(mv, data_unsigned as u8, move_index) as u32).wrapping_sub(ev_delta);
                                        data_unsigned = self.get_mon_data(mon, MON_DATA_PP1 + move_index as u32).wrapping_add(data_unsigned);
                                        let p = self.tmp_u32(data_unsigned);
                                        self.set_mon_data(mon, (MON_DATA_PP1 + move_index as u32) as i32, p);
                                        ret_val = false;
                                    }
                                }
                                4 => {
                                    // ITEM5_PP_MAX
                                    let mask = self.r8(pp_up_get_mask + move_index as u32) as u32;
                                    data_unsigned = (self.get_mon_data(mon, MON_DATA_PP_BONUSES) & mask) >> (move_index as u32 * 2);
                                    let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_index as u32) as u16;
                                    let bonuses = self.get_mon_data(mon, MON_DATA_PP_BONUSES) as u8;
                                    temp2 = self.calculate_pp_with_bonus(mv, bonuses, move_index) as u32;

                                    // Check if 3 PP Ups have been applied already, and that the move has a total PP of at least 5 (excludes Sketch)
                                    if data_unsigned < 3 && temp2 >= 5 {
                                        data_unsigned = self.get_mon_data(mon, MON_DATA_PP_BONUSES);
                                        data_unsigned &= self.r8(pp_up_clear_mask + move_index as u32) as u32;
                                        data_unsigned = data_unsigned.wrapping_add(self.r8(pp_up_add_values + move_index as u32) as u32 * 3); // Apply 3 PP Ups (max)

                                        let p = self.tmp_u32(data_unsigned);
                                        self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, p);
                                        let mv = self.get_mon_data(mon, MON_DATA_MOVE1 + move_index as u32) as u16;
                                        data_unsigned = (self.calculate_pp_with_bonus(mv, data_unsigned as u8, move_index) as u32).wrapping_sub(temp2);
                                        data_unsigned = self.get_mon_data(mon, MON_DATA_PP1 + move_index as u32).wrapping_add(data_unsigned);
                                        let p = self.tmp_u32(data_unsigned);
                                        self.set_mon_data(mon, (MON_DATA_PP1 + move_index as u32) as i32, p);
                                        ret_val = false;
                                    }
                                }
                                5 => {
                                    // ITEM5_FRIENDSHIP_LOW
                                    if self.get_mon_data(mon, MON_DATA_FRIENDSHIP) < 100 {
                                        self.update_friendship_from_item(mon, &mut ret_val, friendship_only, &mut friendship_change, item_effect, item_effect_param, hold_effect);
                                    }
                                    item_effect_param = item_effect_param.wrapping_add(1);
                                }
                                6 => {
                                    // ITEM5_FRIENDSHIP_MID
                                    if self.get_mon_data(mon, MON_DATA_FRIENDSHIP) >= 100 && self.get_mon_data(mon, MON_DATA_FRIENDSHIP) < 200 {
                                        self.update_friendship_from_item(mon, &mut ret_val, friendship_only, &mut friendship_change, item_effect, item_effect_param, hold_effect);
                                    }
                                    item_effect_param = item_effect_param.wrapping_add(1);
                                }
                                7 => {
                                    // ITEM5_FRIENDSHIP_HIGH
                                    if self.get_mon_data(mon, MON_DATA_FRIENDSHIP) >= 200 {
                                        self.update_friendship_from_item(mon, &mut ret_val, friendship_only, &mut friendship_change, item_effect, item_effect_param, hold_effect);
                                    }
                                    item_effect_param = item_effect_param.wrapping_add(1);
                                }
                                _ => {}
                            }
                        }
                        temp1 += 1;
                        effect_flags >>= 1;
                    }
                }
                _ => {}
            }
        }
        ret_val
    }

    /// The X item cases of `PokemonUseItemEffects`: `statStages[stat] += (effect bits) >> shift`
    /// when below the maximum, capped at it. `bits` is the effect byte masked with the item's bits.
    fn item_stat_boost(&mut self, bits: u32, stat: u32, shift: u32) -> bool {
        let a = self.get(self.active_battler()) as usize;
        let st = self.battle_mons(a).stat_stages(stat as usize);
        if bits != 0 && (self.get(st) as i32) < MAX_STAT_STAGE as i32 {
            let v = (self.get(st) as i32 + (bits >> shift) as i32) as i8;
            self.set(st, v);
            if self.get(st) as i32 > MAX_STAT_STAGE as i32 {
                self.set(st, MAX_STAT_STAGE as i8);
            }
            return true;
        }
        false
    }
}
