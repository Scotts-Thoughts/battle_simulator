//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;
#[allow(unused_imports)]
use crate::consts::emerald as em;
#[allow(unused_imports)]
use crate::pokemon::*;

impl<'e> Battle<'e> {
    /// `bool8 AddBagItem(u16 itemId, u16 count)` (item.c:238)
    #[allow(unused_variables)]
    pub fn add_bag_item(&mut self, item_id: u16, count: u16) -> bool {
        self.unsupported("AddBagItem (the player's bag)")
    }

    /// `u8 ItemId_GetHoldEffect(u16 itemId)` (item.c:890)
    #[allow(unused_variables)]
    pub fn item_id_get_hold_effect(&mut self, item_id: u16) -> u8 {
        let id = self.sanitize_item_id(item_id);
        self.get(self.items(id as usize).hold_effect())
    }

    /// `u8 ItemId_GetHoldEffectParam(u16 itemId)` (item.c:895)
    #[allow(unused_variables)]
    pub fn item_id_get_hold_effect_param(&mut self, item_id: u16) -> u8 {
        let id = self.sanitize_item_id(item_id);
        self.get(self.items(id as usize).hold_effect_param())
    }

    /// `bool32 IsNationalPokedexEnabled(void)` (event_data.c:74)
    #[allow(unused_variables)]
    ///
    /// FireRed's (event_data.c:107): `pokedex.nationalMagic` (byte 3) `== 0xB9`,
    /// `VarGet(VAR_NATIONAL_DEX) == 0x6258`, `FlagGet(FLAG_SYS_NATIONAL_DEX)`, with its own ids.
    pub fn is_national_pokedex_enabled(&mut self) -> bool {
        let sb2 = self.sb2();
        if self.firered() {
            return self.r8(sb2 + FR_SB2_POKEDEX_NATIONAL_MAGIC) == 0xB9
                && self.var_get(firered::VAR_NATIONAL_DEX as u16) == 0x6258
                && self.flag_get(firered::FLAG_SYS_NATIONAL_DEX as u16);
        }
        self.r8(sb2 + SB2_POKEDEX_NATIONAL_MAGIC) == 0xDA && self.var_get(em::VAR_NATIONAL_DEX as u16) == 0x302 && self.flag_get(em::FLAG_SYS_NATIONAL_DEX as u16)
    }

    /// `u16 VarGet(u16 id)` (event_data.c:174)
    #[allow(unused_variables)]
    pub fn var_get(&mut self, id: u16) -> u16 {
        let ptr = self.get_var_pointer(id);
        if ptr == 0 {
            return id;
        }
        self.r16(ptr)
    }

    /// `bool8 VarSet(u16 id, u16 value)` (event_data.c:182)
    #[allow(unused_variables)]
    pub fn var_set(&mut self, id: u16, value: u16) -> bool {
        let ptr = self.get_var_pointer(id);
        if ptr == 0 {
            return false;
        }
        self.w16(ptr, value);
        true
    }

    /// `u8 FlagClear(u16 id)` (event_data.c:214)
    #[allow(unused_variables)]
    pub fn flag_clear(&mut self, id: u16) -> u8 {
        let ptr = self.get_flag_pointer(id);
        if ptr != 0 {
            let v = self.r8(ptr) & !(1u8 << (id & 7));
            self.w8(ptr, v);
        }
        0
    }

    /// `bool8 FlagGet(u16 id)` (event_data.c:222)
    #[allow(unused_variables)]
    pub fn flag_get(&mut self, id: u16) -> bool {
        let ptr = self.get_flag_pointer(id);
        if ptr == 0 {
            return false;
        }
        (self.r8(ptr) >> (id & 7)) & 1 != 0
    }

    /// `bool32 IsEnigmaBerryValid(void)` (berry.c:969)
    #[allow(unused_variables)]
    pub fn is_enigma_berry_valid(&mut self) -> bool {
        // (FireRed's berry.c:984: the same, at its own save-block offset)
        let e = self.sb1() + self.off(SB1_ENIGMA_BERRY, FR_SB1_ENIGMA_BERRY);
        if self.r8(e + ENIGMA_STAGE_DURATION) == 0 {
            return false;
        }
        if self.r8(e + ENIGMA_MAX_YIELD) == 0 {
            return false;
        }
        // GetEnigmaBerryChecksum: the bytes of the struct before its checksum.
        let mut checksum: u32 = 0;
        for i in 0..ENIGMA_CHECKSUM {
            checksum = checksum.wrapping_add(self.r8(e + i) as u32);
        }
        if checksum != self.r32(e + ENIGMA_CHECKSUM) {
            return false;
        }
        true
    }

    /// `u8 ItemIdToBerryType(u16 item)` (berry.c:1180)
    #[allow(unused_variables)]
    pub fn item_id_to_berry_type(&mut self, item: u16) -> u8 {
        let berry = item.wrapping_sub(FIRST_BERRY_INDEX as u16);
        if berry as u32 > LAST_BERRY_INDEX - FIRST_BERRY_INDEX {
            1 // ITEM_TO_BERRY(FIRST_BERRY_INDEX)
        } else {
            (item as u32 - FIRST_BERRY_INDEX + 1) as u8
        }
    }

    /// `u8 DisplayCaughtMonDexPage(u16 dexNum, u32 otId, u32 personality)` (pokedex.c:3938)
    #[allow(unused_variables)]
    pub fn display_caught_mon_dex_page(&mut self, dex_num: u16, ot_id: u32, personality: u32) -> u8 {
        self.unsupported("DisplayCaughtMonDexPage (catching)")
    }

    /// `u16 GetPokedexHeightWeight(u16 dexNum, u8 data)` (pokedex.c:4244; FireRed's pokedex.c:11,
    /// whose `struct PokedexEntry` is 0x24 bytes)
    #[allow(unused_variables)]
    pub fn get_pokedex_height_weight(&mut self, dex_num: u16, data: u8) -> u16 {
        let size = self.off(POKEDEX_ENTRY_SIZE, FR_POKEDEX_ENTRY_SIZE);
        let entry = self.sym_addr("gPokedexEntries") + size * dex_num as u32;
        match data {
            0 => self.r16(entry + 12), // height
            1 => self.r16(entry + 14), // weight
            _ => 1,
        }
    }

    /// `s8 GetSetPokedexFlag(u16 nationalDexNo, u8 caseID)` (pokedex.c:4257)
    ///
    /// FireRed's (pokedex.c:25) is `DexScreen_GetSetPokedexFlag(nationalDexNo, caseID, FALSE)`
    /// (pokedex_screen.c:2222): when the copies disagree, the GET cases return 0 and write
    /// nothing.
    #[allow(unused_variables)]
    pub fn get_set_pokedex_flag(&mut self, national_dex_no: u16, case_id: u8) -> i8 {
        let fr = self.firered();
        let n = national_dex_no.wrapping_sub(1);
        let index = (n / 8) as u8 as u32;
        let bit = (n % 8) as u8;
        let mask: u8 = 1 << bit;
        let mut ret_val: i8 = 0;
        let sb1 = self.sb1();
        let sb2 = self.sb2();
        let seen = sb2 + SB2_POKEDEX_SEEN + index;
        let owned = sb2 + SB2_POKEDEX_OWNED + index;
        let seen1 = sb1 + self.off(SB1_SEEN1, FR_SB1_SEEN1) + index;
        let seen2 = sb1 + self.off(SB1_SEEN2, FR_SB1_SEEN2) + index;
        match case_id {
            FLAG_GET_SEEN => {
                if self.r8(seen) & mask != 0 {
                    if (self.r8(seen) & mask) == (self.r8(seen1) & mask) && (self.r8(seen) & mask) == (self.r8(seen2) & mask) {
                        ret_val = 1;
                    } else if !fr {
                        let v = self.r8(seen) & !mask;
                        self.w8(seen, v);
                        let v = self.r8(seen1) & !mask;
                        self.w8(seen1, v);
                        let v = self.r8(seen2) & !mask;
                        self.w8(seen2, v);
                        ret_val = 0;
                    }
                }
            }
            FLAG_GET_CAUGHT => {
                if self.r8(owned) & mask != 0 {
                    if (self.r8(owned) & mask) == (self.r8(seen) & mask)
                        && (self.r8(owned) & mask) == (self.r8(seen1) & mask)
                        && (self.r8(owned) & mask) == (self.r8(seen2) & mask)
                    {
                        ret_val = 1;
                    } else if !fr {
                        let v = self.r8(owned) & !mask;
                        self.w8(owned, v);
                        let v = self.r8(seen) & !mask;
                        self.w8(seen, v);
                        let v = self.r8(seen1) & !mask;
                        self.w8(seen1, v);
                        let v = self.r8(seen2) & !mask;
                        self.w8(seen2, v);
                        ret_val = 0;
                    }
                }
            }
            FLAG_SET_SEEN => {
                let v = self.r8(seen) | mask;
                self.w8(seen, v);
                let v = self.r8(seen1) | mask;
                self.w8(seen1, v);
                let v = self.r8(seen2) | mask;
                self.w8(seen2, v);
            }
            FLAG_SET_CAUGHT => {
                let v = self.r8(owned) | mask;
                self.w8(owned, v);
            }
            _ => {}
        }
        ret_val
    }

    /// `void IncrementGameStat(u8 index)` (overworld.c:433)
    #[allow(unused_variables)]
    /// (FireRed's overworld.c:361: the same, at its own save-block offsets.)
    pub fn increment_game_stat(&mut self, index: u8) {
        let key_off = self.off(SB2_ENCRYPTION_KEY, FR_SB2_ENCRYPTION_KEY);
        let stats_off = self.off(SB1_GAME_STATS, FR_SB1_GAME_STATS);
        if (index as u32) < NUM_USED_GAME_STATS {
            // GetGameStat / SetGameStat
            let key = self.r32(self.sb2() + key_off);
            let at = self.sb1() + stats_off + 4 * index as u32;
            let mut stat_val = self.r32(at) ^ key;
            if stat_val < 0xFFFFFF {
                stat_val += 1;
            } else {
                stat_val = 0xFFFFFF;
            }
            let key = self.r32(self.sb2() + key_off);
            let at = self.sb1() + stats_off + 4 * index as u32;
            self.w32(at, stat_val ^ key);
        }
    }

    /// `u8 GetCurrentMapType(void)` (overworld.c:1346)
    #[allow(unused_variables)]
    pub fn get_current_map_type(&mut self) -> u8 {
        // GetMapTypeByWarpData(&gSaveBlock1Ptr->location)
        let header = self.current_map_header();
        self.r8(header + 23)
    }

    /// `u8 GetCurrentRegionMapSectionId(void)` (overworld.c:1393)
    #[allow(unused_variables)]
    pub fn get_current_region_map_section_id(&mut self) -> u8 {
        let header = self.current_map_header();
        self.r8(header + 20)
    }

    /// `void BattleTv_SetDataBasedOnString(u16 stringId)` (battle_tv.c:541)
    #[allow(unused_variables)]
    pub fn battle_tv_set_data_based_on_string(&mut self, string_id: u16) {
        self.em_only("BattleTv_SetDataBasedOnString");
        let link = self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0;
        if !link && string_id as u32 != STRINGID_ITDOESNTAFFECT && string_id as u32 != STRINGID_NOTVERYEFFECTIVE {
            return;
        }
        if link {
            self.unsupported("BattleTv_SetDataBasedOnString in a link battle");
        }

        let tv = self.battle_struct().tv();
        let attacker = self.get(self.battler_attacker());
        let atk_side = self.get_battler_side(attacker) as u32;
        let target = self.get(self.battler_target());
        let def_side = self.get_battler_side(target) as u32;
        let effect = self.get(self.effect_battler());
        let _eff_side = self.get_battler_side(effect);
        let msg = self.get(self.battle_msg_data_ptr());
        let scr_active = self.r8(msg + BATTLE_MSG_SCR_ACTIVE);
        let _scripting_side = self.get_battler_side(scr_active);

        let atk_mon = if atk_side == B_SIDE_PLAYER {
            self.player_party(self.get(self.battler_party_indexes(attacker as usize)) as usize).addr
        } else {
            self.enemy_party(self.get(self.battler_party_indexes(attacker as usize)) as usize).addr
        };
        let _ = atk_mon;
        let def_mon = if def_side == B_SIDE_PLAYER {
            self.player_party(self.get(self.battler_party_indexes(target as usize)) as usize).addr
        } else {
            self.enemy_party(self.get(self.battler_party_indexes(target as usize)) as usize).addr
        };

        let current_move = self.r16(msg + BATTLE_MSG_CURRENT_MOVE);
        let move_slot = self.get_battler_move_slot_id(attacker, current_move);

        if move_slot as u32 >= MAX_MON_MOVES && self.is_not_special_battle_string(string_id) && string_id as u32 > BATTLESTRINGS_TABLE_START {
            self.set(tv.side(atk_side as usize).faint_cause(), FNT_OTHER);
            return;
        }

        // (perishCount, statStringId, finishedMoveId and the flanks are read only by the link cases)
        let _ = self.get_battler_position(attacker);
        let _ = self.get_battler_position(target);
        let _ = self.get_battler_position(effect);

        match string_id as u32 {
            STRINGID_ITDOESNTAFFECT => {
                self.add_move_points(PTS_EFFECTIVENESS, move_slot as u16, 2, 0);
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK == 0 {
                    self.try_set_battle_seminar_show();
                }
            }
            STRINGID_NOTVERYEFFECTIVE => {
                self.add_move_points(PTS_EFFECTIVENESS, move_slot as u16, 1, 0);
                if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK == 0 && self.get_mon_data(def_mon, MON_DATA_HP) != 0 {
                    self.try_set_battle_seminar_show();
                }
            }
            _ => {}
        }
    }

