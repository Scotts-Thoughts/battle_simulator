//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `bool8 AddBagItem(u16 itemId, u16 count)` (item.c:238)
    #[allow(unused_variables)]
    pub fn add_bag_item(&mut self, item_id: u16, count: u16) -> bool {
        self.unsupported("AddBagItem is not ported")
    }

    /// `u8 ItemId_GetHoldEffect(u16 itemId)` (item.c:890)
    #[allow(unused_variables)]
    pub fn item_id_get_hold_effect(&mut self, item_id: u16) -> u8 {
        self.unsupported("ItemId_GetHoldEffect is not ported")
    }

    /// `u8 ItemId_GetHoldEffectParam(u16 itemId)` (item.c:895)
    #[allow(unused_variables)]
    pub fn item_id_get_hold_effect_param(&mut self, item_id: u16) -> u8 {
        self.unsupported("ItemId_GetHoldEffectParam is not ported")
    }

    /// `bool32 IsNationalPokedexEnabled(void)` (event_data.c:74)
    #[allow(unused_variables)]
    pub fn is_national_pokedex_enabled(&mut self) -> bool {
        self.unsupported("IsNationalPokedexEnabled is not ported")
    }

    /// `u16 VarGet(u16 id)` (event_data.c:174)
    #[allow(unused_variables)]
    pub fn var_get(&mut self, id: u16) -> u16 {
        self.unsupported("VarGet is not ported")
    }

    /// `bool8 VarSet(u16 id, u16 value)` (event_data.c:182)
    #[allow(unused_variables)]
    pub fn var_set(&mut self, id: u16, value: u16) -> bool {
        self.unsupported("VarSet is not ported")
    }

    /// `u8 FlagClear(u16 id)` (event_data.c:214)
    #[allow(unused_variables)]
    pub fn flag_clear(&mut self, id: u16) -> u8 {
        self.unsupported("FlagClear is not ported")
    }

    /// `bool8 FlagGet(u16 id)` (event_data.c:222)
    #[allow(unused_variables)]
    pub fn flag_get(&mut self, id: u16) -> bool {
        self.unsupported("FlagGet is not ported")
    }

    /// `bool32 IsEnigmaBerryValid(void)` (berry.c:969)
    #[allow(unused_variables)]
    pub fn is_enigma_berry_valid(&mut self) -> bool {
        self.unsupported("IsEnigmaBerryValid is not ported")
    }

    /// `u8 ItemIdToBerryType(u16 item)` (berry.c:1180)
    #[allow(unused_variables)]
    pub fn item_id_to_berry_type(&mut self, item: u16) -> u8 {
        self.unsupported("ItemIdToBerryType is not ported")
    }

    /// `u8 DisplayCaughtMonDexPage(u16 dexNum, u32 otId, u32 personality)` (pokedex.c:3938)
    #[allow(unused_variables)]
    pub fn display_caught_mon_dex_page(&mut self, dex_num: u16, ot_id: u32, personality: u32) -> u8 {
        self.unsupported("DisplayCaughtMonDexPage is not ported")
    }

    /// `u16 GetPokedexHeightWeight(u16 dexNum, u8 data)` (pokedex.c:4244)
    #[allow(unused_variables)]
    pub fn get_pokedex_height_weight(&mut self, dex_num: u16, data: u8) -> u16 {
        self.unsupported("GetPokedexHeightWeight is not ported")
    }

    /// `s8 GetSetPokedexFlag(u16 nationalDexNo, u8 caseID)` (pokedex.c:4257)
    #[allow(unused_variables)]
    pub fn get_set_pokedex_flag(&mut self, national_dex_no: u16, case_id: u8) -> i8 {
        self.unsupported("GetSetPokedexFlag is not ported")
    }

    /// `void IncrementGameStat(u8 index)` (overworld.c:433)
    #[allow(unused_variables)]
    pub fn increment_game_stat(&mut self, index: u8) {
        self.unsupported("IncrementGameStat is not ported")
    }

    /// `u8 GetCurrentMapType(void)` (overworld.c:1346)
    #[allow(unused_variables)]
    pub fn get_current_map_type(&mut self) -> u8 {
        self.unsupported("GetCurrentMapType is not ported")
    }

    /// `u8 GetCurrentRegionMapSectionId(void)` (overworld.c:1393)
    #[allow(unused_variables)]
    pub fn get_current_region_map_section_id(&mut self) -> u8 {
        self.unsupported("GetCurrentRegionMapSectionId is not ported")
    }

    /// `void BattleTv_SetDataBasedOnString(u16 stringId)` (battle_tv.c:541)
    #[allow(unused_variables)]
    pub fn battle_tv_set_data_based_on_string(&mut self, string_id: u16) {
        self.unsupported("BattleTv_SetDataBasedOnString is not ported")
    }

    /// `void BattleTv_SetDataBasedOnMove(u16 move, u16 weatherFlags, struct DisableStruct *disableStructPtr)` (battle_tv.c:971)
    #[allow(unused_variables)]
    pub fn battle_tv_set_data_based_on_move(&mut self, move_: u16, weather_flags: u16, disable_struct_ptr: u32 /* struct DisableStruct *disableStructPtr (an address) */) {
        self.unsupported("BattleTv_SetDataBasedOnMove is not ported")
    }

    /// `void BattleTv_SetDataBasedOnAnimation(u8 animationId)` (battle_tv.c:1019)
    #[allow(unused_variables)]
    pub fn battle_tv_set_data_based_on_animation(&mut self, animation_id: u8) {
        self.unsupported("BattleTv_SetDataBasedOnAnimation is not ported")
    }

    /// `void TryPutLinkBattleTvShowOnAir(void)` (battle_tv.c:1050)
    #[allow(unused_variables)]
    pub fn try_put_link_battle_tv_show_on_air(&mut self) {
        self.unsupported("TryPutLinkBattleTvShowOnAir is not ported")
    }

    /// `void BattleTv_ClearExplosionFaintCause(void)` (battle_tv.c:1548)
    #[allow(unused_variables)]
    pub fn battle_tv_clear_explosion_faint_cause(&mut self) {
        self.unsupported("BattleTv_ClearExplosionFaintCause is not ported")
    }

    /// `u8 BattleSetup_GetTerrainId(void)` (battle_setup.c:657)
    #[allow(unused_variables)]
    pub fn battle_setup_get_terrain_id(&mut self) -> u8 {
        self.unsupported("BattleSetup_GetTerrainId is not ported")
    }

    /// `void AllocateBattleSpritesData(void)` (battle_gfx_sfx_util.c:87)
    #[allow(unused_variables)]
    pub fn allocate_battle_sprites_data(&mut self) {
        self.unsupported("AllocateBattleSpritesData is not ported")
    }

    /// `void FreeBattleSpritesData(void)` (battle_gfx_sfx_util.c:96)
    #[allow(unused_variables)]
    pub fn free_battle_sprites_data(&mut self) {
        self.unsupported("FreeBattleSpritesData is not ported")
    }

    /// `u16 ChooseMoveAndTargetInBattlePalace(void)` (battle_gfx_sfx_util.c:109)
    #[allow(unused_variables)]
    pub fn choose_move_and_target_in_battle_palace(&mut self) -> u16 {
        self.unsupported("ChooseMoveAndTargetInBattlePalace is not ported")
    }

    /// `void InitAndLaunchChosenStatusAnimation(bool8 isStatus2, u32 status)` (battle_gfx_sfx_util.c:421)
    #[allow(unused_variables)]
    pub fn init_and_launch_chosen_status_animation(&mut self, is_status2: bool, status: u32) {
        self.unsupported("InitAndLaunchChosenStatusAnimation is not ported")
    }

    /// `bool8 TryHandleLaunchBattleTableAnimation(u8 activeBattler, u8 atkBattler, u8 defBattler, u8 tableId, u16 argument)` (battle_gfx_sfx_util.c:458)
    #[allow(unused_variables)]
    pub fn try_handle_launch_battle_table_animation(&mut self, active_battler: u8, atk_battler: u8, def_battler: u8, table_id: u8, argument: u16) -> bool {
        self.unsupported("TryHandleLaunchBattleTableAnimation is not ported")
    }

    /// `void InitAndLaunchSpecialAnimation(u8 activeBattler, u8 atkBattler, u8 defBattler, u8 tableId)` (battle_gfx_sfx_util.c:523)
    #[allow(unused_variables)]
    pub fn init_and_launch_special_animation(&mut self, active_battler: u8, atk_battler: u8, def_battler: u8, table_id: u8) {
        self.unsupported("InitAndLaunchSpecialAnimation is not ported")
    }

    /// `bool8 IsMoveWithoutAnimation(u16 moveId, u8 animationTurn)` (battle_gfx_sfx_util.c:548)
    #[allow(unused_variables)]
    pub fn is_move_without_animation(&mut self, move_id: u16, animation_turn: u8) -> bool {
        self.unsupported("IsMoveWithoutAnimation is not ported")
    }

    /// `bool8 IsBattleSEPlaying(u8 battlerId)` (battle_gfx_sfx_util.c:554)
    #[allow(unused_variables)]
    pub fn is_battle_se_playing(&mut self, battler_id: u8) -> bool {
        self.unsupported("IsBattleSEPlaying is not ported")
    }

    /// `void BattleLoadOpponentMonSpriteGfx(struct Pokemon *mon, u8 battlerId)` (battle_gfx_sfx_util.c:577)
    #[allow(unused_variables)]
    pub fn battle_load_opponent_mon_sprite_gfx(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battler_id: u8) {
        self.unsupported("BattleLoadOpponentMonSpriteGfx is not ported")
    }

    /// `void BattleLoadPlayerMonSpriteGfx(struct Pokemon *mon, u8 battlerId)` (battle_gfx_sfx_util.c:630)
    #[allow(unused_variables)]
    pub fn battle_load_player_mon_sprite_gfx(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battler_id: u8) {
        self.unsupported("BattleLoadPlayerMonSpriteGfx is not ported")
    }

    /// `void BattleGfxSfxDummy2(u16 species)` (battle_gfx_sfx_util.c:697)
    #[allow(unused_variables)]
    pub fn battle_gfx_sfx_dummy2(&mut self, species: u16) {
        self.unsupported("BattleGfxSfxDummy2 is not ported")
    }

    /// `void DecompressTrainerFrontPic(u16 frontPicId, u8 battlerId)` (battle_gfx_sfx_util.c:701)
    #[allow(unused_variables)]
    pub fn decompress_trainer_front_pic(&mut self, front_pic_id: u16, battler_id: u8) {
        self.unsupported("DecompressTrainerFrontPic is not ported")
    }

    /// `void DecompressTrainerBackPic(u16 backPicId, u8 battlerId)` (battle_gfx_sfx_util.c:710)
    #[allow(unused_variables)]
    pub fn decompress_trainer_back_pic(&mut self, back_pic_id: u16, battler_id: u8) {
        self.unsupported("DecompressTrainerBackPic is not ported")
    }

    /// `void BattleGfxSfxDummy3(u8 gender)` (battle_gfx_sfx_util.c:720)
    #[allow(unused_variables)]
    pub fn battle_gfx_sfx_dummy3(&mut self, gender: u8) {
        self.unsupported("BattleGfxSfxDummy3 is not ported")
    }

    /// `void FreeTrainerFrontPicPalette(u16 frontPicId)` (battle_gfx_sfx_util.c:724)
    #[allow(unused_variables)]
    pub fn free_trainer_front_pic_palette(&mut self, front_pic_id: u16) {
        self.unsupported("FreeTrainerFrontPicPalette is not ported")
    }

    /// `void LoadBattleBarGfx(u8 unused)` (battle_gfx_sfx_util.c:810)
    #[allow(unused_variables)]
    pub fn load_battle_bar_gfx(&mut self, unused: u8) {
        self.unsupported("LoadBattleBarGfx is not ported")
    }

    /// `bool8 BattleInitAllSprites(u8 *state1, u8 *battlerId)` (battle_gfx_sfx_util.c:815)
    #[allow(unused_variables)]
    pub fn battle_init_all_sprites(&mut self, state1: u32 /* u8 *state1 (an address) */, battler_id: u32 /* u8 *battlerId (an address) */) -> bool {
        self.unsupported("BattleInitAllSprites is not ported")
    }

    /// `void CopyAllBattleSpritesInvisibilities(void)` (battle_gfx_sfx_util.c:906)
    #[allow(unused_variables)]
    pub fn copy_all_battle_sprites_invisibilities(&mut self) {
        self.unsupported("CopyAllBattleSpritesInvisibilities is not ported")
    }

    /// `void CopyBattleSpriteInvisibility(u8 battlerId)` (battle_gfx_sfx_util.c:914)
    #[allow(unused_variables)]
    pub fn copy_battle_sprite_invisibility(&mut self, battler_id: u8) {
        self.unsupported("CopyBattleSpriteInvisibility is not ported")
    }

    /// `void TrySetBehindSubstituteSpriteBit(u8 battlerId, u16 move)` (battle_gfx_sfx_util.c:1067)
    #[allow(unused_variables)]
    pub fn try_set_behind_substitute_sprite_bit(&mut self, battler_id: u8, move_: u16) {
        self.unsupported("TrySetBehindSubstituteSpriteBit is not ported")
    }

    /// `void HandleLowHpMusicChange(struct Pokemon *mon, u8 battlerId)` (battle_gfx_sfx_util.c:1078)
    #[allow(unused_variables)]
    pub fn handle_low_hp_music_change(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battler_id: u8) {
        self.unsupported("HandleLowHpMusicChange is not ported")
    }

    /// `void BattleStopLowHpSound(void)` (battle_gfx_sfx_util.c:1108)
    #[allow(unused_variables)]
    pub fn battle_stop_low_hp_sound(&mut self) {
        self.unsupported("BattleStopLowHpSound is not ported")
    }

    /// `void SetBattlerSpriteAffineMode(u8 affineMode)` (battle_gfx_sfx_util.c:1143)
    #[allow(unused_variables)]
    pub fn set_battler_sprite_affine_mode(&mut self, affine_mode: u8) {
        self.unsupported("SetBattlerSpriteAffineMode is not ported")
    }

    /// `void SetBattlerShadowSpriteCallback(u8 battlerId, u16 species)` (battle_gfx_sfx_util.c:1223)
    #[allow(unused_variables)]
    pub fn set_battler_shadow_sprite_callback(&mut self, battler_id: u8, species: u16) {
        self.unsupported("SetBattlerShadowSpriteCallback is not ported")
    }

    /// `void HideBattlerShadowSprite(u8 battlerId)` (battle_gfx_sfx_util.c:1238)
    #[allow(unused_variables)]
    pub fn hide_battler_shadow_sprite(&mut self, battler_id: u8) {
        self.unsupported("HideBattlerShadowSprite is not ported")
    }

    /// `void FillAroundBattleWindows(void)` (battle_gfx_sfx_util.c:1244)
    #[allow(unused_variables)]
    pub fn fill_around_battle_windows(&mut self) {
        self.unsupported("FillAroundBattleWindows is not ported")
    }

    /// `void ClearTemporarySpeciesSpriteData(u8 battlerId, bool8 dontClearSubstitute)` (battle_gfx_sfx_util.c:1267)
    #[allow(unused_variables)]
    pub fn clear_temporary_species_sprite_data(&mut self, battler_id: u8, dont_clear_substitute: bool) {
        self.unsupported("ClearTemporarySpeciesSpriteData is not ported")
    }

    /// `void AllocateMonSpritesGfx(void)` (battle_gfx_sfx_util.c:1275)
    #[allow(unused_variables)]
    pub fn allocate_mon_sprites_gfx(&mut self) {
        self.unsupported("AllocateMonSpritesGfx is not ported")
    }

    /// `void FreeMonSpritesGfx(void)` (battle_gfx_sfx_util.c:1300)
    #[allow(unused_variables)]
    pub fn free_mon_sprites_gfx(&mut self) {
        self.unsupported("FreeMonSpritesGfx is not ported")
    }

    /// `void SetBattleBarStruct(u8 battlerId, u8 healthboxSpriteId, s32 maxVal, s32 oldVal, s32 receivedValue)` (battle_interface.c:1015)
    #[allow(unused_variables)]
    pub fn set_battle_bar_struct(&mut self, battler_id: u8, healthbox_sprite_id: u8, max_val: i32, old_val: i32, received_value: i32) {
        self.unsupported("SetBattleBarStruct is not ported")
    }

    /// `void SetHealthboxSpriteInvisible(u8 healthboxSpriteId)` (battle_interface.c:1024)
    #[allow(unused_variables)]
    pub fn set_healthbox_sprite_invisible(&mut self, healthbox_sprite_id: u8) {
        self.unsupported("SetHealthboxSpriteInvisible is not ported")
    }

    /// `void SetHealthboxSpriteVisible(u8 healthboxSpriteId)` (battle_interface.c:1031)
    #[allow(unused_variables)]
    pub fn set_healthbox_sprite_visible(&mut self, healthbox_sprite_id: u8) {
        self.unsupported("SetHealthboxSpriteVisible is not ported")
    }

    /// `void UpdateHpTextInHealthbox(u8 healthboxSpriteId, s16 value, u8 maxOrCurrent)` (battle_interface.c:1139)
    #[allow(unused_variables)]
    pub fn update_hp_text_in_healthbox(&mut self, healthbox_sprite_id: u8, value: i16, max_or_current: u8) {
        self.unsupported("UpdateHpTextInHealthbox is not ported")
    }

    /// `void SwapHpBarsWithHpText(void)` (battle_interface.c:1376)
    #[allow(unused_variables)]
    pub fn swap_hp_bars_with_hp_text(&mut self) {
        self.unsupported("SwapHpBarsWithHpText is not ported")
    }

    /// `u8 CreatePartyStatusSummarySprites(u8 battlerId, struct HpAndStatus *partyInfo, bool8 skipPlayer, bool8 isBattleStart)` (battle_interface.c:1450)
    #[allow(unused_variables)]
    pub fn create_party_status_summary_sprites(&mut self, battler_id: u8, party_info: u32 /* struct HpAndStatus *partyInfo (an address) */, skip_player: bool, is_battle_start: bool) -> u8 {
        self.unsupported("CreatePartyStatusSummarySprites is not ported")
    }

    /// `void UpdateHealthboxAttribute(u8 healthboxSpriteId, struct Pokemon *mon, u8 elementId)` (battle_interface.c:2163)
    #[allow(unused_variables)]
    pub fn update_healthbox_attribute(&mut self, healthbox_sprite_id: u8, mon: u32 /* struct Pokemon *mon (an address) */, element_id: u8) {
        self.unsupported("UpdateHealthboxAttribute is not ported")
    }

    /// `s32 MoveBattleBar(u8 battlerId, u8 healthboxSpriteId, u8 whichBar, u8 unused)` (battle_interface.c:2238)
    #[allow(unused_variables)]
    pub fn move_battle_bar(&mut self, battler_id: u8, healthbox_sprite_id: u8, which_bar: u8, unused: u8) -> i32 {
        self.unsupported("MoveBattleBar is not ported")
    }

    /// `u8 GetScaledHPFraction(s16 hp, s16 maxhp, u8 scale)` (battle_interface.c:2517)
    #[allow(unused_variables)]
    pub fn get_scaled_hp_fraction(&mut self, hp: i16, maxhp: i16, scale: u8) -> u8 {
        self.unsupported("GetScaledHPFraction is not ported")
    }

    /// `void RecordedBattle_Init(u8 mode)` (recorded_battle.c:104)
    #[allow(unused_variables)]
    pub fn recorded_battle_init(&mut self, mode: u8) {
        self.unsupported("RecordedBattle_Init is not ported")
    }

    /// `void RecordedBattle_SetTrainerInfo(void)` (recorded_battle.c:127)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_trainer_info(&mut self) {
        self.unsupported("RecordedBattle_SetTrainerInfo is not ported")
    }

    /// `void RecordedBattle_SetBattlerAction(u8 battlerId, u8 action)` (recorded_battle.c:189)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_battler_action(&mut self, battler_id: u8, action: u8) {
        self.unsupported("RecordedBattle_SetBattlerAction is not ported")
    }

    /// `void RecordedBattle_ClearBattlerAction(u8 battlerId, u8 bytesToClear)` (recorded_battle.c:195)
    #[allow(unused_variables)]
    pub fn recorded_battle_clear_battler_action(&mut self, battler_id: u8, bytes_to_clear: u8) {
        self.unsupported("RecordedBattle_ClearBattlerAction is not ported")
    }

    /// `u8 RecordedBattle_BufferNewBattlerData(u8 *dst)` (recorded_battle.c:230)
    #[allow(unused_variables)]
    pub fn recorded_battle_buffer_new_battler_data(&mut self, dst: u32 /* u8 *dst (an address) */) -> u8 {
        self.unsupported("RecordedBattle_BufferNewBattlerData is not ported")
    }

    /// `void RecordedBattle_RecordAllBattlerData(u8 *src)` (recorded_battle.c:252)
    #[allow(unused_variables)]
    pub fn recorded_battle_record_all_battler_data(&mut self, src: u32 /* u8 *src (an address) */) {
        self.unsupported("RecordedBattle_RecordAllBattlerData is not ported")
    }

    /// `bool32 MoveRecordedBattleToSaveData(void)` (recorded_battle.c:319)
    #[allow(unused_variables)]
    pub fn move_recorded_battle_to_save_data(&mut self) -> bool {
        self.unsupported("MoveRecordedBattleToSaveData is not ported")
    }

    /// `void RecordedBattle_SaveParties(void)` (recorded_battle.c:625)
    #[allow(unused_variables)]
    pub fn recorded_battle_save_parties(&mut self) {
        self.unsupported("RecordedBattle_SaveParties is not ported")
    }

    /// `void RecordedBattle_ClearFrontierPassFlag(void)` (recorded_battle.c:663)
    #[allow(unused_variables)]
    pub fn recorded_battle_clear_frontier_pass_flag(&mut self) {
        self.unsupported("RecordedBattle_ClearFrontierPassFlag is not ported")
    }

    /// `void RecordedBattle_SetFrontierPassFlagFromHword(u16 flags)` (recorded_battle.c:669)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_frontier_pass_flag_from_hword(&mut self, flags: u16) {
        self.unsupported("RecordedBattle_SetFrontierPassFlagFromHword is not ported")
    }

    /// `u8 RecordedBattle_GetFrontierPassFlag(void)` (recorded_battle.c:674)
    #[allow(unused_variables)]
    pub fn recorded_battle_get_frontier_pass_flag(&mut self) -> u8 {
        self.unsupported("RecordedBattle_GetFrontierPassFlag is not ported")
    }

    /// `u8 GetBattleSceneInRecordedBattle(void)` (recorded_battle.c:679)
    #[allow(unused_variables)]
    pub fn get_battle_scene_in_recorded_battle(&mut self) -> u8 {
        self.unsupported("GetBattleSceneInRecordedBattle is not ported")
    }

    /// `void RecordedBattle_CopyBattlerMoves(void)` (recorded_battle.c:689)
    #[allow(unused_variables)]
    pub fn recorded_battle_copy_battler_moves(&mut self) {
        self.unsupported("RecordedBattle_CopyBattlerMoves is not ported")
    }

    /// `void RecordedBattle_CheckMovesetChanges(u8 mode)` (recorded_battle.c:708)
    #[allow(unused_variables)]
    pub fn recorded_battle_check_moveset_changes(&mut self, mode: u8) {
        self.unsupported("RecordedBattle_CheckMovesetChanges is not ported")
    }

    /// `u32 GetAiScriptsInRecordedBattle(void)` (recorded_battle.c:812)
    #[allow(unused_variables)]
    pub fn get_ai_scripts_in_recorded_battle(&mut self) -> u32 {
        self.unsupported("GetAiScriptsInRecordedBattle is not ported")
    }

    /// `void RecordedBattle_SetPlaybackFinished(void)` (recorded_battle.c:818)
    #[allow(unused_variables)]
    pub fn recorded_battle_set_playback_finished(&mut self) {
        self.unsupported("RecordedBattle_SetPlaybackFinished is not ported")
    }

    /// `bool8 RecordedBattle_CanStopPlayback(void)` (recorded_battle.c:823)
    #[allow(unused_variables)]
    pub fn recorded_battle_can_stop_playback(&mut self) -> bool {
        self.unsupported("RecordedBattle_CanStopPlayback is not ported")
    }

    /// `bool8 IsMultiBattle(void)` (party_menu.c:1206)
    #[allow(unused_variables)]
    pub fn is_multi_battle(&mut self) -> bool {
        self.unsupported("IsMultiBattle is not ported")
    }

    /// `u8 *GetMonNickname(struct Pokemon *mon, u8 *dest)` (party_menu.c:1698) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn get_mon_nickname(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, dest: u32 /* u8 *dest (an address) */) -> u32 {
        self.unsupported("GetMonNickname is not ported")
    }

    /// `void OpenPartyMenuInBattle(u8 partyAction)` (party_menu.c:5798)
    #[allow(unused_variables)]
    pub fn open_party_menu_in_battle(&mut self, party_action: u8) {
        self.unsupported("OpenPartyMenuInBattle is not ported")
    }

    /// `void BufferBattlePartyCurrentOrderBySide(u8 battlerId, u8 flankId)` (party_menu.c:5942)
    #[allow(unused_variables)]
    pub fn buffer_battle_party_current_order_by_side(&mut self, battler_id: u8, flank_id: u8) {
        self.unsupported("BufferBattlePartyCurrentOrderBySide is not ported")
    }

    /// `void SwitchPartyOrderLinkMulti(u8 battlerId, u8 slot, u8 slot2)` (party_menu.c:6014)
    #[allow(unused_variables)]
    pub fn switch_party_order_link_multi(&mut self, battler_id: u8, slot: u8, slot2: u8) {
        self.unsupported("SwitchPartyOrderLinkMulti is not ported")
    }

    /// `void SwitchPartyMonSlots(u8 slot, u8 slot2)` (party_menu.c:6075)
    #[allow(unused_variables)]
    pub fn switch_party_mon_slots(&mut self, slot: u8, slot2: u8) {
        self.unsupported("SwitchPartyMonSlots is not ported")
    }

    /// `u8 GetPartyIdFromBattlePartyId(u8 battlePartyId)` (party_menu.c:6082)
    #[allow(unused_variables)]
    pub fn get_party_id_from_battle_party_id(&mut self, battle_party_id: u8) -> u8 {
        self.unsupported("GetPartyIdFromBattlePartyId is not ported")
    }

    /// `void ShowPartyMenuToShowcaseMultiBattleParty(void)` (party_menu.c:6148)
    #[allow(unused_variables)]
    pub fn show_party_menu_to_showcase_multi_battle_party(&mut self) {
        self.unsupported("ShowPartyMenuToShowcaseMultiBattleParty is not ported")
    }

    /// `u8 CreateInvisibleSpriteWithCallback(void (*callback)(struct Sprite *))` (util.c:119)
    #[allow(unused_variables)]
    pub fn create_invisible_sprite_with_callback(&mut self, callback: u32 /* void (*callback)(struct Sprite *) */) -> u8 {
        self.unsupported("CreateInvisibleSpriteWithCallback is not ported")
    }

    /// `int CountTrailingZeroBits(u32 value)` (util.c:208)
    #[allow(unused_variables)]
    pub fn count_trailing_zero_bits(&mut self, value: u32) -> i32 {
        self.unsupported("CountTrailingZeroBits is not ported")
    }

    /// `u8 *StringCopy_Nickname(u8 *dest, const u8 *src)` (string_util.c:28) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn string_copy_nickname(&mut self, dest: u32 /* u8 *dest (an address) */, src: u32 /* u8 *src (an address) */) -> u32 {
        self.unsupported("StringCopy_Nickname is not ported")
    }

    /// `u8 *StringCopy(u8 *dest, const u8 *src)` (string_util.c:75) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn string_copy(&mut self, dest: u32 /* u8 *dest (an address) */, src: u32 /* u8 *src (an address) */) -> u32 {
        self.unsupported("StringCopy is not ported")
    }

    /// `u16 StringLength(const u8 *str)` (string_util.c:114)
    #[allow(unused_variables)]
    pub fn string_length(&mut self, str: u32 /* u8 *str (an address) */) -> u16 {
        self.unsupported("StringLength is not ported")
    }

    /// `s32 StringCompare(const u8 *str1, const u8 *str2)` (string_util.c:124)
    #[allow(unused_variables)]
    pub fn string_compare(&mut self, str1: u32 /* u8 *str1 (an address) */, str2: u32 /* u8 *str2 (an address) */) -> i32 {
        self.unsupported("StringCompare is not ported")
    }

    /// `u8 *ConvertIntToDecimalStringN(u8 *dest, s32 value, enum StringConvertMode mode, u8 n)` (string_util.c:163) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn convert_int_to_decimal_string_n(&mut self, dest: u32 /* u8 *dest (an address) */, value: i32, mode: u32, n: u8) -> u32 {
        self.unsupported("ConvertIntToDecimalStringN is not ported")
    }

    /// `u8 *StringFill(u8 *dest, u8 c, u16 n)` (string_util.c:527) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn string_fill(&mut self, dest: u32 /* u8 *dest (an address) */, c: u8, n: u16) -> u32 {
        self.unsupported("StringFill is not ported")
    }

    /// `u8 *WriteColorChangeControlCode(u8 *dest, u32 colorType, u8 color)` (string_util.c:602) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn write_color_change_control_code(&mut self, dest: u32 /* u8 *dest (an address) */, color_type: u32, color: u8) -> u32 {
        self.unsupported("WriteColorChangeControlCode is not ported")
    }

    /// `s32 StringCompareWithoutExtCtrlCodes(const u8 *str1, const u8 *str2)` (string_util.c:705)
    #[allow(unused_variables)]
    pub fn string_compare_without_ext_ctrl_codes(&mut self, str1: u32 /* u8 *str1 (an address) */, str2: u32 /* u8 *str2 (an address) */) -> i32 {
        self.unsupported("StringCompareWithoutExtCtrlCodes is not ported")
    }

    /// `void StripExtCtrlCodes(u8 *str)` (string_util.c:764)
    #[allow(unused_variables)]
    pub fn strip_ext_ctrl_codes(&mut self, str: u32 /* u8 *str (an address) */) {
        self.unsupported("StripExtCtrlCodes is not ported")
    }

    /// `void BufferStringBattle(u16 stringID)` (battle_message.c:1965)
    #[allow(unused_variables)]
    pub fn buffer_string_battle(&mut self, string_id: u16) {
        self.unsupported("BufferStringBattle is not ported")
    }

    /// `u32 BattleStringExpandPlaceholdersToDisplayedString(const u8 *src)` (battle_message.c:2257)
    #[allow(unused_variables)]
    pub fn battle_string_expand_placeholders_to_displayed_string(&mut self, src: u32 /* u8 *src (an address) */) -> u32 {
        self.unsupported("BattleStringExpandPlaceholdersToDisplayedString is not ported")
    }

    /// `u32 BattleStringExpandPlaceholders(const u8 *src, u8 *dst)` (battle_message.c:2318)
    #[allow(unused_variables)]
    pub fn battle_string_expand_placeholders(&mut self, src: u32 /* u8 *src (an address) */, dst: u32 /* u8 *dst (an address) */) -> u32 {
        self.unsupported("BattleStringExpandPlaceholders is not ported")
    }

    /// `void BattlePutTextOnWindow(const u8 *text, u8 windowId)` (battle_message.c:2958)
    #[allow(unused_variables)]
    pub fn battle_put_text_on_window(&mut self, text: u32 /* u8 *text (an address) */, window_id: u8) {
        self.unsupported("BattlePutTextOnWindow is not ported")
    }

    /// `void SetPpNumbersPaletteInMoveSelection(void)` (battle_message.c:3033)
    #[allow(unused_variables)]
    pub fn set_pp_numbers_palette_in_move_selection(&mut self) {
        self.unsupported("SetPpNumbersPaletteInMoveSelection is not ported")
    }

    /// `u8 GetFrontierTrainerFrontSpriteId(u16 trainerId)` (battle_tower.c:1404)
    #[allow(unused_variables)]
    pub fn get_frontier_trainer_front_sprite_id(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetFrontierTrainerFrontSpriteId is not ported")
    }

    /// `u8 GetFrontierOpponentClass(u16 trainerId)` (battle_tower.c:1436)
    #[allow(unused_variables)]
    pub fn get_frontier_opponent_class(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetFrontierOpponentClass is not ported")
    }

    /// `void GetFrontierTrainerName(u8 *dst, u16 trainerId)` (battle_tower.c:1514)
    #[allow(unused_variables)]
    pub fn get_frontier_trainer_name(&mut self, dst: u32 /* u8 *dst (an address) */, trainer_id: u16) {
        self.unsupported("GetFrontierTrainerName is not ported")
    }

    /// `u8 GetEreaderTrainerFrontSpriteId(void)` (battle_tower.c:2863)
    #[allow(unused_variables)]
    pub fn get_ereader_trainer_front_sprite_id(&mut self) -> u8 {
        self.unsupported("GetEreaderTrainerFrontSpriteId is not ported")
    }

    /// `void GetBattleTowerTrainerLanguage(u8 *dst, u16 trainerId)` (battle_tower.c:3207)
    #[allow(unused_variables)]
    pub fn get_battle_tower_trainer_language(&mut self, dst: u32 /* u8 *dst (an address) */, trainer_id: u16) {
        self.unsupported("GetBattleTowerTrainerLanguage is not ported")
    }

    /// `u8 GetFrontierEnemyMonLevel(u8 lvlMode)` (battle_tower.c:3247)
    #[allow(unused_variables)]
    pub fn get_frontier_enemy_mon_level(&mut self, lvl_mode: u8) -> u8 {
        self.unsupported("GetFrontierEnemyMonLevel is not ported")
    }

    /// `void TrySetLinkBattleTowerEnemyPartyLevel(void)` (battle_tower.c:3531)
    #[allow(unused_variables)]
    pub fn try_set_link_battle_tower_enemy_party_level(&mut self) {
        self.unsupported("TrySetLinkBattleTowerEnemyPartyLevel is not ported")
    }

    /// `void ClearBattleAnimationVars(void)` (battle_anim.c:170)
    #[allow(unused_variables)]
    pub fn clear_battle_animation_vars(&mut self) {
        self.unsupported("ClearBattleAnimationVars is not ported")
    }

    /// `void DoMoveAnim(u16 move)` (battle_anim.c:201)
    #[allow(unused_variables)]
    pub fn do_move_anim(&mut self, move_: u16) {
        self.unsupported("DoMoveAnim is not ported")
    }

    /// `u8 GetTrainerHillTrainerFrontSpriteId(u16 trainerId)` (trainer_hill.c:312)
    #[allow(unused_variables)]
    pub fn get_trainer_hill_trainer_front_sprite_id(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetTrainerHillTrainerFrontSpriteId is not ported")
    }

    /// `void InitTrainerHillBattleStruct(void)` (trainer_hill.c:324)
    #[allow(unused_variables)]
    pub fn init_trainer_hill_battle_struct(&mut self) {
        self.unsupported("InitTrainerHillBattleStruct is not ported")
    }

    /// `void FreeTrainerHillBattleStruct(void)` (trainer_hill.c:342)
    #[allow(unused_variables)]
    pub fn free_trainer_hill_battle_struct(&mut self) {
        self.unsupported("FreeTrainerHillBattleStruct is not ported")
    }

    /// `bool8 InTrainerHillChallenge(void)` (trainer_hill.c:554)
    #[allow(unused_variables)]
    pub fn in_trainer_hill_challenge(&mut self) -> bool {
        self.unsupported("InTrainerHillChallenge is not ported")
    }

    /// `u8 GetTrainerEncounterMusicIdInTrainerHill(u16 trainerId)` (trainer_hill.c:905)
    #[allow(unused_variables)]
    pub fn get_trainer_encounter_music_id_in_trainer_hill(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetTrainerEncounterMusicIdInTrainerHill is not ported")
    }

    /// `u8 GetFrontierBrainTrainerPicIndex(void)` (frontier_util.c:2443)
    #[allow(unused_variables)]
    pub fn get_frontier_brain_trainer_pic_index(&mut self) -> u8 {
        self.unsupported("GetFrontierBrainTrainerPicIndex is not ported")
    }

    /// `u8 GetPyramidRunMultiplier(void)` (battle_pyramid.c:1416)
    #[allow(unused_variables)]
    pub fn get_pyramid_run_multiplier(&mut self) -> u8 {
        self.unsupported("GetPyramidRunMultiplier is not ported")
    }

    /// `u8 InBattlePyramid(void)` (battle_pyramid.c:1422)
    #[allow(unused_variables)]
    pub fn in_battle_pyramid(&mut self) -> u8 {
        self.unsupported("InBattlePyramid is not ported")
    }

    /// `u8 GetTrainerEncounterMusicIdInBattlePyramid(u16 trainerId)` (battle_pyramid.c:1470)
    #[allow(unused_variables)]
    pub fn get_trainer_encounter_music_id_in_battle_pyramid(&mut self, trainer_id: u16) -> u8 {
        self.unsupported("GetTrainerEncounterMusicIdInBattlePyramid is not ported")
    }

    /// `u16 GetBattlePyramidPickupItemId(void)` (battle_pyramid.c:1958)
    #[allow(unused_variables)]
    pub fn get_battle_pyramid_pickup_item_id(&mut self) -> u16 {
        self.unsupported("GetBattlePyramidPickupItemId is not ported")
    }

    /// `u8 BattleArena_ShowJudgmentWindow(u8 *state)` (battle_arena.c:383)
    #[allow(unused_variables)]
    pub fn battle_arena_show_judgment_window(&mut self, state: u32 /* u8 *state (an address) */) -> u8 {
        self.unsupported("BattleArena_ShowJudgmentWindow is not ported")
    }

    /// `void BattleArena_InitPoints(void)` (battle_arena.c:569)
    #[allow(unused_variables)]
    pub fn battle_arena_init_points(&mut self) {
        self.unsupported("BattleArena_InitPoints is not ported")
    }

    /// `void BattleArena_AddMindPoints(u8 battler)` (battle_arena.c:583)
    #[allow(unused_variables)]
    pub fn battle_arena_add_mind_points(&mut self, battler: u8) {
        self.unsupported("BattleArena_AddMindPoints is not ported")
    }

    /// `void BattleArena_AddSkillPoints(u8 battler)` (battle_arena.c:588)
    #[allow(unused_variables)]
    pub fn battle_arena_add_skill_points(&mut self, battler: u8) {
        self.unsupported("BattleArena_AddSkillPoints is not ported")
    }

    /// `void BattleArena_DeductSkillPoints(u8 battler, u16 stringId)` (battle_arena.c:624)
    #[allow(unused_variables)]
    pub fn battle_arena_deduct_skill_points(&mut self, battler: u8, string_id: u16) {
        self.unsupported("BattleArena_DeductSkillPoints is not ported")
    }

    /// `void DrawArenaRefereeTextBox(void)` (battle_arena.c:773)
    #[allow(unused_variables)]
    pub fn draw_arena_referee_text_box(&mut self) {
        self.unsupported("DrawArenaRefereeTextBox is not ported")
    }

    /// `void EraseArenaRefereeTextBox(void)` (battle_arena.c:796)
    #[allow(unused_variables)]
    pub fn erase_arena_referee_text_box(&mut self) {
        self.unsupported("EraseArenaRefereeTextBox is not ported")
    }

    /// `u32 GetAiScriptsInBattleFactory(void)` (battle_factory.c:889)
    #[allow(unused_variables)]
    pub fn get_ai_scripts_in_battle_factory(&mut self) -> u32 {
        self.unsupported("GetAiScriptsInBattleFactory is not ported")
    }

    /// `bool8 InBattlePike(void)` (battle_pike.c:1326)
    #[allow(unused_variables)]
    pub fn in_battle_pike(&mut self) -> bool {
        self.unsupported("InBattlePike is not ported")
    }

    /// `void OpenLink(void)` (link.c:367)
    #[allow(unused_variables)]
    pub fn open_link(&mut self) {
        self.unsupported("OpenLink is not ported")
    }

    /// `u8 GetLinkPlayerCount(void)` (link.c:752)
    #[allow(unused_variables)]
    pub fn get_link_player_count(&mut self) -> u8 {
        self.unsupported("GetLinkPlayerCount is not ported")
    }

    /// `u8 GetMultiplayerId(void)` (link.c:1022)
    #[allow(unused_variables)]
    pub fn get_multiplayer_id(&mut self) -> u8 {
        self.unsupported("GetMultiplayerId is not ported")
    }

    /// `u8 BitmaskAllOtherLinkPlayers(void)` (link.c:1030)
    #[allow(unused_variables)]
    pub fn bitmask_all_other_link_players(&mut self) -> u8 {
        self.unsupported("BitmaskAllOtherLinkPlayers is not ported")
    }

    /// `bool8 SendBlock(u8 unused, const void *src, u16 size)` (link.c:1038)
    #[allow(unused_variables)]
    pub fn send_block(&mut self, unused: u8, src: u32 /* void *src (an address) */, size: u16) -> bool {
        self.unsupported("SendBlock is not ported")
    }

    /// `bool8 IsLinkTaskFinished(void)` (link.c:1060)
    #[allow(unused_variables)]
    pub fn is_link_task_finished(&mut self) -> bool {
        self.unsupported("IsLinkTaskFinished is not ported")
    }

    /// `u8 GetBlockReceivedStatus(void)` (link.c:1068)
    #[allow(unused_variables)]
    pub fn get_block_received_status(&mut self) -> u8 {
        self.unsupported("GetBlockReceivedStatus is not ported")
    }

    /// `void ResetBlockReceivedFlags(void)` (link.c:1084)
    #[allow(unused_variables)]
    pub fn reset_block_received_flags(&mut self) {
        self.unsupported("ResetBlockReceivedFlags is not ported")
    }

    /// `void ResetBlockReceivedFlag(u8 who)` (link.c:1100)
    #[allow(unused_variables)]
    pub fn reset_block_received_flag(&mut self, who: u8) {
        self.unsupported("ResetBlockReceivedFlag is not ported")
    }

    /// `void CheckShouldAdvanceLinkState(void)` (link.c:1112)
    #[allow(unused_variables)]
    pub fn check_should_advance_link_state(&mut self) {
        self.unsupported("CheckShouldAdvanceLinkState is not ported")
    }

    /// `u8 GetLinkPlayerCount_2(void)` (link.c:1366)
    #[allow(unused_variables)]
    pub fn get_link_player_count_2(&mut self) -> u8 {
        self.unsupported("GetLinkPlayerCount_2 is not ported")
    }

    /// `bool8 IsLinkMaster(void)` (link.c:1371)
    #[allow(unused_variables)]
    pub fn is_link_master(&mut self) -> bool {
        self.unsupported("IsLinkMaster is not ported")
    }

    /// `void SetCloseLinkCallback(void)` (link.c:1401)
    #[allow(unused_variables)]
    pub fn set_close_link_callback(&mut self) {
        self.unsupported("SetCloseLinkCallback is not ported")
    }

    /// `void SetLinkStandbyCallback(void)` (link.c:1518)
    #[allow(unused_variables)]
    pub fn set_link_standby_callback(&mut self) {
        self.unsupported("SetLinkStandbyCallback is not ported")
    }

    /// `void SetWirelessCommType1(void)` (link.c:1812)
    #[allow(unused_variables)]
    pub fn set_wireless_comm_type1(&mut self) {
        self.unsupported("SetWirelessCommType1 is not ported")
    }

    /// `void ResetMapMusic(void)` (sound.c:106)
    #[allow(unused_variables)]
    pub fn reset_map_music(&mut self) {
        self.unsupported("ResetMapMusic is not ported")
    }

    /// `void PlayNewMapMusic(u16 songNum)` (sound.c:119)
    #[allow(unused_variables)]
    pub fn play_new_map_music(&mut self, song_num: u16) {
        self.unsupported("PlayNewMapMusic is not ported")
    }

    /// `void FadeOutMapMusic(u8 speed)` (sound.c:133)
    #[allow(unused_variables)]
    pub fn fade_out_map_music(&mut self, speed: u8) {
        self.unsupported("FadeOutMapMusic is not ported")
    }

    /// `void PlayFanfare(u16 songNum)` (sound.c:212)
    #[allow(unused_variables)]
    pub fn play_fanfare(&mut self, song_num: u16) {
        self.unsupported("PlayFanfare is not ported")
    }

    /// `void PlayCry_Normal(u16 species, s8 pan)` (sound.c:301)
    #[allow(unused_variables)]
    pub fn play_cry_normal(&mut self, species: u16, pan: i8) {
        self.unsupported("PlayCry_Normal is not ported")
    }

    /// `void PlayCry_ByMode(u16 species, s8 pan, u8 mode)` (sound.c:315)
    #[allow(unused_variables)]
    pub fn play_cry_by_mode(&mut self, species: u16, pan: i8, mode: u8) {
        self.unsupported("PlayCry_ByMode is not ported")
    }

    /// `bool8 IsCryFinished(void)` (sound.c:496)
    #[allow(unused_variables)]
    pub fn is_cry_finished(&mut self) -> bool {
        self.unsupported("IsCryFinished is not ported")
    }

    /// `void StopCryAndClearCrySongs(void)` (sound.c:509)
    #[allow(unused_variables)]
    pub fn stop_cry_and_clear_cry_songs(&mut self) {
        self.unsupported("StopCryAndClearCrySongs is not ported")
    }

    /// `bool8 IsCryPlayingOrClearCrySongs(void)` (sound.c:520)
    #[allow(unused_variables)]
    pub fn is_cry_playing_or_clear_cry_songs(&mut self) -> bool {
        self.unsupported("IsCryPlayingOrClearCrySongs is not ported")
    }

    /// `void PlayBGM(u16 songNum)` (sound.c:562)
    #[allow(unused_variables)]
    pub fn play_bgm(&mut self, song_num: u16) {
        self.unsupported("PlayBGM is not ported")
    }

    /// `void PlaySE(u16 songNum)` (sound.c:571)
    #[allow(unused_variables)]
    pub fn play_se(&mut self, song_num: u16) {
        self.unsupported("PlaySE is not ported")
    }

    /// `void PlaySE12WithPanning(u16 songNum, s8 pan)` (sound.c:576)
    #[allow(unused_variables)]
    pub fn play_se12_with_panning(&mut self, song_num: u16, pan: i8) {
        self.unsupported("PlaySE12WithPanning is not ported")
    }

    /// `void SetMainCallback2(MainCallback callback)` (main.c:204)
    #[allow(unused_variables)]
    pub fn set_main_callback2(&mut self, callback: u32 /* MainCallback callback */) {
        self.unsupported("SetMainCallback2 is not ported")
    }

    /// `void SetVBlankCallback(IntrCallback callback)` (main.c:322)
    #[allow(unused_variables)]
    pub fn set_v_blank_callback(&mut self, callback: u32 /* IntrCallback callback */) {
        self.unsupported("SetVBlankCallback is not ported")
    }

    /// `void SetHBlankCallback(IntrCallback callback)` (main.c:327)
    #[allow(unused_variables)]
    pub fn set_h_blank_callback(&mut self, callback: u32 /* IntrCallback callback */) {
        self.unsupported("SetHBlankCallback is not ported")
    }

    /// `void BeginEvolutionScene(struct Pokemon *mon, u16 postEvoSpecies, bool8 canStopEvo, u8 partyId)` (evolution_scene.c:199)
    #[allow(unused_variables)]
    pub fn begin_evolution_scene(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, post_evo_species: u16, can_stop_evo: bool, party_id: u8) {
        self.unsupported("BeginEvolutionScene is not ported")
    }

    /// `void EvolutionScene(struct Pokemon *mon, u16 postEvoSpecies, bool8 canStopEvo, u8 partyId)` (evolution_scene.c:209)
    #[allow(unused_variables)]
    pub fn evolution_scene(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, post_evo_species: u16, can_stop_evo: bool, party_id: u8) {
        self.unsupported("EvolutionScene is not ported")
    }

    /// `void ShowSelectMovePokemonSummaryScreen(struct Pokemon *mons, u8 monIndex, u8 maxMonIndex, void (*callback)(void), u16 newMove)` (pokemon_summary_screen.c:1122)
    #[allow(unused_variables)]
    pub fn show_select_move_pokemon_summary_screen(&mut self, mons: u32 /* struct Pokemon *mons (an address) */, mon_index: u8, max_mon_index: u8, callback: u32 /* void (*callback)(void) */, new_move: u16) {
        self.unsupported("ShowSelectMovePokemonSummaryScreen is not ported")
    }

    /// `u8 GetMoveSlotToReplace(void)` (pokemon_summary_screen.c:2313)
    #[allow(unused_variables)]
    pub fn get_move_slot_to_replace(&mut self) -> u8 {
        self.unsupported("GetMoveSlotToReplace is not ported")
    }

    /// `void SummaryScreen_SetAnimDelayTaskId(u8 taskId)` (pokemon_summary_screen.c:3980)
    #[allow(unused_variables)]
    pub fn summary_screen_set_anim_delay_task_id(&mut self, task_id: u8) {
        self.unsupported("SummaryScreen_SetAnimDelayTaskId is not ported")
    }

    /// `void RtcCalcLocalTime(void)` (rtc.c:288)
    #[allow(unused_variables)]
    pub fn rtc_calc_local_time(&mut self) {
        self.unsupported("RtcCalcLocalTime is not ported")
    }

    /// `u8 GetBattlerSpriteCoord(u8 battlerId, u8 coordType)` (battle_anim_mons.c:112)
    #[allow(unused_variables)]
    pub fn get_battler_sprite_coord(&mut self, battler_id: u8, coord_type: u8) -> u8 {
        self.unsupported("GetBattlerSpriteCoord is not ported")
    }

    /// `u8 GetBattlerSpriteDefault_Y(u8 battlerId)` (battle_anim_mons.c:327)
    #[allow(unused_variables)]
    pub fn get_battler_sprite_default_y(&mut self, battler_id: u8) -> u8 {
        self.unsupported("GetBattlerSpriteDefault_Y is not ported")
    }

    /// `void StoreSpriteCallbackInData6(struct Sprite *sprite, void (*callback)(struct Sprite *))` (battle_anim_mons.c:417)
    #[allow(unused_variables)]
    pub fn store_sprite_callback_in_data6(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, callback: u32 /* void (*callback)(struct Sprite *) */) {
        self.unsupported("StoreSpriteCallbackInData6 is not ported")
    }

    /// `void SetSpritePrimaryCoordsFromSecondaryCoords(struct Sprite *sprite)` (battle_anim_mons.c:812)
    #[allow(unused_variables)]
    pub fn set_sprite_primary_coords_from_secondary_coords(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SetSpritePrimaryCoordsFromSecondaryCoords is not ported")
    }

    /// `u8 GetBattlerSide(u8 battlerId)` (battle_anim_mons.c:849)
    #[allow(unused_variables)]
    pub fn get_battler_side(&mut self, battler_id: u8) -> u8 {
        self.unsupported("GetBattlerSide is not ported")
    }

    /// `u8 GetBattlerPosition(u8 battlerId)` (battle_anim_mons.c:854)
    #[allow(unused_variables)]
    pub fn get_battler_position(&mut self, battler_id: u8) -> u8 {
        self.unsupported("GetBattlerPosition is not ported")
    }

    /// `u8 GetBattlerAtPosition(u8 position)` (battle_anim_mons.c:859)
    #[allow(unused_variables)]
    pub fn get_battler_at_position(&mut self, position: u8) -> u8 {
        self.unsupported("GetBattlerAtPosition is not ported")
    }

    /// `bool8 IsBattlerSpritePresent(u8 battlerId)` (battle_anim_mons.c:871)
    #[allow(unused_variables)]
    pub fn is_battler_sprite_present(&mut self, battler_id: u8) -> bool {
        self.unsupported("IsBattlerSpritePresent is not ported")
    }

    /// `bool8 IsDoubleBattle(void)` (battle_anim_mons.c:902)
    #[allow(unused_variables)]
    pub fn is_double_battle(&mut self) -> bool {
        self.unsupported("IsDoubleBattle is not ported")
    }

    /// `u8 GetBattlerSpriteSubpriority(u8 battlerId)` (battle_anim_mons.c:2035)
    #[allow(unused_variables)]
    pub fn get_battler_sprite_subpriority(&mut self, battler_id: u8) -> u8 {
        self.unsupported("GetBattlerSpriteSubpriority is not ported")
    }

    /// `void SetPCBoxToSendMon(u8 boxId)` (field_specials.c:3395)
    #[allow(unused_variables)]
    pub fn set_pc_box_to_send_mon(&mut self, box_id: u8) {
        self.unsupported("SetPCBoxToSendMon is not ported")
    }

    /// `u16 GetPCBoxToSendMon(void)` (field_specials.c:3400)
    #[allow(unused_variables)]
    pub fn get_pc_box_to_send_mon(&mut self) -> u16 {
        self.unsupported("GetPCBoxToSendMon is not ported")
    }

    /// `bool8 ShouldShowBoxWasFullMessage(void)` (field_specials.c:3405)
    #[allow(unused_variables)]
    pub fn should_show_box_was_full_message(&mut self) -> bool {
        self.unsupported("ShouldShowBoxWasFullMessage is not ported")
    }

}