    /// `void BattleTv_SetDataBasedOnMove(u16 move, u16 weatherFlags, struct DisableStruct *disableStructPtr)` (battle_tv.c:971)
    #[allow(unused_variables)]
    pub fn battle_tv_set_data_based_on_move(&mut self, move_: u16, weather_flags: u16, disable_struct_ptr: u32 /* struct DisableStruct *disableStructPtr (an address) */) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK == 0 {
            return;
        }
        self.unsupported("BattleTv_SetDataBasedOnMove in a link battle")
    }

    /// `void BattleTv_SetDataBasedOnAnimation(u8 animationId)` (battle_tv.c:1019)
    #[allow(unused_variables)]
    pub fn battle_tv_set_data_based_on_animation(&mut self, animation_id: u8) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK == 0 {
            return;
        }
        self.unsupported("BattleTv_SetDataBasedOnAnimation in a link battle")
    }

    /// `void TryPutLinkBattleTvShowOnAir(void)` (battle_tv.c:1050)
    #[allow(unused_variables)]
    pub fn try_put_link_battle_tv_show_on_air(&mut self) {
        self.em_only("TryPutLinkBattleTvShowOnAir");
        if self.get(self.battle_struct().any_mon_has_transformed()) != 0 {
            return;
        }
        let mut count_player: u8 = 0;
        let mut count_opponent: u8 = 0;
        for i in 0..PARTY_SIZE as usize {
            if self.get_mon_data(self.player_party(i).addr, MON_DATA_SPECIES) != SPECIES_NONE {
                count_player += 1;
            }
            if self.get_mon_data(self.enemy_party(i).addr, MON_DATA_SPECIES) != SPECIES_NONE {
                count_opponent += 1;
            }
        }
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK == 0 || count_player != count_opponent {
            return;
        }
        self.unsupported("TryPutLinkBattleTvShowOnAir in a link battle")
    }

    /// `void BattleTv_ClearExplosionFaintCause(void)` (battle_tv.c:1548)
    #[allow(unused_variables)]
    pub fn battle_tv_clear_explosion_faint_cause(&mut self) {
        self.em_only("BattleTv_ClearExplosionFaintCause");
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK != 0 {
            let tv = self.battle_struct().tv();
            let p = tv.side(B_SIDE_PLAYER as usize);
            let o = tv.side(B_SIDE_OPPONENT as usize);
            self.set(p.faint_cause(), 0);
            self.set(o.faint_cause(), 0);
            self.set(p.faint_cause_mon_id(), 0);
            self.set(o.faint_cause_mon_id(), 0);
            self.set(p.explosion_mon_id(), 0);
            self.set(o.explosion_mon_id(), 0);
            self.set(p.explosion_move_slot(), 0);
            self.set(o.explosion_move_slot(), 0);
            self.set(p.explosion(), 0);
            self.set(o.explosion(), 0);
        }
    }

    /// `u8 BattleSetup_GetTerrainId(void)` (battle_setup.c:657)
    #[allow(unused_variables)]
    pub fn battle_setup_get_terrain_id(&mut self) -> u8 {
        self.unsupported("BattleSetup_GetTerrainId (battle setup)")
    }

    /// `void AllocateBattleSpritesData(void)` (battle_gfx_sfx_util.c:87)
    #[allow(unused_variables)]
    pub fn allocate_battle_sprites_data(&mut self) {
        self.unsupported("AllocateBattleSpritesData (battle setup)")
    }

    /// `void FreeBattleSpritesData(void)` (battle_gfx_sfx_util.c:96)
    #[allow(unused_variables)]
    pub fn free_battle_sprites_data(&mut self) {
        // display: frees the sprite data at the end of the battle
    }

    /// `u16 ChooseMoveAndTargetInBattlePalace(void)` (battle_gfx_sfx_util.c:109)
    #[allow(unused_variables)]
    pub fn choose_move_and_target_in_battle_palace(&mut self) -> u16 {
        self.unsupported("ChooseMoveAndTargetInBattlePalace (Battle Palace)")
    }

    /// `void InitAndLaunchChosenStatusAnimation(bool8 isStatus2, u32 status)` (battle_gfx_sfx_util.c:421)
    #[allow(unused_variables)]
    pub fn init_and_launch_chosen_status_animation(&mut self, is_status2: bool, status: u32) {
        // display: the status animation (the native controllers do not wait for it)
    }

    /// `bool8 TryHandleLaunchBattleTableAnimation(u8 activeBattler, u8 atkBattler, u8 defBattler, u8 tableId, u16 argument)` (battle_gfx_sfx_util.c:458)
    #[allow(unused_variables)]
    pub fn try_handle_launch_battle_table_animation(&mut self, active_battler: u8, atk_battler: u8, def_battler: u8, table_id: u8, argument: u16) -> bool {
        if table_id as u32 == B_ANIM_CASTFORM_CHANGE && argument as u32 & CASTFORM_SUBSTITUTE != 0 {
            // If Castform is behind substitute, set the new form but skip the animation
            self.set(self.battle_mon_forms(active_battler as usize), (argument as u32 & !CASTFORM_SUBSTITUTE) as u8);
            return true;
        }
        let behind_substitute = self.get(self.sprite_info(active_battler).behind_substitute()) != 0;
        if behind_substitute && !self.should_anim_be_done_regardless_of_substitute(table_id) {
            return true;
        }
        if behind_substitute && table_id as u32 == B_ANIM_SUBSTITUTE_FADE && self.sprite_invisible(self.get(self.battler_sprite_ids(active_battler as usize))) {
            // display: LoadBattleMonGfxAndAnimate
            self.set(self.sprite_info(active_battler).behind_substitute(), 0); // ClearBehindSubstituteBit
            return true;
        }

        // display: gBattleAnimAttacker/Target and the animation; the animation data's argument is
        // kept, and the animations' effects on the battle's memory are applied here as the
        // finished animation leaves them (the native controllers do not wait for it).
        let anim = self.deref::<BattleAnimationInfo>(self.battle_sprites_data_ptr().animation_data());
        self.set(anim.anim_arg(), argument);
        match table_id as u32 {
            B_ANIM_CASTFORM_CHANGE => {
                // General_CastformChange: HandleSpeciesGfxDataChange(attacker, target, TRUE)
                self.set(self.battle_mon_forms(atk_battler as usize), argument as u8);
            }
            B_ANIM_SUBSTITUTE_FADE => {
                // AnimTask_SubstituteFadeToInvisible
                self.set(self.sprite_info(atk_battler).behind_substitute(), 0);
            }
            _ => {}
        }
        false
    }

    /// `void InitAndLaunchSpecialAnimation(u8 activeBattler, u8 atkBattler, u8 defBattler, u8 tableId)` (battle_gfx_sfx_util.c:523)
    #[allow(unused_variables)]
    pub fn init_and_launch_special_animation(&mut self, active_battler: u8, atk_battler: u8, def_battler: u8, table_id: u8) {
        // display: the special animation (the native controllers do not wait for it)
    }

    /// `bool8 IsMoveWithoutAnimation(u16 moveId, u8 animationTurn)` (battle_gfx_sfx_util.c:548)
    #[allow(unused_variables)]
    pub fn is_move_without_animation(&mut self, move_id: u16, animation_turn: u8) -> bool {
        false
    }

    /// `bool8 IsBattleSEPlaying(u8 battlerId)` (battle_gfx_sfx_util.c:554)
    #[allow(unused_variables)]
    pub fn is_battle_se_playing(&mut self, battler_id: u8) -> bool {
        // display: sound (the native engine plays none)
        false
    }

    /// `void BattleLoadOpponentMonSpriteGfx(struct Pokemon *mon, u8 battlerId)` (battle_gfx_sfx_util.c:577)
    #[allow(unused_variables)]
    pub fn battle_load_opponent_mon_sprite_gfx(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battler_id: u8) {
        // display
    }

    /// `void BattleLoadPlayerMonSpriteGfx(struct Pokemon *mon, u8 battlerId)` (battle_gfx_sfx_util.c:630)
    #[allow(unused_variables)]
    pub fn battle_load_player_mon_sprite_gfx(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battler_id: u8) {
        // display
    }

    /// `void BattleGfxSfxDummy2(u16 species)` (battle_gfx_sfx_util.c:697)
    #[allow(unused_variables)]
    pub fn battle_gfx_sfx_dummy2(&mut self, species: u16) {
    }

    /// `void DecompressTrainerFrontPic(u16 frontPicId, u8 battlerId)` (battle_gfx_sfx_util.c:701)
    #[allow(unused_variables)]
    pub fn decompress_trainer_front_pic(&mut self, front_pic_id: u16, battler_id: u8) {
        // display
    }

    /// `void DecompressTrainerBackPic(u16 backPicId, u8 battlerId)` (battle_gfx_sfx_util.c:710)
    #[allow(unused_variables)]
    pub fn decompress_trainer_back_pic(&mut self, back_pic_id: u16, battler_id: u8) {
        // display
    }

    /// `void BattleGfxSfxDummy3(u8 gender)` (battle_gfx_sfx_util.c:720)
    #[allow(unused_variables)]
    pub fn battle_gfx_sfx_dummy3(&mut self, gender: u8) {
    }

    /// `void FreeTrainerFrontPicPalette(u16 frontPicId)` (battle_gfx_sfx_util.c:724)
    #[allow(unused_variables)]
    pub fn free_trainer_front_pic_palette(&mut self, front_pic_id: u16) {
        // display
    }

    /// `void LoadBattleBarGfx(u8 unused)` (battle_gfx_sfx_util.c:810)
    #[allow(unused_variables)]
    pub fn load_battle_bar_gfx(&mut self, unused: u8) {
        // display
    }

    /// `bool8 BattleInitAllSprites(u8 *state1, u8 *battlerId)` (battle_gfx_sfx_util.c:815)
    #[allow(unused_variables)]
    pub fn battle_init_all_sprites(&mut self, state1: u32 /* u8 *state1 (an address) */, battler_id: u32 /* u8 *battlerId (an address) */) -> bool {
        self.unsupported("BattleInitAllSprites (battle setup and the reshown battle screen)")
    }

    /// `void CopyAllBattleSpritesInvisibilities(void)` (battle_gfx_sfx_util.c:906)
    #[allow(unused_variables)]
    pub fn copy_all_battle_sprites_invisibilities(&mut self) {
        // display: copies gSprites' invisibility into the sprite data
    }

    /// `void CopyBattleSpriteInvisibility(u8 battlerId)` (battle_gfx_sfx_util.c:914)
    #[allow(unused_variables)]
    pub fn copy_battle_sprite_invisibility(&mut self, battler_id: u8) {
        // display: copies gSprites' invisibility into the sprite data
    }

    /// `void TrySetBehindSubstituteSpriteBit(u8 battlerId, u16 move)` (battle_gfx_sfx_util.c:1067)
    #[allow(unused_variables)]
    pub fn try_set_behind_substitute_sprite_bit(&mut self, battler_id: u8, move_: u16) {
        if move_ as u32 == MOVE_SUBSTITUTE {
            self.set(self.sprite_info(battler_id).behind_substitute(), 1);
        }
    }

    /// `void HandleLowHpMusicChange(struct Pokemon *mon, u8 battlerId)` (battle_gfx_sfx_util.c:1078)
    #[allow(unused_variables)]
    pub fn handle_low_hp_music_change(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battler_id: u8) {
        // display: the low-HP sound
    }

    /// `void BattleStopLowHpSound(void)` (battle_gfx_sfx_util.c:1108)
    #[allow(unused_variables)]
    pub fn battle_stop_low_hp_sound(&mut self) {
        // display: the low-HP sound
    }

    /// `void SetBattlerSpriteAffineMode(u8 affineMode)` (battle_gfx_sfx_util.c:1143)
    #[allow(unused_variables)]
    pub fn set_battler_sprite_affine_mode(&mut self, affine_mode: u8) {
        // display
    }

    /// `void SetBattlerShadowSpriteCallback(u8 battlerId, u16 species)` (battle_gfx_sfx_util.c:1223)
    #[allow(unused_variables)]
    pub fn set_battler_shadow_sprite_callback(&mut self, battler_id: u8, species: u16) {
        // display
    }

    /// `void HideBattlerShadowSprite(u8 battlerId)` (battle_gfx_sfx_util.c:1238)
    #[allow(unused_variables)]
    pub fn hide_battler_shadow_sprite(&mut self, battler_id: u8) {
        // display
    }

    /// `void FillAroundBattleWindows(void)` (battle_gfx_sfx_util.c:1244)
    #[allow(unused_variables)]
    pub fn fill_around_battle_windows(&mut self) {
        // display
    }

    /// `void ClearTemporarySpeciesSpriteData(u8 battlerId, bool8 dontClearSubstitute)` (battle_gfx_sfx_util.c:1267)
    #[allow(unused_variables)]
    pub fn clear_temporary_species_sprite_data(&mut self, battler_id: u8, dont_clear_substitute: bool) {
        self.set(self.sprite_info(battler_id).transform_species(), SPECIES_NONE as u16);
        self.set(self.battle_mon_forms(battler_id as usize), 0);
        if !dont_clear_substitute {
            self.set(self.sprite_info(battler_id).behind_substitute(), 0); // ClearBehindSubstituteBit
        }
    }

    /// `void AllocateMonSpritesGfx(void)` (battle_gfx_sfx_util.c:1275)
    #[allow(unused_variables)]
    pub fn allocate_mon_sprites_gfx(&mut self) {
        self.unsupported("AllocateMonSpritesGfx (battle setup)")
    }

    /// `void FreeMonSpritesGfx(void)` (battle_gfx_sfx_util.c:1300)
    #[allow(unused_variables)]
    pub fn free_mon_sprites_gfx(&mut self) {
        // display: frees the sprite graphics at the end of the battle
    }

    /// `void SetBattleBarStruct(u8 battlerId, u8 healthboxSpriteId, s32 maxVal, s32 oldVal, s32 receivedValue)` (battle_interface.c:1015)
    #[allow(unused_variables)]
    pub fn set_battle_bar_struct(&mut self, battler_id: u8, healthbox_sprite_id: u8, max_val: i32, old_val: i32, received_value: i32) {
        // display: the healthbox bar data
    }

    /// `void SetHealthboxSpriteInvisible(u8 healthboxSpriteId)` (battle_interface.c:1024)
    #[allow(unused_variables)]
    pub fn set_healthbox_sprite_invisible(&mut self, healthbox_sprite_id: u8) {
        // display
    }

    /// `void SetHealthboxSpriteVisible(u8 healthboxSpriteId)` (battle_interface.c:1031)
    #[allow(unused_variables)]
    pub fn set_healthbox_sprite_visible(&mut self, healthbox_sprite_id: u8) {
        // display
    }

    /// `void UpdateHpTextInHealthbox(u8 healthboxSpriteId, s16 value, u8 maxOrCurrent)` (battle_interface.c:1139)
    #[allow(unused_variables)]
    pub fn update_hp_text_in_healthbox(&mut self, healthbox_sprite_id: u8, value: i16, max_or_current: u8) {
        // display
    }

    /// `void SwapHpBarsWithHpText(void)` (battle_interface.c:1376)
    #[allow(unused_variables)]
    pub fn swap_hp_bars_with_hp_text(&mut self) {
        // display
    }

    /// `u8 CreatePartyStatusSummarySprites(u8 battlerId, struct HpAndStatus *partyInfo, bool8 skipPlayer, bool8 isBattleStart)` (battle_interface.c:1450)
    #[allow(unused_variables)]
    pub fn create_party_status_summary_sprites(&mut self, battler_id: u8, party_info: u32 /* struct HpAndStatus *partyInfo (an address) */, skip_player: bool, is_battle_start: bool) -> u8 {
        // display: the ball tray (its task id only feeds the display)
        0
    }

    /// `void UpdateHealthboxAttribute(u8 healthboxSpriteId, struct Pokemon *mon, u8 elementId)` (battle_interface.c:2163)
    #[allow(unused_variables)]
    pub fn update_healthbox_attribute(&mut self, healthbox_sprite_id: u8, mon: u32 /* struct Pokemon *mon (an address) */, element_id: u8) {
        // display
    }

    /// `s32 MoveBattleBar(u8 battlerId, u8 healthboxSpriteId, u8 whichBar, u8 unused)` (battle_interface.c:2238)
    #[allow(unused_variables)]
    pub fn move_battle_bar(&mut self, battler_id: u8, healthbox_sprite_id: u8, which_bar: u8, unused: u8) -> i32 {
        // display: the bar is done at once
        -1
    }

    /// `u8 GetScaledHPFraction(s16 hp, s16 maxhp, u8 scale)` (battle_interface.c:2517)
    #[allow(unused_variables)]
    pub fn get_scaled_hp_fraction(&mut self, hp: i16, maxhp: i16, scale: u8) -> u8 {
        let mut result = self.div_i32(hp as i32 * scale as i32, maxhp as i32, "GetScaledHPFraction") as u8;
        if result == 0 && hp > 0 {
            result = 1;
        }
        result
    }

    /// `void RecordedBattle_Init(u8 mode)` (recorded_battle.c:104)
    #[allow(unused_variables)]
    pub fn recorded_battle_init(&mut self, mode: u8) {
        self.em_only("RecordedBattle_Init");
        let rb = |b: &Battle, n: &str| b.sym_addr_in(n, "recorded_battle.o");
        let record_mode = rb(self, "sRecordMode");
        self.w8(record_mode, mode);
        let finished = rb(self, "sIsPlaybackFinished");
        self.w8(finished, 0);
        for i in 0..MAX_BATTLERS_COUNT {
            let sizes = rb(self, "sBattlerRecordSizes");
            self.w16(sizes + 2 * i, 0);
            let prev = rb(self, "sBattlerPrevRecordSizes");
            self.w16(prev + 2 * i, 0);
            let saved = rb(self, "sBattlerSavedRecordSizes");
            self.w16(saved + 2 * i, 0);
            if mode as u32 == B_RECORD_MODE_RECORDING {
                let records = rb(self, "sBattleRecords");
                for j in 0..BATTLER_RECORD_SIZE {
                    self.w8(records + i * BATTLER_RECORD_SIZE + j, 0xFF);
                }
                let flags = self.get(self.battle_type_flags());
                let bf = rb(self, "sBattleFlags");
                self.w32(bf, flags);
                let ai = self.deref::<AI_ThinkingStruct>(self.battle_resources().ai());
                let ai_flags = self.get(ai.ai_flags());
                let sai = rb(self, "sAI_Scripts");
                self.w32(sai, ai_flags);
            }
        }
    }

    /// `void RecordedBattle_SetTrainerInfo(void)` (recorded_battle.c:127)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_trainer_info(&mut self) {
        self.unsupported("RecordedBattle_SetTrainerInfo (battle setup)")
    }

    /// `void RecordedBattle_SetBattlerAction(u8 battlerId, u8 action)` (recorded_battle.c:189)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_battler_action(&mut self, battler_id: u8, action: u8) {
        self.em_only("RecordedBattle_SetBattlerAction");
        let sizes = self.sym_addr_in("sBattlerRecordSizes", "recorded_battle.o") + 2 * battler_id as u32;
        let mode = self.r8(self.sym_addr_in("sRecordMode", "recorded_battle.o"));
        if (self.r16(sizes) as u32) < BATTLER_RECORD_SIZE && mode as u32 != B_RECORD_MODE_PLAYBACK {
            let n = self.r16(sizes);
            self.w16(sizes, n.wrapping_add(1));
            let records = self.sym_addr_in("sBattleRecords", "recorded_battle.o");
            self.w8(records + battler_id as u32 * BATTLER_RECORD_SIZE + n as u32, action);
        }
    }

    /// `void RecordedBattle_ClearBattlerAction(u8 battlerId, u8 bytesToClear)` (recorded_battle.c:195)
    #[allow(unused_variables)]
    pub fn recorded_battle_clear_battler_action(&mut self, battler_id: u8, bytes_to_clear: u8) {
        self.em_only("RecordedBattle_ClearBattlerAction");
        let sizes = self.sym_addr_in("sBattlerRecordSizes", "recorded_battle.o") + 2 * battler_id as u32;
        let records = self.sym_addr_in("sBattleRecords", "recorded_battle.o");
        for _ in 0..bytes_to_clear as i32 {
            let n = self.r16(sizes).wrapping_sub(1);
            self.w16(sizes, n);
            self.w8(records + battler_id as u32 * BATTLER_RECORD_SIZE + n as u32, 0xFF);
            if self.r16(sizes) == 0 {
                break;
            }
        }
    }

    /// `u8 RecordedBattle_BufferNewBattlerData(u8 *dst)` (recorded_battle.c:230)
    #[allow(unused_variables)]
    pub fn recorded_battle_buffer_new_battler_data(&mut self, dst: u32 /* u8 *dst (an address) */) -> u8 {
        let records = self.sym_addr_in("sBattleRecords", "recorded_battle.o");
        let sizes = self.sym_addr_in("sBattlerRecordSizes", "recorded_battle.o");
        let prev = self.sym_addr_in("sBattlerPrevRecordSizes", "recorded_battle.o");
        let mut idx: u8 = 0;
        for i in 0..MAX_BATTLERS_COUNT {
            let size = self.r16(sizes + 2 * i);
            let p = self.r16(prev + 2 * i);
            if size != p {
                self.w8(dst + idx as u32, i as u8);
                idx = idx.wrapping_add(1);
                // `u8 j` against an int difference
                let n = size as i32 - p as i32;
                self.w8(dst + idx as u32, n as u8);
                idx = idx.wrapping_add(1);
                let mut j: u8 = 0;
                while (j as i32) < n {
                    let v = self.r8(records + i * 664 + p as u32 + j as u32);
                    self.w8(dst + idx as u32, v);
                    idx = idx.wrapping_add(1);
                    j = j.wrapping_add(1);
                }
                self.w16(prev + 2 * i, size);
            }
        }
        idx
    }

    /// `void RecordedBattle_RecordAllBattlerData(u8 *src)` (recorded_battle.c:252)
    #[allow(unused_variables)]
    pub fn recorded_battle_record_all_battler_data(&mut self, src: u32 /* u8 *src (an address) */) {
        if self.get(self.battle_type_flags()) & BATTLE_TYPE_LINK == 0 {
            return;
        }
        self.unsupported("RecordedBattle_RecordAllBattlerData (link battles)")
    }

    /// `bool32 MoveRecordedBattleToSaveData(void)` (recorded_battle.c:319)
    #[allow(unused_variables)]
    pub fn move_recorded_battle_to_save_data(&mut self) -> bool {
        self.unsupported("MoveRecordedBattleToSaveData (recorded battles)")
    }

    /// `void RecordedBattle_SaveParties(void)` (recorded_battle.c:625)
    #[allow(unused_variables)]
    pub fn recorded_battle_save_parties(&mut self) {
        self.em_only("RecordedBattle_SaveParties");
        let n = Pokemon::sizeof(self.l) as usize * PARTY_SIZE as usize;
        let player = self.sym_addr_in("sSavedPlayerParty", "recorded_battle.o");
        let opponent = self.sym_addr_in("sSavedOpponentParty", "recorded_battle.o");
        let pp = self.player_party(0).addr;
        let ep = self.enemy_party(0).addr;
        self.memcpy(player, pp, n);
        self.memcpy(opponent, ep, n);
    }

    /// `void RecordedBattle_ClearFrontierPassFlag(void)` (recorded_battle.c:663)
    #[allow(unused_variables)]
    pub fn recorded_battle_clear_frontier_pass_flag(&mut self) {
        let a = self.sym_addr_in("sFrontierPassFlag", "recorded_battle.o");
        self.w8(a, 0);
    }

    /// `void RecordedBattle_SetFrontierPassFlagFromHword(u16 flags)` (recorded_battle.c:669)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_frontier_pass_flag_from_hword(&mut self, flags: u16) {
        let a = self.sym_addr_in("sFrontierPassFlag", "recorded_battle.o");
        let v = self.r8(a) | ((flags as u32 & (1 << 15)) >> 15) as u8;
        self.w8(a, v);
    }

    /// `u8 RecordedBattle_GetFrontierPassFlag(void)` (recorded_battle.c:674)
    #[allow(unused_variables)]
    pub fn recorded_battle_get_frontier_pass_flag(&mut self) -> u8 {
        self.r8(self.sym_addr_in("sFrontierPassFlag", "recorded_battle.o"))
    }

    /// `u8 GetBattleSceneInRecordedBattle(void)` (recorded_battle.c:679)
    #[allow(unused_variables)]
    pub fn get_battle_scene_in_recorded_battle(&mut self) -> u8 {
        self.r8(self.sym_addr_in("sBattleScene", "recorded_battle.o"))
    }

    /// `void RecordedBattle_CopyBattlerMoves(void)` (recorded_battle.c:689)
    #[allow(unused_variables)]
    pub fn recorded_battle_copy_battler_moves(&mut self) {
        self.em_only("RecordedBattle_CopyBattlerMoves");
        let active = self.get(self.active_battler());
        if self.get_battler_side(active) == B_SIDE_OPPONENT as u8 {
            return;
        }
        if self.get(self.battle_type_flags()) & (BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) != 0 {
            return;
        }
        if self.r8(self.sym_addr_in("sRecordMode", "recorded_battle.o")) as u32 == B_RECORD_MODE_PLAYBACK {
            return;
        }
        let moves = self.sym_addr_in("sPlayerMonMoves", "recorded_battle.o");
        for i in 0..MAX_MON_MOVES {
            let m = self.get(self.battle_mons(active as usize).moves(i as usize));
            self.w16(moves + 8 * (active as u32 / 2) + 2 * i, m);
        }
    }

    /// `void RecordedBattle_CheckMovesetChanges(u8 mode)` (recorded_battle.c:708)
    #[allow(unused_variables)]
    pub fn recorded_battle_check_moveset_changes(&mut self, mode: u8) {
        self.em_only("RecordedBattle_CheckMovesetChanges");
        if self.get(self.battle_type_flags()) & (BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) != 0 {
            return;
        }
        let saved = self.sym_addr_in("sPlayerMonMoves", "recorded_battle.o");
        let mut battler_id: u32 = 0;
        while battler_id < self.get(self.battlers_count()) as u32 {
            // Player's side only
            if self.get_battler_side(battler_id as u8) != B_SIDE_OPPONENT as u8 {
                if mode as u32 == B_RECORD_MODE_RECORDING {
                    let bm = self.battle_mons(battler_id as usize);
                    let saved_moves = saved + 8 * (battler_id / 2);
                    // Check if any of the battler's moves have changed.
                    let mut j = 0u32;
                    while j < MAX_MON_MOVES {
                        if self.get(bm.moves(j as usize)) != self.r16(saved_moves + 2 * j) {
                            break;
                        }
                        j += 1;
                    }
                    if j != MAX_MON_MOVES {
                        // At least one of the moves has been changed
                        self.recorded_battle_set_battler_action(battler_id as u8, ACTION_MOVE_CHANGE);
                        for j in 0..MAX_MON_MOVES {
                            for k in 0..MAX_MON_MOVES {
                                if self.get(bm.moves(j as usize)) == self.r16(saved_moves + 2 * k) {
                                    self.recorded_battle_set_battler_action(battler_id as u8, k as u8);
                                    break;
                                }
                            }
                        }
                    }
                } else {
                    // B_RECORD_MODE_PLAYBACK (HandleTurnActionSelectionState asks for it in every
                    // battle): only a recorded ACTION_MOVE_CHANGE does anything.
                    let records = self.sym_addr_in("sBattleRecords", "recorded_battle.o");
                    let sizes = self.sym_addr_in("sBattlerRecordSizes", "recorded_battle.o");
                    let size = self.r16(sizes + 2 * battler_id) as u32;
                    if self.r8(records + battler_id * 664 + size) == ACTION_MOVE_CHANGE {
                        self.unsupported("RecordedBattle_CheckMovesetChanges replaying a move change (recorded battles)");
                    }
                }
            }
            battler_id += 1;
        }
    }

    /// `u32 GetAiScriptsInRecordedBattle(void)` (recorded_battle.c:812)
    #[allow(unused_variables)]
    pub fn get_ai_scripts_in_recorded_battle(&mut self) -> u32 {
        self.r32(self.sym_addr_in("sAI_Scripts", "recorded_battle.o"))
    }

    /// `void RecordedBattle_SetPlaybackFinished(void)` (recorded_battle.c:818)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_playback_finished(&mut self) {
        let a = self.sym_addr_in("sIsPlaybackFinished", "recorded_battle.o");
        self.w8(a, 1);
    }

    /// `bool8 RecordedBattle_CanStopPlayback(void)` (recorded_battle.c:823)
    #[allow(unused_variables)]
    pub fn recorded_battle_can_stop_playback(&mut self) -> bool {
        self.r8(self.sym_addr_in("sIsPlaybackFinished", "recorded_battle.o")) == 0
    }

    /// `bool8 IsMultiBattle(void)` (party_menu.c:1206)
    #[allow(unused_variables)]
    ///
    /// FireRed's (party_menu.c:1070) tests `BATTLE_TYPE_LINK` in place of `gMain.inBattle`.
    pub fn is_multi_battle(&mut self) -> bool {
        let f = self.get(self.battle_type_flags());
        if self.firered() {
            return f & BATTLE_TYPE_MULTI != 0 && f & BATTLE_TYPE_DOUBLE != 0 && f & BATTLE_TYPE_TRAINER != 0 && f & BATTLE_TYPE_LINK != 0;
        }
        f & BATTLE_TYPE_MULTI != 0 && f & BATTLE_TYPE_DOUBLE != 0 && f & BATTLE_TYPE_TRAINER != 0 && self.get(self.main().in_battle()) != 0
    }

    /// `u8 *GetMonNickname(struct Pokemon *mon, u8 *dest)` (party_menu.c:1698) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn get_mon_nickname(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, dest: u32 /* u8 *dest (an address) */) -> u32 {
        self.get_mon_data3(mon, MON_DATA_NICKNAME as i32, dest);
        self.string_get_nickname(dest)
    }

    /// `void OpenPartyMenuInBattle(u8 partyAction)` (party_menu.c:5798)
    #[allow(unused_variables)]
    pub fn open_party_menu_in_battle(&mut self, party_action: u8) {
        self.unsupported("OpenPartyMenuInBattle (the party menu)")
    }

    /// `void BufferBattlePartyCurrentOrderBySide(u8 battlerId, u8 flankId)` (party_menu.c:5942)
    #[allow(unused_variables)]
    pub fn buffer_battle_party_current_order_by_side(&mut self, battler_id: u8, flank_id: u8) {
        let order = self.battle_struct().battler_party_orders(battler_id as usize, 0).addr;
        self.buffer_battle_party_order_by_side(order, flank_id, battler_id);
    }

    /// `void SwitchPartyOrderLinkMulti(u8 battlerId, u8 slot, u8 slot2)` (party_menu.c:6014)
    #[allow(unused_variables)]
    pub fn switch_party_order_link_multi(&mut self, battler_id: u8, slot: u8, slot2: u8) {
        if self.is_multi_battle() {
            self.unsupported("SwitchPartyOrderLinkMulti (multi battles)");
        }
    }

    /// `void SwitchPartyMonSlots(u8 slot, u8 slot2)` (party_menu.c:6075)
    #[allow(unused_variables)]
    pub fn switch_party_mon_slots(&mut self, slot: u8, slot2: u8) {
        let party_id = self.get_party_id_from_battle_slot(slot);
        let other = self.get_party_id_from_battle_slot(slot2);
        self.set_party_id_at_battle_slot(slot, other);
        self.set_party_id_at_battle_slot(slot2, party_id);
    }

    /// `u8 GetPartyIdFromBattlePartyId(u8 battlePartyId)` (party_menu.c:6082)
    #[allow(unused_variables)]
    pub fn get_party_id_from_battle_party_id(&mut self, battle_party_id: u8) -> u8 {
        let order = self.sym_addr("gBattlePartyCurrentOrder");
        let mut i: u8 = 0;
        let mut j: u8 = 0;
        while (i as i32) < 3 {
            let v = self.r8(order + i as u32);
            if v >> 4 != battle_party_id {
                j = j.wrapping_add(1);
                if v & 0xF == battle_party_id {
                    return j;
                }
            } else {
                return j;
            }
            j = j.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        0
    }

    /// `void ShowPartyMenuToShowcaseMultiBattleParty(void)` (party_menu.c:6148)
    #[allow(unused_variables)]
    pub fn show_party_menu_to_showcase_multi_battle_party(&mut self) {
        self.unsupported("ShowPartyMenuToShowcaseMultiBattleParty (multi battles)")
    }

    /// `u8 CreateInvisibleSpriteWithCallback(void (*callback)(struct Sprite *))` (util.c:119)
    #[allow(unused_variables)]
    pub fn create_invisible_sprite_with_callback(&mut self, callback: u32 /* void (*callback)(struct Sprite *) */) -> u8 {
        // display: the sprite (its id only feeds the display)
        0
    }

    /// `int CountTrailingZeroBits(u32 value)` (util.c:208)
    #[allow(unused_variables)]
    pub fn count_trailing_zero_bits(&mut self, value: u32) -> i32 {
        let mut value = value;
        let mut i: u8 = 0;
        while i < 32 {
            if value & 1 == 0 {
                value >>= 1;
            } else {
                return i as i32;
            }
            i += 1;
        }
        0
    }

    /// `u8 *StringCopy_Nickname(u8 *dest, const u8 *src)` (string_util.c:28) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn string_copy_nickname(&mut self, dest: u32 /* u8 *dest (an address) */, src: u32 /* u8 *src (an address) */) -> u32 {
        let limit = POKEMON_NAME_LENGTH;
        let mut i: u32 = 0;
        while i < limit {
            let c = self.r8(src + i);
            self.w8(dest + i, c);
            if self.r8(dest + i) == EOS {
                return dest + i;
            }
            i += 1;
        }
        self.w8(dest + i, EOS);
        dest + i
    }

    /// `u8 *StringCopy(u8 *dest, const u8 *src)` (string_util.c:75) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn string_copy(&mut self, dest: u32 /* u8 *dest (an address) */, src: u32 /* u8 *src (an address) */) -> u32 {
        let mut dest = dest;
        let mut src = src;
        while self.r8(src) != EOS {
            let c = self.r8(src);
            self.w8(dest, c);
            dest += 1;
            src += 1;
        }
        self.w8(dest, EOS);
        dest
    }

    /// `u16 StringLength(const u8 *str)` (string_util.c:114)
    #[allow(unused_variables)]
    pub fn string_length(&mut self, str: u32 /* u8 *str (an address) */) -> u16 {
        let mut length: u16 = 0;
        while self.r8(str + length as u32) != EOS {
            length = length.wrapping_add(1);
        }
        length
    }

    /// `s32 StringCompare(const u8 *str1, const u8 *str2)` (string_util.c:124)
    #[allow(unused_variables)]
    pub fn string_compare(&mut self, str1: u32 /* u8 *str1 (an address) */, str2: u32 /* u8 *str2 (an address) */) -> i32 {
        let mut s1 = str1;
        let mut s2 = str2;
        while self.r8(s1) == self.r8(s2) {
            if self.r8(s1) == EOS {
                return 0;
            }
            s1 += 1;
            s2 += 1;
        }
        self.r8(s1) as i32 - self.r8(s2) as i32
    }

    /// `u8 *ConvertIntToDecimalStringN(u8 *dest, s32 value, enum StringConvertMode mode, u8 n)` (string_util.c:163) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn convert_int_to_decimal_string_n(&mut self, dest: u32 /* u8 *dest (an address) */, value: i32, mode: u32, n: u8) -> u32 {
        const WAITING_FOR_NONZERO_DIGIT: u8 = 0;
        const WRITING_DIGITS: u8 = 1;
        const WRITING_SPACES: u8 = 2;
        let mut dest = dest;
        let mut value = value;
        let largest_power_of_ten = self.r32(self.sym_addr_in("sPowersOfTen", "string_util.o") + 4 * (n as u32).wrapping_sub(1)) as i32;
        let digits = self.sym_addr_in("sDigits", "string_util.o");
        let mut state = WAITING_FOR_NONZERO_DIGIT;
        if mode == STR_CONV_MODE_RIGHT_ALIGN {
            state = WRITING_SPACES;
        }
        if mode == STR_CONV_MODE_LEADING_ZEROS {
            state = WRITING_DIGITS;
        }
        let mut power_of_ten = largest_power_of_ten;
        while power_of_ten > 0 {
            let digit = self.div_i32(value, power_of_ten, "ConvertIntToDecimalStringN") as u16;
            let temp = value.wrapping_sub(power_of_ten.wrapping_mul(digit as i32));
            if state == WRITING_DIGITS {
                let c = if digit <= 9 { self.r8(digits + digit as u32) } else { CHAR_QUESTION_MARK };
                self.w8(dest, c);
                dest += 1;
            } else if digit != 0 || power_of_ten == 1 {
                state = WRITING_DIGITS;
                let c = if digit <= 9 { self.r8(digits + digit as u32) } else { CHAR_QUESTION_MARK };
                self.w8(dest, c);
                dest += 1;
            } else if state == WRITING_SPACES {
                // CHAR_SPACER (0x77) in Emerald; FireRed pads with CHAR_SPACE (0x00).
                let pad = if self.firered() { 0x00 } else { CHAR_SPACER };
                self.w8(dest, pad);
                dest += 1;
            }
            value = temp;
            power_of_ten /= 10;
        }
        self.w8(dest, EOS);
        dest
    }

    /// `u8 *StringFill(u8 *dest, u8 c, u16 n)` (string_util.c:527) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn string_fill(&mut self, dest: u32 /* u8 *dest (an address) */, c: u8, n: u16) -> u32 {
        let mut dest = dest;
        for _ in 0..n {
            self.w8(dest, c);
            dest += 1;
        }
        self.w8(dest, EOS);
        dest
    }

    /// `u8 *WriteColorChangeControlCode(u8 *dest, u32 colorType, u8 color)` (string_util.c:602) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn write_color_change_control_code(&mut self, dest: u32 /* u8 *dest (an address) */, color_type: u32, color: u8) -> u32 {
        let mut dest = dest;
        self.w8(dest, EXT_CTRL_CODE_BEGIN);
        dest += 1;
        match color_type {
            0 => {
                self.w8(dest, EXT_CTRL_CODE_COLOR);
                dest += 1;
            }
            1 => {
                self.w8(dest, EXT_CTRL_CODE_SHADOW);
                dest += 1;
            }
            2 => {
                self.w8(dest, EXT_CTRL_CODE_HIGHLIGHT);
                dest += 1;
            }
            _ => {}
        }
        self.w8(dest, color);
        dest += 1;
        self.w8(dest, EOS);
        dest
    }

    /// `s32 StringCompareWithoutExtCtrlCodes(const u8 *str1, const u8 *str2)` (string_util.c:705)
    #[allow(unused_variables)]
    pub fn string_compare_without_ext_ctrl_codes(&mut self, str1: u32 /* u8 *str1 (an address) */, str2: u32 /* u8 *str2 (an address) */) -> i32 {
        let mut s1 = str1;
        let mut s2 = str2;
        let mut ret_val: i32 = 0;
        loop {
            s1 = self.skip_ext_ctrl_code(s1);
            s2 = self.skip_ext_ctrl_code(s2);
            if self.r8(s1) > self.r8(s2) {
                break;
            }
            if self.r8(s1) < self.r8(s2) {
                ret_val = -1;
                if self.r8(s2) == EOS {
                    ret_val = 1;
                }
            }
            if self.r8(s1) == EOS {
                return ret_val;
            }
            s1 += 1;
            s2 += 1;
        }
        ret_val = 1;
        if self.r8(s1) == EOS {
            ret_val = -1;
        }
        ret_val
    }

    /// `void StripExtCtrlCodes(u8 *str)` (string_util.c:764)
    #[allow(unused_variables)]
    pub fn strip_ext_ctrl_codes(&mut self, str: u32 /* u8 *str (an address) */) {
        let mut src_index: u16 = 0;
        let mut dest_index: u16 = 0;
        while self.r8(str + src_index as u32) != EOS {
            if self.r8(str + src_index as u32) == EXT_CTRL_CODE_BEGIN {
                src_index = src_index.wrapping_add(1);
                let len = self.get_ext_ctrl_code_length(self.r8(str + src_index as u32));
                src_index = src_index.wrapping_add(len as u16);
            } else {
                let c = self.r8(str + src_index as u32);
                self.w8(str + dest_index as u32, c);
                dest_index = dest_index.wrapping_add(1);
                src_index = src_index.wrapping_add(1);
            }
        }
        self.w8(str + dest_index as u32, EOS);
    }

    /// `void BufferStringBattle(u16 stringID)` (battle_message.c:1965)
    #[allow(unused_variables)]
    ///
    /// FireRed's (battle_message.c:1523) keeps the pointer in the static `sBattleMsgDataPtr`;
    /// the same writes.
    pub fn buffer_string_battle(&mut self, string_id: u16) {
        let active = self.get(self.active_battler());
        let msg = self.battle_buffer_a(active as usize, 4).addr;
        if self.firered() {
            let p = self.sym_addr_in("sBattleMsgDataPtr", "battle_message.o");
            self.w32(p, msg);
        } else {
            self.set(self.battle_msg_data_ptr(), msg);
        }
        let v = self.r16(msg + BATTLE_MSG_LAST_ITEM);
        self.set(self.last_used_item(), v);
        let v = self.r8(msg + BATTLE_MSG_LAST_ABILITY);
        self.set(self.last_used_ability(), v);
        let v = self.r8(msg + BATTLE_MSG_SCR_ACTIVE);
        self.set(self.battle_scripting().battler(), v);
        let bs = self.battle_struct();
        let v = self.r8(msg + BATTLE_MSG_BAK_SCRIPT_PARTY_IDX);
        self.set(bs.script_party_idx(), v);
        let v = self.r8(msg + BATTLE_MSG_HP_SCALE);
        self.set(bs.hp_scale(), v);
        let v = self.r8(msg + BATTLE_MSG_ITEM_EFFECT_BATTLER);
        self.set(self.potential_item_effect_battler(), v);
        let v = self.r8(msg + BATTLE_MSG_MOVE_TYPE);
        self.set(bs.string_move_type(), v);

        let abilities = self.sym_addr_in("sBattlerAbilities", "battle_message.o");
        for i in 0..MAX_BATTLERS_COUNT {
            let v = self.r8(msg + BATTLE_MSG_ABILITIES + i);
            self.w8(abilities + i, v);
        }
        for i in 0..TEXT_BUFF_ARRAY_COUNT {
            let v = self.r8(msg + BATTLE_MSG_TEXT_BUFFS + i);
            self.w8(self.g.battle_text_buff1 + i, v);
            let v = self.r8(msg + BATTLE_MSG_TEXT_BUFFS + TEXT_BUFF_ARRAY_COUNT + i);
            self.w8(self.g.battle_text_buff2 + i, v);
            let v = self.r8(msg + BATTLE_MSG_TEXT_BUFFS + 2 * TEXT_BUFF_ARRAY_COUNT + i);
            self.w8(self.g.battle_text_buff3 + i, v);
        }
        // display: the message text (STRINGID_BATTLEEND's outcome bits go to gBattleTextBuff1, the
        // expansion to gDisplayedStringBattle and gStringVar1..3)
    }

    /// `u32 BattleStringExpandPlaceholdersToDisplayedString(const u8 *src)` (battle_message.c:2257)
    #[allow(unused_variables)]
    pub fn battle_string_expand_placeholders_to_displayed_string(&mut self, src: u32 /* u8 *src (an address) */) -> u32 {
        // display: the message text (gDisplayedStringBattle)
        0
    }

    /// `u32 BattleStringExpandPlaceholders(const u8 *src, u8 *dst)` (battle_message.c:2318)
    #[allow(unused_variables)]
    pub fn battle_string_expand_placeholders(&mut self, src: u32 /* u8 *src (an address) */, dst: u32 /* u8 *dst (an address) */) -> u32 {
        // display: the message text
        0
    }

    /// `void BattlePutTextOnWindow(const u8 *text, u8 windowId)` (battle_message.c:2958)
    #[allow(unused_variables)]
    pub fn battle_put_text_on_window(&mut self, text: u32 /* u8 *text (an address) */, window_id: u8) {
        // display
    }

    /// `void SetPpNumbersPaletteInMoveSelection(void)` (battle_message.c:3033)
    #[allow(unused_variables)]
    pub fn set_pp_numbers_palette_in_move_selection(&mut self) {
        // display
    }

    /// `u8 GetFrontierTrainerFrontSpriteId(u16 trainerId)` (battle_tower.c:1404)
    #[allow(unused_variables)]
    pub fn get_frontier_trainer_front_sprite_id(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetFrontierTrainerFrontSpriteId (Battle Frontier)")
    }

    /// `u8 GetFrontierOpponentClass(u16 trainerId)` (battle_tower.c:1436)
    #[allow(unused_variables)]
    pub fn get_frontier_opponent_class(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetFrontierOpponentClass (Battle Frontier)")
    }

    /// `void GetFrontierTrainerName(u8 *dst, u16 trainerId)` (battle_tower.c:1514)
    #[allow(unused_variables)]
    pub fn get_frontier_trainer_name(&mut self, dst: u32 /* u8 *dst (an address) */, trainer_id: u16) {
        self.unsupported("GetFrontierTrainerName (Battle Frontier)")
    }

    /// `u8 GetEreaderTrainerFrontSpriteId(void)` (battle_tower.c:2863)
    #[allow(unused_variables)]
    pub fn get_ereader_trainer_front_sprite_id(&mut self) -> u8 {
        self.unsupported("GetEreaderTrainerFrontSpriteId (e-Reader trainers)")
    }

    /// `void GetBattleTowerTrainerLanguage(u8 *dst, u16 trainerId)` (battle_tower.c:3207)
    #[allow(unused_variables)]
    pub fn get_battle_tower_trainer_language(&mut self, dst: u32 /* u8 *dst (an address) */, trainer_id: u16) {
        self.unsupported("GetBattleTowerTrainerLanguage (Battle Frontier)")
    }

    /// `u8 GetFrontierEnemyMonLevel(u8 lvlMode)` (battle_tower.c:3247)
    #[allow(unused_variables)]
    pub fn get_frontier_enemy_mon_level(&mut self, lvl_mode: u8) -> u8 {
        self.unsupported("GetFrontierEnemyMonLevel (Battle Frontier)")
    }

    /// `void TrySetLinkBattleTowerEnemyPartyLevel(void)` (battle_tower.c:3531)
    #[allow(unused_variables)]
    pub fn try_set_link_battle_tower_enemy_party_level(&mut self) {
        if self.get(self.battle_type_flags()) & (BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) != 0 {
            self.unsupported("TrySetLinkBattleTowerEnemyPartyLevel (link battles)");
        }
    }

    /// `void ClearBattleAnimationVars(void)` (battle_anim.c:170)
    #[allow(unused_variables)]
    pub fn clear_battle_animation_vars(&mut self) {
        // display: the animation engine's variables
    }

    /// `void DoMoveAnim(u16 move)` (battle_anim.c:201)
    #[allow(unused_variables)]
    pub fn do_move_anim(&mut self, move_: u16) {
        // display: gBattleAnimAttacker/Target and the move animation. Transform's animation
        // (AnimTask_TransformMon -> HandleSpeciesGfxDataChange) changes the battle's memory: applied
        // here as the finished animation leaves it.
        if move_ as u32 == MOVE_TRANSFORM {
            let atk = self.get(self.battler_attacker());
            let def = self.get(self.battler_target());
            let def_mon = if self.get_battler_side(def) == B_SIDE_OPPONENT as u8 {
                self.enemy_party(self.get(self.battler_party_indexes(def as usize)) as usize).addr
            } else {
                self.player_party(self.get(self.battler_party_indexes(def as usize)) as usize).addr
            };
            let target_species = self.get_mon_data(def_mon, MON_DATA_SPECIES) as u16;
            let atk_mon = if self.get_battler_side(atk) == B_SIDE_PLAYER as u8 {
                self.player_party(self.get(self.battler_party_indexes(atk as usize)) as usize).addr
            } else {
                self.enemy_party(self.get(self.battler_party_indexes(atk as usize)) as usize).addr
            };
            let _personality = self.get_mon_data(atk_mon, MON_DATA_PERSONALITY);
            let _ot_id = self.get_mon_data(atk_mon, MON_DATA_OT_ID);
            self.set(self.sprite_info(atk).transform_species(), target_species);
            let f = self.get(self.battle_mon_forms(def as usize));
            self.set(self.battle_mon_forms(atk as usize), f);
        }
    }

    /// `u8 GetTrainerHillTrainerFrontSpriteId(u16 trainerId)` (trainer_hill.c:312)
    #[allow(unused_variables)]
    pub fn get_trainer_hill_trainer_front_sprite_id(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetTrainerHillTrainerFrontSpriteId (Trainer Hill)")
    }

    /// `void InitTrainerHillBattleStruct(void)` (trainer_hill.c:324)
    #[allow(unused_variables)]
    pub fn init_trainer_hill_battle_struct(&mut self) {
        self.unsupported("InitTrainerHillBattleStruct (Trainer Hill)")
    }

    /// `void FreeTrainerHillBattleStruct(void)` (trainer_hill.c:342)
    #[allow(unused_variables)]
    pub fn free_trainer_hill_battle_struct(&mut self) {
        let p = self.sym_addr_in("sFloorTrainers", "trainer_hill.o");
        if self.r32(p) != 0 {
            self.unsupported("FreeTrainerHillBattleStruct (Trainer Hill)");
        }
    }

    /// `bool8 InTrainerHillChallenge(void)` (trainer_hill.c:554)
    #[allow(unused_variables)]
    ///
    /// Emerald only: FireRed has no Trainer Hill (false).
    pub fn in_trainer_hill_challenge(&mut self) -> bool {
        if self.firered() {
            return false;
        }
        if self.var_get(em::VAR_TRAINER_HILL_IS_ACTIVE as u16) == 0 {
            return false;
        }
        self.unsupported("InTrainerHillChallenge (Trainer Hill)")
    }

    /// `u8 GetTrainerEncounterMusicIdInTrainerHill(u16 trainerId)` (trainer_hill.c:905)
    #[allow(unused_variables)]
    pub fn get_trainer_encounter_music_id_in_trainer_hill(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetTrainerEncounterMusicIdInTrainerHill (Trainer Hill)")
    }

    /// `u8 GetFrontierBrainTrainerPicIndex(void)` (frontier_util.c:2443)
    #[allow(unused_variables)]
    pub fn get_frontier_brain_trainer_pic_index(&mut self) -> u8 {
        self.unsupported("GetFrontierBrainTrainerPicIndex (Battle Frontier)")
    }

    /// `u8 GetPyramidRunMultiplier(void)` (battle_pyramid.c:1416)
    #[allow(unused_variables)]
    pub fn get_pyramid_run_multiplier(&mut self) -> u8 {
        self.unsupported("GetPyramidRunMultiplier (Battle Pyramid)")
    }

    /// `u8 InBattlePyramid(void)` (battle_pyramid.c:1422)
    #[allow(unused_variables)]
    ///
    /// Emerald only: FireRed has no Battle Pyramid (0).
    pub fn in_battle_pyramid(&mut self) -> u8 {
        if self.firered() {
            return 0;
        }
        let id = self.r16(self.sym_addr("gMapHeader") + crate::pokemon::MAP_HEADER_LAYOUT_ID);
        if id == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR {
            1
        } else if id == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_TOP {
            2
        } else {
            0
        }
    }

    /// `u8 GetTrainerEncounterMusicIdInBattlePyramid(u16 trainerId)` (battle_pyramid.c:1470)
    #[allow(unused_variables)]
    pub fn get_trainer_encounter_music_id_in_battle_pyramid(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetTrainerEncounterMusicIdInBattlePyramid (Battle Pyramid)")
    }

    /// `u16 GetBattlePyramidPickupItemId(void)` (battle_pyramid.c:1958)
    #[allow(unused_variables)]
    pub fn get_battle_pyramid_pickup_item_id(&mut self) -> u16 {
        self.unsupported("GetBattlePyramidPickupItemId (Battle Pyramid)")
    }

    /// `u8 BattleArena_ShowJudgmentWindow(u8 *state)` (battle_arena.c:383)
    #[allow(unused_variables)]
    pub fn battle_arena_show_judgment_window(&mut self, state: u32 /* u8 *state (an address) */) -> u8 {
        self.unsupported("BattleArena_ShowJudgmentWindow (Battle Arena)")
    }

    /// `void BattleArena_InitPoints(void)` (battle_arena.c:569)
    #[allow(unused_variables)]
    pub fn battle_arena_init_points(&mut self) {
        let bs = self.battle_struct();
        self.set(bs.arena_mind_points(0), 0);
        self.set(bs.arena_mind_points(1), 0);
        self.set(bs.arena_skill_points(0), 0);
        self.set(bs.arena_skill_points(1), 0);
        let hp = self.get(self.battle_mons(0).hp());
        self.set(bs.arena_start_hp(0), hp);
        let hp = self.get(self.battle_mons(1).hp());
        self.set(bs.arena_start_hp(1), hp);
    }

    /// `void BattleArena_AddMindPoints(u8 battler)` (battle_arena.c:583)
    #[allow(unused_variables)]
    pub fn battle_arena_add_mind_points(&mut self, battler: u8) {
        let cur = self.get(self.current_move());
        let r = self.r8(self.sym_addr_in("sMindRatings", "battle_arena.o") + cur as u32) as i8;
        let at = self.battle_struct().arena_mind_points(battler as usize);
        self.update(at, |p| p.wrapping_add(r));
    }

    /// `void BattleArena_AddSkillPoints(u8 battler)` (battle_arena.c:588)
    #[allow(unused_variables)]
    pub fn battle_arena_add_skill_points(&mut self, battler: u8) {
        let skill = self.battle_struct().arena_skill_points(battler as usize);
        if self.get(self.hit_marker()) & HITMARKER_OBEYS != 0 {
            let failed = self.battle_struct().already_statused_move_attempt();
            let flags = self.get(self.move_result_flags()) as u32;
            if self.get(failed) as u32 & (1 << battler) != 0 {
                self.update(failed, |f| f & !(1u8 << battler));
                self.update(skill, |p| p.wrapping_sub(2));
            } else if flags & MOVE_RESULT_NO_EFFECT != 0 {
                if flags & MOVE_RESULT_MISSED == 0 || self.get(self.battle_communication(MISS_TYPE as usize)) as u32 != B_MSG_PROTECTED {
                    self.update(skill, |p| p.wrapping_sub(2));
                }
            } else if flags & MOVE_RESULT_SUPER_EFFECTIVE != 0 && flags & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0 {
                self.update(skill, |p| p.wrapping_add(1));
            } else if flags & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
                self.update(skill, |p| p.wrapping_add(2));
            } else if flags & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0 {
                self.update(skill, |p| p.wrapping_sub(1));
            } else if self.get(self.protect_structs(battler as usize).protected()) == 0 {
                self.update(skill, |p| p.wrapping_add(1));
            }
        }
    }

    /// `void BattleArena_DeductSkillPoints(u8 battler, u16 stringId)` (battle_arena.c:624)
    #[allow(unused_variables)]
    pub fn battle_arena_deduct_skill_points(&mut self, battler: u8, string_id: u16) {
        self.em_only("BattleArena_DeductSkillPoints");
        match string_id as u32 {
            STRINGID_PKMNSXMADEYUSELESS
            | STRINGID_PKMNSXMADEITINEFFECTIVE
            | STRINGID_PKMNSXPREVENTSFLINCHING
            | STRINGID_PKMNSXBLOCKSY2
            | STRINGID_PKMNSXPREVENTSYLOSS
            | STRINGID_PKMNSXMADEYINEFFECTIVE
            | STRINGID_PKMNSXPREVENTSBURNS
            | STRINGID_PKMNSXBLOCKSY
            | STRINGID_PKMNPROTECTEDBY
            | STRINGID_PKMNPREVENTSUSAGE
            | STRINGID_PKMNRESTOREDHPUSING
            | STRINGID_PKMNPREVENTSPARALYSISWITH
            | STRINGID_PKMNPREVENTSROMANCEWITH
            | STRINGID_PKMNPREVENTSPOISONINGWITH
            | STRINGID_PKMNPREVENTSCONFUSIONWITH
            | STRINGID_PKMNRAISEDFIREPOWERWITH
            | STRINGID_PKMNANCHORSITSELFWITH
            | STRINGID_PKMNPREVENTSSTATLOSSWITH
            | STRINGID_PKMNSTAYEDAWAKEUSING => {
                let skill = self.battle_struct().arena_skill_points(battler as usize);
                self.update(skill, |p| p.wrapping_sub(3));
            }
            _ => {}
        }
    }

    /// `void DrawArenaRefereeTextBox(void)` (battle_arena.c:773)
    #[allow(unused_variables)]
    pub fn draw_arena_referee_text_box(&mut self) {
        // display
    }

    /// `void EraseArenaRefereeTextBox(void)` (battle_arena.c:796)
    #[allow(unused_variables)]
    pub fn erase_arena_referee_text_box(&mut self) {
        // display
    }

    /// `u32 GetAiScriptsInBattleFactory(void)` (battle_factory.c:889)
    #[allow(unused_variables)]
    pub fn get_ai_scripts_in_battle_factory(&mut self) -> u32 {
        self.unsupported("GetAiScriptsInBattleFactory (Battle Factory)")
    }

    /// `bool8 InBattlePike(void)` (battle_pike.c:1326)
    #[allow(unused_variables)]
    ///
    /// Emerald only: FireRed has no Battle Pike (false).
    pub fn in_battle_pike(&mut self) -> bool {
        if self.firered() {
            return false;
        }
        let id = self.r16(self.sym_addr("gMapHeader") + crate::pokemon::MAP_HEADER_LAYOUT_ID);
        id == LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_THREE_PATH_ROOM
            || id == LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_ROOM_NORMAL
            || id == LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_ROOM_WILD_MONS
            || id == LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_ROOM_UNUSED
    }

    /// `void OpenLink(void)` (link.c:367)
    #[allow(unused_variables)]
    pub fn open_link(&mut self) {
        self.unsupported("OpenLink (link battles)")
    }

    /// `u8 GetLinkPlayerCount(void)` (link.c:752)
    #[allow(unused_variables)]
    pub fn get_link_player_count(&mut self) -> u8 {
        self.unsupported("GetLinkPlayerCount (link battles)")
    }

    /// `u8 GetMultiplayerId(void)` (link.c:1022)
    #[allow(unused_variables)]
    pub fn get_multiplayer_id(&mut self) -> u8 {
        self.unsupported("GetMultiplayerId (link battles: the serial hardware)")
    }

    /// `u8 BitmaskAllOtherLinkPlayers(void)` (link.c:1030)
    #[allow(unused_variables)]
    pub fn bitmask_all_other_link_players(&mut self) -> u8 {
        self.unsupported("BitmaskAllOtherLinkPlayers (link battles)")
    }

    /// `bool8 SendBlock(u8 unused, const void *src, u16 size)` (link.c:1038)
    #[allow(unused_variables)]
    pub fn send_block(&mut self, unused: u8, src: u32 /* void *src (an address) */, size: u16) -> bool {
        self.unsupported("SendBlock (link battles)")
    }

    /// `bool8 IsLinkTaskFinished(void)` (link.c:1060)
    #[allow(unused_variables)]
    pub fn is_link_task_finished(&mut self) -> bool {
        self.unsupported("IsLinkTaskFinished (link battles)")
    }

    /// `u8 GetBlockReceivedStatus(void)` (link.c:1068)
    #[allow(unused_variables)]
    pub fn get_block_received_status(&mut self) -> u8 {
        self.unsupported("GetBlockReceivedStatus (link battles)")
    }

    /// `void ResetBlockReceivedFlags(void)` (link.c:1084)
    #[allow(unused_variables)]
    pub fn reset_block_received_flags(&mut self) {
        self.unsupported("ResetBlockReceivedFlags (link battles)")
    }

    /// `void ResetBlockReceivedFlag(u8 who)` (link.c:1100)
    #[allow(unused_variables)]
    pub fn reset_block_received_flag(&mut self, who: u8) {
        self.unsupported("ResetBlockReceivedFlag (link battles)")
    }

    /// `void CheckShouldAdvanceLinkState(void)` (link.c:1112)
    #[allow(unused_variables)]
    pub fn check_should_advance_link_state(&mut self) {
        self.unsupported("CheckShouldAdvanceLinkState (link battles)")
    }

    /// `u8 GetLinkPlayerCount_2(void)` (link.c:1366)
    #[allow(unused_variables)]
    pub fn get_link_player_count_2(&mut self) -> u8 {
        self.unsupported("GetLinkPlayerCount_2 (link battles)")
    }

    /// `bool8 IsLinkMaster(void)` (link.c:1371)
    #[allow(unused_variables)]
    pub fn is_link_master(&mut self) -> bool {
        self.unsupported("IsLinkMaster (link battles)")
    }

    /// `void SetCloseLinkCallback(void)` (link.c:1401)
    #[allow(unused_variables)]
    pub fn set_close_link_callback(&mut self) {
        self.unsupported("SetCloseLinkCallback (link battles)")
    }

    /// `void SetLinkStandbyCallback(void)` (link.c:1518)
    #[allow(unused_variables)]
    pub fn set_link_standby_callback(&mut self) {
        self.unsupported("SetLinkStandbyCallback (link battles)")
    }

    /// `void SetWirelessCommType1(void)` (link.c:1812)
    #[allow(unused_variables)]
    pub fn set_wireless_comm_type1(&mut self) {
        self.unsupported("SetWirelessCommType1 (link battles)")
    }

    /// `void ResetMapMusic(void)` (sound.c:106)
    #[allow(unused_variables)]
    pub fn reset_map_music(&mut self) {
        // display: music
    }

    /// `void PlayNewMapMusic(u16 songNum)` (sound.c:119)
    #[allow(unused_variables)]
    pub fn play_new_map_music(&mut self, song_num: u16) {
        // display: music
    }

    /// `void FadeOutMapMusic(u8 speed)` (sound.c:133)
    #[allow(unused_variables)]
    pub fn fade_out_map_music(&mut self, speed: u8) {
        // display: music
    }

    /// `void PlayFanfare(u16 songNum)` (sound.c:212)
    #[allow(unused_variables)]
    pub fn play_fanfare(&mut self, song_num: u16) {
        // display: music
    }

    /// `void PlayCry_Normal(u16 species, s8 pan)` (sound.c:301)
    #[allow(unused_variables)]
    pub fn play_cry_normal(&mut self, species: u16, pan: i8) {
        // display: sound
    }

    /// `void PlayCry_ByMode(u16 species, s8 pan, u8 mode)` (sound.c:315)
    #[allow(unused_variables)]
    pub fn play_cry_by_mode(&mut self, species: u16, pan: i8, mode: u8) {
        // display: sound
    }

    /// `bool8 IsCryFinished(void)` (sound.c:496)
    #[allow(unused_variables)]
    pub fn is_cry_finished(&mut self) -> bool {
        // display: sound (none plays)
        true
    }

    /// `void StopCryAndClearCrySongs(void)` (sound.c:509)
    #[allow(unused_variables)]
    pub fn stop_cry_and_clear_cry_songs(&mut self) {
        // display: sound
    }

    /// `bool8 IsCryPlayingOrClearCrySongs(void)` (sound.c:520)
    #[allow(unused_variables)]
    pub fn is_cry_playing_or_clear_cry_songs(&mut self) -> bool {
        // display: sound (none plays)
        false
    }

    /// `void PlayBGM(u16 songNum)` (sound.c:562)
    #[allow(unused_variables)]
    pub fn play_bgm(&mut self, song_num: u16) {
        // display: music
    }

    /// `void PlaySE(u16 songNum)` (sound.c:571)
    #[allow(unused_variables)]
    pub fn play_se(&mut self, song_num: u16) {
        // display: sound
    }

    /// `void PlaySE12WithPanning(u16 songNum, s8 pan)` (sound.c:576)
    #[allow(unused_variables)]
    pub fn play_se12_with_panning(&mut self, song_num: u16, pan: i8) {
        // display: sound
    }

    /// `void SetMainCallback2(MainCallback callback)` (main.c:204)
    #[allow(unused_variables)]
    pub fn set_main_callback2(&mut self, callback: u32 /* MainCallback callback */) {
        self.set(self.main().callback2(), callback);
        self.stp_update_callback2();
        self.set(self.main().state(), 0);
    }

    /// `void SetVBlankCallback(IntrCallback callback)` (main.c:322)
    #[allow(unused_variables)]
    pub fn set_v_blank_callback(&mut self, callback: u32 /* IntrCallback callback */) {
        self.set(self.main().vblank_callback(), callback);
    }

    /// `void SetHBlankCallback(IntrCallback callback)` (main.c:327)
    #[allow(unused_variables)]
    pub fn set_h_blank_callback(&mut self, callback: u32 /* IntrCallback callback */) {
        self.set(self.main().hblank_callback(), callback);
    }

    /// `void BeginEvolutionScene(struct Pokemon *mon, u16 postEvoSpecies, bool8 canStopEvo, u8 partyId)` (evolution_scene.c:199)
    #[allow(unused_variables)]
    pub fn begin_evolution_scene(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, post_evo_species: u16, can_stop_evo: bool, party_id: u8) {
        self.unsupported("BeginEvolutionScene (evolution)")
    }

    /// `void EvolutionScene(struct Pokemon *mon, u16 postEvoSpecies, bool8 canStopEvo, u8 partyId)` (evolution_scene.c:209)
    #[allow(unused_variables)]
    pub fn evolution_scene(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, post_evo_species: u16, can_stop_evo: bool, party_id: u8) {
        self.unsupported("EvolutionScene (evolution)")
    }

    /// `void ShowSelectMovePokemonSummaryScreen(struct Pokemon *mons, u8 monIndex, u8 maxMonIndex, void (*callback)(void), u16 newMove)` (pokemon_summary_screen.c:1122)
    #[allow(unused_variables)]
    pub fn show_select_move_pokemon_summary_screen(&mut self, mons: u32 /* struct Pokemon *mons (an address) */, mon_index: u8, max_mon_index: u8, callback: u32 /* void (*callback)(void) */, new_move: u16) {
        self.unsupported("ShowSelectMovePokemonSummaryScreen (the summary screen)")
    }

    /// `u8 GetMoveSlotToReplace(void)` (pokemon_summary_screen.c:2313)
    #[allow(unused_variables)]
    ///
    /// FireRed's (pokemon_summary_screen.c:3392) returns `sMoveSwapCursorPos`.
    pub fn get_move_slot_to_replace(&mut self) -> u8 {
        if self.firered() {
            return self.r8(self.sym_addr_in("sMoveSwapCursorPos", "pokemon_summary_screen.o"));
        }
        self.r8(self.sym_addr_in("sMoveSlotToReplace", "pokemon_summary_screen.o"))
    }

    /// `void SummaryScreen_SetAnimDelayTaskId(u8 taskId)` (pokemon_summary_screen.c:3980)
    #[allow(unused_variables)]
    pub fn summary_screen_set_anim_delay_task_id(&mut self, task_id: u8) {
        // display
    }

    /// `void RtcCalcLocalTime(void)` (rtc.c:288)
    #[allow(unused_variables)]
    pub fn rtc_calc_local_time(&mut self) {
        self.unsupported("RtcCalcLocalTime (the real-time clock)")
    }

    /// `u8 GetBattlerSpriteCoord(u8 battlerId, u8 coordType)` (battle_anim_mons.c:112)
    #[allow(unused_variables)]
    pub fn get_battler_sprite_coord(&mut self, battler_id: u8, coord_type: u8) -> u8 {
        // display: sprite coordinates
        0
    }

    /// `u8 GetBattlerSpriteDefault_Y(u8 battlerId)` (battle_anim_mons.c:327)
    #[allow(unused_variables)]
    pub fn get_battler_sprite_default_y(&mut self, battler_id: u8) -> u8 {
        // display: sprite coordinates
        0
    }

    /// `void StoreSpriteCallbackInData6(struct Sprite *sprite, void (*callback)(struct Sprite *))` (battle_anim_mons.c:417)
    #[allow(unused_variables)]
    pub fn store_sprite_callback_in_data6(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, callback: u32 /* void (*callback)(struct Sprite *) */) {
        // display
    }

    /// `void SetSpritePrimaryCoordsFromSecondaryCoords(struct Sprite *sprite)` (battle_anim_mons.c:812)
    #[allow(unused_variables)]
    pub fn set_sprite_primary_coords_from_secondary_coords(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        // display
    }

    /// `u8 GetBattlerSide(u8 battlerId)` (battle_anim_mons.c:849)
    #[inline]
    #[allow(unused_variables)]
    pub fn get_battler_side(&mut self, battler_id: u8) -> u8 {
        // GET_BATTLER_SIDE2: gBattlerPositions[battlerId] & BIT_SIDE
        self.mem.r8(self.g.battler_positions + battler_id as u32) & BIT_SIDE as u8
    }

    /// `u8 GetBattlerPosition(u8 battlerId)` (battle_anim_mons.c:854)
    #[inline]
    #[allow(unused_variables)]
    pub fn get_battler_position(&mut self, battler_id: u8) -> u8 {
        self.mem.r8(self.g.battler_positions + battler_id as u32)
    }

    /// `u8 GetBattlerAtPosition(u8 position)` (battle_anim_mons.c:859)
    #[inline]
    #[allow(unused_variables)]
    pub fn get_battler_at_position(&mut self, position: u8) -> u8 {
        let count = self.mem.r8(self.g.battlers_count);
        let positions = self.g.battler_positions;
        let mut i: u8 = 0;
        while i < count {
            if self.mem.r8(positions + i as u32) == position {
                break;
            }
            i += 1;
        }
        i
    }

    /// `bool8 IsBattlerSpritePresent(u8 battlerId)` (battle_anim_mons.c:871)
    #[allow(unused_variables)]
    ///
    /// FireRed's (battle_anim_mons.c) has no contest test.
    pub fn is_battler_sprite_present(&mut self, battler_id: u8) -> bool {
        if !self.firered() && self.get(self.main().in_battle()) == 0 {
            // IsContest()
            self.unsupported("IsBattlerSpritePresent outside a battle (contests)");
        }
        if self.get(self.battler_positions(battler_id as usize)) == 0xFF {
            return false;
        }
        let idx = self.get(self.battler_party_indexes(battler_id as usize)) as usize;
        if self.get_battler_side(battler_id) != B_SIDE_PLAYER as u8 {
            if self.get_mon_data(self.enemy_party(idx).addr, MON_DATA_HP) != 0 {
                return true;
            }
        } else if self.get_mon_data(self.player_party(idx).addr, MON_DATA_HP) != 0 {
            return true;
        }
        false
    }

    /// `bool8 IsDoubleBattle(void)` (battle_anim_mons.c:902)
    #[allow(unused_variables)]
    pub fn is_double_battle(&mut self) -> bool {
        self.get(self.battle_type_flags()) & BATTLE_TYPE_DOUBLE != 0
    }

    /// `u8 GetBattlerSpriteSubpriority(u8 battlerId)` (battle_anim_mons.c:2035)
    #[allow(unused_variables)]
    pub fn get_battler_sprite_subpriority(&mut self, battler_id: u8) -> u8 {
        if self.get(self.main().in_battle()) == 0 {
            // IsContest()
            return if battler_id == 2 { 30 } else { 40 };
        }
        match self.get_battler_position(battler_id) as u32 {
            B_POSITION_PLAYER_LEFT => 30,
            B_POSITION_PLAYER_RIGHT => 20,
            B_POSITION_OPPONENT_LEFT => 40,
            _ => 50,
        }
    }

    /// `void SetPCBoxToSendMon(u8 boxId)` (field_specials.c:3395)
    #[allow(unused_variables)]
    pub fn set_pc_box_to_send_mon(&mut self, box_id: u8) {
        let a = self.sym_addr_in("sPCBoxToSendMon", "field_specials.o");
        self.w8(a, box_id);
    }

    /// `u16 GetPCBoxToSendMon(void)` (field_specials.c:3400)
    #[allow(unused_variables)]
    pub fn get_pc_box_to_send_mon(&mut self) -> u16 {
        self.r8(self.sym_addr_in("sPCBoxToSendMon", "field_specials.o")) as u16
    }

    /// `bool8 ShouldShowBoxWasFullMessage(void)` (field_specials.c:3405)
    #[allow(unused_variables)]
    pub fn should_show_box_was_full_message(&mut self) -> bool {
        self.unsupported("ShouldShowBoxWasFullMessage (catching)")
    }

}

// --- Emerald's save blocks (the same in the stp build and the cartridge; offsets from the ELFs'
// debug info) ---------------------------------------------------------------------------------
pub(crate) const SB1_SEEN1: u32 = 0x988;
pub(crate) const SB1_FLAGS: u32 = 0x1270;
pub(crate) const SB1_VARS: u32 = 0x139C;
pub(crate) const SB1_GAME_STATS: u32 = 0x159C;
pub(crate) const SB1_TV_SHOWS: u32 = 0x27CC;
pub(crate) const SB1_ENIGMA_BERRY: u32 = 0x31F8;
pub(crate) const SB1_SEEN2: u32 = 0x3B24;
/// `gSaveBlock1Ptr->location` (`struct WarpData`: `s8 mapGroup, mapNum`).
pub(crate) const SB1_LOCATION: u32 = 4;
/// `struct EnigmaBerry`: `berry.maxYield`, `berry.stageDuration`, `checksum`.
const ENIGMA_MAX_YIELD: u32 = 10;
const ENIGMA_STAGE_DURATION: u32 = 20;
const ENIGMA_CHECKSUM: u32 = 48;
pub(crate) const SB2_PLAYER_NAME: u32 = 0;
pub(crate) const SB2_PLAYER_TRAINER_ID: u32 = 10;
pub(crate) const SB2_POKEDEX_NATIONAL_MAGIC: u32 = 24 + 2;
pub(crate) const SB2_POKEDEX_UNOWN_PERSONALITY: u32 = 24 + 4;
pub(crate) const SB2_POKEDEX_SPINDA_PERSONALITY: u32 = 24 + 8;
pub(crate) const SB2_POKEDEX_OWNED: u32 = 24 + 16;
pub(crate) const SB2_POKEDEX_SEEN: u32 = 24 + 68;
pub(crate) const SB2_ENCRYPTION_KEY: u32 = 0xAC;
/// `struct PokedexEntry`'s size (`height` at 12, `weight` at 14).
const POKEDEX_ENTRY_SIZE: u32 = 32;
// --- FireRed's save blocks (include/global.h; the stp build and the cartridge) -----------------
pub(crate) const FR_SB1_SEEN1: u32 = 0x5F8;
pub(crate) const FR_SB1_FLAGS: u32 = 0xEE0;
pub(crate) const FR_SB1_VARS: u32 = 0x1000;
pub(crate) const FR_SB1_GAME_STATS: u32 = 0x1200;
pub(crate) const FR_SB1_ENIGMA_BERRY: u32 = 0x30EC;
pub(crate) const FR_SB1_SEEN2: u32 = 0x3A18;
/// `pokedex.nationalMagic` (byte 3 of `struct Pokedex`; byte 2 is `unused`).
pub(crate) const FR_SB2_POKEDEX_NATIONAL_MAGIC: u32 = 24 + 3;
pub(crate) const FR_SB2_ENCRYPTION_KEY: u32 = 0xF20;
/// FireRed's `struct PokedexEntry` (an extra `unusedDescription` pointer).
const FR_POKEDEX_ENTRY_SIZE: u32 = 0x24;
/// FireRed's `struct EnigmaBerry`: `itemEffect` and `holdEffect` (the same layout as Emerald's).
const ENIGMA_ITEM_EFFECT: u32 = 28;
const ENIGMA_HOLD_EFFECT: u32 = 46;
/// FireRed's quest log (quest_log.h, event_data.c).
const QL_PLAYBACK_STATE_RUNNING: u8 = 1;
const QL_PLAYBACK_STATE_RECORDING: u8 = 2;
/// `struct BattleMsgData`.
const BATTLE_MSG_CURRENT_MOVE: u32 = 0;
const BATTLE_MSG_LAST_ITEM: u32 = 4;
const BATTLE_MSG_LAST_ABILITY: u32 = 6;
const BATTLE_MSG_SCR_ACTIVE: u32 = 7;
const BATTLE_MSG_BAK_SCRIPT_PARTY_IDX: u32 = 8;
const BATTLE_MSG_HP_SCALE: u32 = 9;
const BATTLE_MSG_ITEM_EFFECT_BATTLER: u32 = 10;
const BATTLE_MSG_MOVE_TYPE: u32 = 11;
const BATTLE_MSG_ABILITIES: u32 = 12;
const BATTLE_MSG_TEXT_BUFFS: u32 = 16;
const TEXT_BUFF_ARRAY_COUNT: u32 = 16;
/// recorded_battle.c's `BATTLER_RECORD_SIZE`.
const BATTLER_RECORD_SIZE: u32 = 664;
const B_RECORD_MODE_RECORDING: u32 = 1;
const B_RECORD_MODE_PLAYBACK: u32 = 2;
/// `ACTION_MOVE_CHANGE` (recorded_battle.h).
const ACTION_MOVE_CHANGE: u8 = 6;
/// battle_tv.c's `PTS_EFFECTIVENESS` and `FNT_OTHER`, and `TABLE_END`.
const PTS_EFFECTIVENESS: u8 = 1;
const FNT_OTHER: u32 = 15;
const TABLE_END: u16 = 0xFFFF;
/// tv.c.
const TVSHOW_OFF_AIR: u8 = 0;
const TVSHOW_BATTLE_SEMINAR: u8 = 33;
const NUM_NORMAL_TVSHOW_SLOTS: u32 = 5;
const LAST_TVSHOW_IDX: u32 = NUM_NORMAL_TVSHOW_SLOTS + 20 - 1;
const TVSHOW_SIZE: u32 = 36;
/// string_util.h's `enum StringConvertMode` and characters.h.
const STR_CONV_MODE_RIGHT_ALIGN: u32 = 1;
const STR_CONV_MODE_LEADING_ZEROS: u32 = 2;
const CHAR_SPACER: u8 = 0x77;
const CHAR_QUESTION_MARK: u8 = 0xAC;
const EXT_CTRL_CODE_COLOR: u8 = 0x01;
const EXT_CTRL_CODE_HIGHLIGHT: u8 = 0x02;
const EXT_CTRL_CODE_SHADOW: u8 = 0x03;
/// `GetExtCtrlCodeLength`'s table.
const EXT_CTRL_CODE_LENGTHS: [u8; 25] = [1, 2, 2, 2, 4, 2, 2, 1, 2, 1, 1, 3, 2, 2, 2, 1, 3, 2, 2, 2, 2, 1, 1, 1, 1];
/// layouts.h (Emerald).
const LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_THREE_PATH_ROOM: u16 = 351;
const LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_ROOM_NORMAL: u16 = 352;
const LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_ROOM_WILD_MONS: u16 = 358;
const LAYOUT_BATTLE_FRONTIER_BATTLE_PIKE_ROOM_UNUSED: u16 = 359;
const LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR: u16 = 361;
const LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_TOP: u16 = 378;
/// `struct Sprite`: its size and `invisible` (bit 2 of the halfword at 62).
const SPRITE_SIZE: u32 = 68;
const SPRITE_INVISIBLE: u32 = 62;

/// The other files' helpers the ported functions use.
impl<'e> Battle<'e> {
    /// `gSaveBlock1Ptr` (the offsets into it differ between the games: see [`Battle::off`]).
    #[inline]
    pub(crate) fn sb1(&self) -> u32 {
        self.get(self.save_block1_ptr())
    }

    /// `gSaveBlock2Ptr`.
    #[inline]
    pub(crate) fn sb2(&self) -> u32 {
        self.get(self.save_block2_ptr())
    }

    /// A save-block offset: Emerald's or FireRed's.
    #[inline]
    pub(crate) fn off(&self, emerald: u32, firered: u32) -> u32 {
        if self.firered() { firered } else { emerald }
    }

    /// `gSaveBlock1Ptr->enigmaBerry.itemEffect`.
    pub(crate) fn sb1_enigma_item_effect(&self) -> u32 {
        self.sb1() + self.off(SB1_ENIGMA_BERRY, FR_SB1_ENIGMA_BERRY) + ENIGMA_ITEM_EFFECT
    }

    /// `&gSaveBlock1Ptr->enigmaBerry.holdEffect`.
    pub(crate) fn sb1_enigma_hold_effect(&self) -> u32 {
        self.sb1() + self.off(SB1_ENIGMA_BERRY, FR_SB1_ENIGMA_BERRY) + ENIGMA_HOLD_EFFECT
    }

    /// event_data.c's `GetVarPointer` (FireRed's, event_data.c:186, with the quest log's
    /// branches first).
    fn get_var_pointer(&mut self, id: u16) -> u32 {
        if (id as u32) < VARS_START {
            0
        } else if (id as u32) < SPECIAL_VARS_START {
            if self.firered() {
                self.fr_quest_log_flag_or_var(false, id);
            }
            self.sb1() + self.off(SB1_VARS, FR_SB1_VARS) + 2 * (id as u32 - VARS_START)
        } else {
            self.r32(self.sym_addr("gSpecialVars") + 4 * (id as u32 - SPECIAL_VARS_START))
        }
    }

    /// event_data.c's `GetFlagPointer` (FireRed's `GetFlagAddr`, event_data.c:257, with the
    /// quest log's branches first).
    fn get_flag_pointer(&mut self, id: u16) -> u32 {
        if id == 0 {
            0
        } else if (id as u32) < SPECIAL_FLAGS_START {
            if self.firered() {
                self.fr_quest_log_flag_or_var(true, id);
            }
            self.sb1() + self.off(SB1_FLAGS, FR_SB1_FLAGS) + id as u32 / 8
        } else {
            self.sym_addr_in("sSpecialFlags", "event_data.o") + (id as u32 - SPECIAL_FLAGS_START) / 8
        }
    }

    /// FireRed's `GetFlagAddr` / `GetVarPointer`: `switch (gQuestLogPlaybackState)`. RUNNING
    /// (quest-log playback) copies the recorded value into the save block; RECORDING records the
    /// flag's byte or the var when the quest log keeps it.
    fn fr_quest_log_flag_or_var(&mut self, is_flag: bool, idx: u16) {
        let state = self.r8(self.sym_addr("gQuestLogPlaybackState"));
        match state {
            QL_PLAYBACK_STATE_RUNNING => {
                let ptr = self.quest_log_get_flag_or_var_ptr(is_flag, idx);
                if ptr != 0 {
                    if is_flag {
                        // gSaveBlock1Ptr->flags[idx / 8] = *(u8 *)ptr
                        let v = self.r8(ptr);
                        let at = self.sb1() + FR_SB1_FLAGS + idx as u32 / 8;
                        self.w8(at, v);
                    } else {
                        // gSaveBlock1Ptr->vars[idx - VARS_START] = *(u16 *)ptr
                        let v = self.r16(ptr);
                        let at = self.sb1() + FR_SB1_VARS + 2 * (idx as u32 - VARS_START);
                        self.w16(at, v);
                    }
                }
            }
            QL_PLAYBACK_STATE_RECORDING => {
                let i = if is_flag { idx } else { idx.wrapping_sub(VARS_START as u16) };
                if self.is_flag_or_var_stored_in_quest_log(i, !is_flag) {
                    let last = self.sym_addr("gLastQuestLogStoredFlagOrVarIdx");
                    self.w16(last, i);
                    let value = if is_flag {
                        self.r8(self.sb1() + FR_SB1_FLAGS + idx as u32 / 8) as u16
                    } else {
                        self.r16(self.sb1() + FR_SB1_VARS + 2 * i as u32)
                    };
                    self.quest_log_set_flag_or_var(is_flag, idx, value);
                }
            }
            _ => {}
        }
    }

    /// event_data.c's `IsFlagOrVarStoredInQuestLog` (FireRed).
    fn is_flag_or_var_stored_in_quest_log(&self, idx: u16, is_var: bool) -> bool {
        let idx = idx as u32;
        if !is_var {
            if idx < firered::STORY_FLAGS_START {
                return false;
            }
            if idx >= firered::SYS_FLAGS && idx < firered::PERMA_SYS_FLAGS_START {
                return false;
            }
        } else {
            if idx < firered::VAR_ICE_STEP_COUNT - VARS_START {
                return false;
            }
            if idx >= firered::VAR_MAP_SCENE_PALLET_TOWN_OAK - VARS_START && idx < firered::VAR_PORTHOLE - VARS_START {
                return false;
            }
        }
        true
    }

    /// quest_log.c's `struct FlagOrVarRecord *` at `sFlagOrVarPlayhead` when the record can be
    /// read or written: `gQuestLogCurActionIdx` within the scene and the playhead before the end.
    fn quest_log_record_at_playhead(&self) -> Option<u32> {
        let cur = self.r16(self.sym_addr("gQuestLogCurActionIdx"));
        if cur == 0 {
            return None;
        }
        if cur >= self.r16(self.sym_addr("sMaxActionsInScene")) {
            return None;
        }
        let playhead = self.r16(self.sym_addr_in("sFlagOrVarPlayhead", "quest_log.o"));
        if playhead >= self.r16(self.sym_addr_in("sNumFlagsOrVars", "quest_log.o")) {
            return None;
        }
        let records = self.r32(self.sym_addr_in("sFlagOrVarRecords", "quest_log.o"));
        Some(records + 4 * playhead as u32) // { u16 idx:15; u16 isFlag:1; u16 value; }
    }

    /// `sFlagOrVarPlayhead++`.
    fn quest_log_advance_playhead(&mut self) {
        let at = self.sym_addr_in("sFlagOrVarPlayhead", "quest_log.o");
        let v = self.r16(at).wrapping_add(1);
        self.w16(at, v);
    }

    /// quest_log.c's `QuestLogGetFlagOrVarPtr` (an address, or 0).
    fn quest_log_get_flag_or_var_ptr(&mut self, is_flag: bool, idx: u16) -> u32 {
        let Some(rec) = self.quest_log_record_at_playhead() else { return 0 };
        let h = self.r16(rec);
        if h & 0x7FFF == idx && (h >> 15) as u8 == is_flag as u8 {
            self.quest_log_advance_playhead();
            rec + 2 // &value
        } else {
            0
        }
    }

    /// quest_log.c's `QuestLogSetFlagOrVar`.
    fn quest_log_set_flag_or_var(&mut self, is_flag: bool, idx: u16, value: u16) {
        let Some(rec) = self.quest_log_record_at_playhead() else { return };
        // .idx = idx (15 bits); .isFlag = isFlag; .value = value
        let h = self.r16(rec);
        let h = (h & 0x8000) | (idx & 0x7FFF);
        self.w16(rec, h);
        let h = (h & 0x7FFF) | ((is_flag as u16) << 15);
        self.w16(rec, h);
        self.w16(rec + 2, value);
        self.quest_log_advance_playhead();
    }

    /// event_data.c's `FlagSet`.
    #[allow(dead_code)]
    pub(crate) fn flag_set(&mut self, id: u16) -> u8 {
        let ptr = self.get_flag_pointer(id);
        if ptr != 0 {
            let v = self.r8(ptr) | (1u8 << (id & 7));
            self.w8(ptr, v);
        }
        0
    }

    /// item.c's `SanitizeItemId` (`ITEMS_COUNT` from the size of `gItems`).
    fn sanitize_item_id(&self, item_id: u16) -> u16 {
        let count = match self.e.sym("gItems") {
            Some(s) => s.size / Item::sizeof(self.l),
            None => self.unsupported("gItems is not in this build's symbols"),
        };
        if item_id as u32 >= count { ITEM_NONE as u16 } else { item_id }
    }

    /// `Overworld_GetMapHeaderByGroupAndId(gSaveBlock1Ptr->location.mapGroup, .mapNum)`.
    fn current_map_header(&self) -> u32 {
        let loc = self.sb1() + SB1_LOCATION;
        // s8 -> u16: sign-extended
        let group = self.r8(loc) as i8 as i16 as u16 as u32;
        let num = self.r8(loc + 1) as i8 as i16 as u16 as u32;
        let groups = self.sym_addr("gMapGroups");
        let group_table = self.r32(groups + 4 * group);
        self.r32(group_table + 4 * num)
    }

    /// string_util.c's `StringGet_Nickname`.
    fn string_get_nickname(&mut self, str: u32) -> u32 {
        let limit = POKEMON_NAME_LENGTH;
        let mut i: u32 = 0;
        while i < limit {
            if self.r8(str + i) == EOS {
                return str + i;
            }
            i += 1;
        }
        self.w8(str + i, EOS);
        str + i
    }

    /// string_util.c's `GetExtCtrlCodeLength`.
    fn get_ext_ctrl_code_length(&self, code: u8) -> u8 {
        let mut length = 0;
        if (code as usize) < EXT_CTRL_CODE_LENGTHS.len() {
            length = EXT_CTRL_CODE_LENGTHS[code as usize];
        }
        length
    }

    /// string_util.c's `SkipExtCtrlCode`.
    fn skip_ext_ctrl_code(&self, s: u32) -> u32 {
        let mut s = s;
        while self.r8(s) == EXT_CTRL_CODE_BEGIN {
            s += 1;
            s += self.get_ext_ctrl_code_length(self.r8(s)) as u32;
        }
        s
    }

    /// party_menu.c's `BufferBattlePartyOrderBySide`.
    fn buffer_battle_party_order_by_side(&mut self, party_battle_order: u32, flank_id: u8, battler_id: u8) {
        let mut party_indexes = [0u8; 6];
        let left_battler;
        let right_battler;
        if self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8 {
            left_battler = self.get_battler_at_position(B_POSITION_PLAYER_LEFT as u8);
            right_battler = self.get_battler_at_position(B_POSITION_PLAYER_RIGHT as u8);
        } else {
            left_battler = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
            right_battler = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8);
        }

        if self.is_multi_battle() {
            if flank_id != 0 {
                self.w8(party_battle_order, 3 << 4);
                self.w8(party_battle_order + 1, 5 | (4 << 4));
                self.w8(party_battle_order + 2, 2 | (1 << 4));
            } else {
                self.w8(party_battle_order, 3);
                self.w8(party_battle_order + 1, 2 | (1 << 4));
                self.w8(party_battle_order + 2, 5 | (4 << 4));
            }
            return;
        } else if !self.is_double_battle() {
            let mut j = 1usize;
            party_indexes[0] = self.get(self.battler_party_indexes(left_battler as usize)) as u8;
            for i in 0..PARTY_SIZE as u8 {
                if i != party_indexes[0] {
                    party_indexes[j] = i;
                    j += 1;
                }
            }
        } else {
            let mut j = 2usize;
            party_indexes[0] = self.get(self.battler_party_indexes(left_battler as usize)) as u8;
            party_indexes[1] = self.get(self.battler_party_indexes(right_battler as usize)) as u8;
            for i in 0..PARTY_SIZE as u8 {
                if i != party_indexes[0] && i != party_indexes[1] {
                    party_indexes[j] = i;
                    j += 1;
                }
            }
        }

        for i in 0..3usize {
            self.w8(party_battle_order + i as u32, (party_indexes[i * 2] << 4) | party_indexes[1 + i * 2]);
        }
    }

    /// party_menu.c's `GetPartyIdFromBattleSlot`.
    fn get_party_id_from_battle_slot(&self, slot: u8) -> u8 {
        let order = self.sym_addr("gBattlePartyCurrentOrder");
        let mod_result = slot & 1;
        let v = self.r8(order + slot as u32 / 2);
        if mod_result != 0 { v & 0xF } else { v >> 4 }
    }

    /// party_menu.c's `SetPartyIdAtBattleSlot`.
    fn set_party_id_at_battle_slot(&mut self, slot: u8, set_val: u8) {
        let at = self.sym_addr("gBattlePartyCurrentOrder") + slot as u32 / 2;
        let v = self.r8(at);
        if slot & 1 != 0 {
            self.w8(at, (v & 0xF0) | set_val);
        } else {
            self.w8(at, (v & 0xF) | (set_val << 4));
        }
    }

    /// stp_vars.c's `Stp_UpdateCallback2` (the stp builds only). Emerald's `sStpCallbackMap2` is
    /// `{u32 value, void *addr}` pairs (the result is `value`); FireRed's is a NULL-terminated
    /// `const void *[]` (the result is the index + 1).
    fn stp_update_callback2(&mut self) {
        let Some(map) = self.e.sym_in("sStpCallbackMap2", Some("stp_vars.o")).map(|s| s.addr) else {
            return; // not in this build (SetMainCallback2 has no call)
        };
        let cb = self.get(self.main().callback2());
        let mut result: u32 = 0;
        let mut i: u32 = 0;
        if self.firered() {
            while self.r32(map + 4 * i) != 0 {
                if self.r32(map + 4 * i) == cb {
                    result = i + 1;
                    break;
                }
                i += 1;
            }
            let at = self.sym_addr_in("sStpCallback2", "stp_vars.o");
            self.w32(at, result);
            return;
        }
        while self.r32(map + 8 * i) != 0 {
            if self.r32(map + 8 * i + 4) == cb {
                result = self.r32(map + 8 * i);
                break;
            }
            i += 1;
        }
        let at = self.sym_addr_in("sStpCallback2", "stp_vars.o");
        self.w32(at, result);
    }

    /// `gBattleSpritesDataPtr->battlerData[battler]`.
    fn sprite_info(&self, battler: u8) -> BattleSpriteInfo {
        let base = self.get(self.battle_sprites_data_ptr().battler_data());
        BattleSpriteInfo::at(base + battler as u32 * BattleSpriteInfo::sizeof(self.l), self.l)
    }

    /// `gSprites[id].invisible`.
    fn sprite_invisible(&self, id: u8) -> bool {
        let a = self.sym_addr("gSprites") + SPRITE_SIZE * id as u32 + SPRITE_INVISIBLE;
        (self.r16(a) >> 2) & 1 != 0
    }

    /// battle_gfx_sfx_util.c's `ShouldAnimBeDoneRegardlessOfSubstitute`.
    fn should_anim_be_done_regardless_of_substitute(&self, anim_id: u8) -> bool {
        matches!(
            anim_id as u32,
            B_ANIM_SUBSTITUTE_FADE | B_ANIM_RAIN_CONTINUES | B_ANIM_SUN_CONTINUES | B_ANIM_SANDSTORM_CONTINUES | B_ANIM_HAIL_CONTINUES | B_ANIM_SNATCH_MOVE
        )
    }

    /// battle_tv.c's `GetBattlerMoveSlotId`.
    pub(crate) fn get_battler_move_slot_id(&mut self, battler_id: u8, move_id: u16) -> u8 {
        let idx = self.get(self.battler_party_indexes(battler_id as usize)) as usize;
        let mon = if self.get_battler_side(battler_id) == B_SIDE_PLAYER as u8 { self.player_party(idx).addr } else { self.enemy_party(idx).addr };
        let mut i: u32 = 0;
        loop {
            if i >= MAX_MON_MOVES {
                break;
            }
            if self.get_mon_data(mon, MON_DATA_MOVE1 + i) == move_id as u32 {
                break;
            }
            i += 1;
        }
        i as u8
    }

    /// battle_tv.c's `IsNotSpecialBattleString`.
    fn is_not_special_battle_string(&self, string_id: u16) -> bool {
        let table = self.sym_addr_in("sSpecialBattleStrings", "battle_tv.o");
        let mut i: u32 = 0;
        loop {
            if self.r16(table + 2 * i) == string_id {
                break;
            }
            i += 1;
            if self.r16(table + 2 * i) == TABLE_END {
                break;
            }
        }
        self.r16(table + 2 * i) == TABLE_END
    }

    /// battle_tv.c's `AddMovePoints`, for the cases reached outside link battles.
    fn add_move_points(&mut self, case_id: u8, arg1: u16, arg2: u8, _arg3: u8) {
        let attacker = self.get(self.battler_attacker());
        let atk_side = self.get_battler_side(attacker) as usize;
        let target = self.get(self.battler_target());
        let _def_side = self.get_battler_side(target);
        match case_id {
            PTS_EFFECTIVENESS => {
                let points = self.sym_addr_in("sPointsArray", "battle_tv.o");
                let row = self.r32(points + 4 * case_id as u32);
                let add = self.r16(row + 2 * arg2 as u32);
                let idx = self.get(self.battler_party_indexes(attacker as usize)) as usize * 4 + arg1 as usize;
                let at = self.battle_struct().tv_move_points().points(atk_side, idx);
                self.update(at, |p| (p as i32 + add as i32) as i16);
            }
            _ => self.unsupported(format!("AddMovePoints case {case_id} (link battles)")),
        }
    }

    /// battle_tv.c's `TrySetBattleSeminarShow`.
    fn try_set_battle_seminar_show(&mut self) {
        let flags = self.get(self.battle_type_flags());
        let attacker = self.get(self.battler_attacker());
        let target = self.get(self.battler_target());
        let am = self.battle_mons(attacker as usize);
        let cursor = self.get(self.move_selection_cursor(attacker as usize)) as usize;
        if flags & (BATTLE_TYPE_DOUBLE | BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) != 0 {
            return;
        } else if self.get_battler_side(attacker) == B_SIDE_OPPONENT as u8 {
            return;
        } else if (self.get(am.stat_stages(STAT_ACC as usize)) as i32) < DEFAULT_STAT_STAGE as i32 {
            return;
        } else if self.get(self.battle_mons(target as usize).stat_stages(STAT_EVASION as usize)) as i32 > DEFAULT_STAT_STAGE as i32 {
            return;
        } else if self.get(self.current_move()) as u32 == MOVE_HIDDEN_POWER || self.get(self.current_move()) as u32 == MOVE_WEATHER_BALL {
            return;
        } else if flags & (em::BATTLE_TYPE_PALACE | em::BATTLE_TYPE_PIKE | em::BATTLE_TYPE_PYRAMID) != 0 {
            return;
        } else if self.get(self.battle_moves(self.get(am.moves(cursor)) as usize).power()) == 0 {
            return;
        }

        let var_moves = self.sym_addr_in("sVariableDmgMoves", "battle_tv.o");
        let mut i: u32 = 0;
        let mut curr_move_saved = self.get(am.moves(cursor));
        loop {
            if curr_move_saved == self.r16(var_moves + 2 * i) {
                break;
            }
            i += 1;
            if self.r16(var_moves + 2 * i) == TABLE_END {
                break;
            }
        }
        if self.r16(var_moves + 2 * i) != TABLE_END {
            return;
        }

        // dmgByMove: uninitialised in C except where written below; every slot is written before
        // it is read (the cursor's here, the others in the loop).
        let mut dmg_by_move = [0i32; 4];
        dmg_by_move[cursor] = self.get(self.battle_move_damage());
        curr_move_saved = self.get(self.current_move());
        for i in 0..MAX_MON_MOVES as usize {
            let m = self.get(am.moves(i));
            self.set(self.current_move(), m);
            let mut power_override: u16 = 0;
            let cur = self.get(self.current_move());
            if self.should_calculate_damage(cur, &mut dmg_by_move[i], &mut power_override) {
                let side = (self.get_battler_position(target) & BIT_SIDE as u8) as usize;
                let side_status = self.get(self.side_statuses(side));
                let cur = self.get(self.current_move());
                let def = self.battle_mons(target as usize).addr;
                let d = self.calculate_base_damage(am.addr, def, cur as u32, side_status, power_override, 0, attacker, target);
                self.set(self.battle_move_damage(), d);

                let cur = self.get(self.current_move());
                if self.get(self.statuses3(attacker as usize)) & STATUS3_CHARGED_UP != 0 && self.get(self.battle_moves(cur as usize).type_()) as u32 == TYPE_ELECTRIC {
                    self.update(self.battle_move_damage(), |d| d.wrapping_mul(2));
                }
                if self.get(self.protect_structs(attacker as usize).helping_hand()) != 0 {
                    self.update(self.battle_move_damage(), |d| d.wrapping_mul(15) / 10);
                }

                let cur = self.get(self.current_move());
                let move_result_flags = self.type_calc(cur, attacker, target);
                dmg_by_move[i] = self.get(self.battle_move_damage());
                if dmg_by_move[i] == 0 && move_result_flags as u32 & MOVE_RESULT_NO_EFFECT == 0 {
                    dmg_by_move[i] = 1;
                }
            }
        }

        let mut i = 0usize;
        while i < MAX_MON_MOVES as usize {
            if i != cursor && dmg_by_move[i] > dmg_by_move[cursor] {
                let mut best_move_id: usize = if cursor != 0 { 0 } else { 1 };
                i = 0;
                while i < MAX_MON_MOVES as usize {
                    if i != cursor && dmg_by_move[i] > dmg_by_move[best_move_id] {
                        best_move_id = i;
                    }
                    i += 1;
                }
                let tidx = self.get(self.battler_party_indexes(target as usize)) as usize;
                let opponent_species = self.get_mon_data(self.enemy_party(tidx).addr, MON_DATA_SPECIES) as u16;
                let aidx = self.get(self.battler_party_indexes(attacker as usize)) as usize;
                let player_species = self.get_mon_data(self.player_party(aidx).addr, MON_DATA_SPECIES) as u16;
                let better = self.get(am.moves(best_move_id));
                self.try_put_battle_seminar_on_air(opponent_species, player_species, cursor as u8, am.moves(0).addr, better);
                break;
            }
            i += 1;
        }

        self.set(self.battle_move_damage(), dmg_by_move[cursor]);
        self.set(self.current_move(), curr_move_saved);
    }

    /// battle_tv.c's `ShouldCalculateDamage`.
    fn should_calculate_damage(&mut self, move_id: u16, dmg: &mut i32, power_override: &mut u16) -> bool {
        if self.get(self.battle_moves(move_id as usize).power()) == 0 {
            *dmg = 0;
            return false;
        }
        let var_moves = self.sym_addr_in("sVariableDmgMoves", "battle_tv.o");
        let mut i: u32 = 0;
        loop {
            if move_id == self.r16(var_moves + 2 * i) {
                break;
            }
            i += 1;
            if self.r16(var_moves + 2 * i) == TABLE_END {
                break;
            }
        }
        if self.r16(var_moves + 2 * i) != TABLE_END {
            *dmg = 0;
            false
        } else if move_id as u32 == MOVE_PSYWAVE {
            let a = self.get(self.battler_attacker());
            *dmg = self.get(self.battle_mons(a as usize).level()) as i32;
            *dmg /= 2;
            false
        } else if move_id as u32 == MOVE_MAGNITUDE {
            *power_override = 10;
            true
        } else {
            true
        }
    }

    /// tv.c's `TryPutBattleSeminarOnAir`.
    fn try_put_battle_seminar_on_air(&mut self, foe_species: u16, species: u16, move_idx: u8, move_ptr: u32, better_move: u16) {
        let shows = self.sb1() + SB1_TV_SHOWS;
        // FindFirstEmptyRecordMixTVShowSlot
        let mut slot: i8 = -1;
        for i in NUM_NORMAL_TVSHOW_SLOTS..LAST_TVSHOW_IDX {
            if self.r8(shows + TVSHOW_SIZE * i) == TVSHOW_OFF_AIR {
                slot = i as i8;
                break;
            }
        }
        let cur_slot = self.sym_addr_in("sCurTVShowSlot", "tv.o");
        self.w8(cur_slot, slot as u8);
        let slot = self.r8(cur_slot) as i8;
        if slot != -1 && !self.is_record_mix_show_already_spawned(TVSHOW_BATTLE_SEMINAR) {
            let show = shows + TVSHOW_SIZE * slot as u32;
            self.w8(show, TVSHOW_BATTLE_SEMINAR); // kind
            self.w8(show + 1, 0); // active: not until passed via Record Mix
            let name = self.sb2() + SB2_PLAYER_NAME;
            self.string_copy(show + 19, name); // playerName
            self.w16(show + 4, foe_species);
            self.w16(show + 6, species);
            let m = self.r16(move_ptr + 2 * move_idx as u32);
            self.w16(show + 2, m);
            let mut j: u32 = 0;
            for i in 0..MAX_MON_MOVES {
                if i != move_idx as u32 && self.r16(move_ptr + 2 * i) != 0 {
                    let m = self.r16(move_ptr + 2 * i);
                    self.w16(show + 8 + 2 * j, m); // otherMoves
                    j += 1;
                }
            }
            self.w8(show + 16, j as u8); // nOtherMoves
            self.w16(show + 14, better_move);
            // StorePlayerIdInRecordMixShow
            let id = self.r32(self.sb2() + SB2_PLAYER_TRAINER_ID);
            self.w8(show + 30, id as u8);
            self.w8(show + 31, (id >> 8) as u8);
            self.w8(show + 32, id as u8);
            self.w8(show + 33, (id >> 8) as u8);
            self.w8(show + 34, id as u8);
            self.w8(show + 35, (id >> 8) as u8);
            let lang = self.r8(self.sym_addr("gGameLanguage"));
            self.w8(show + 17, lang);
        }
    }

    /// tv.c's `IsRecordMixShowAlreadySpawned(kind, FALSE)`.
    fn is_record_mix_show_already_spawned(&self, kind: u8) -> bool {
        let shows = self.sb1() + SB1_TV_SHOWS;
        let player_id = self.r32(self.sb2() + SB2_PLAYER_TRAINER_ID);
        for i in NUM_NORMAL_TVSHOW_SLOTS..LAST_TVSHOW_IDX {
            let show = shows + TVSHOW_SIZE * i;
            if self.r8(show) == kind && (player_id & 0xFF) as u8 == self.r8(show + 34) && ((player_id >> 8) & 0xFF) as u8 == self.r8(show + 35) {
                return true;
            }
        }
        false
    }
}
