//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `void CB2_InitBattle(void)` (battle_main.c:588)
    #[allow(unused_variables)]
    pub fn cb2_init_battle(&mut self) {
        self.unsupported("CB2_InitBattle is not ported")
    }

    /// `static void CB2_InitBattleInternal(void)` (battle_main.c:619)
    #[allow(unused_variables)]
    pub fn cb2_init_battle_internal(&mut self) {
        self.unsupported("CB2_InitBattleInternal is not ported")
    }

    /// `static void BufferPartyVsScreenHealth_AtStart(void)` (battle_main.c:742)
    #[allow(unused_variables)]
    pub fn buffer_party_vs_screen_health_at_start(&mut self) {
        self.unsupported("BufferPartyVsScreenHealth_AtStart is not ported")
    }

    /// `static void SetPlayerBerryDataInBattleStruct(void)` (battle_main.c:753)
    #[allow(unused_variables)]
    pub fn set_player_berry_data_in_battle_struct(&mut self) {
        self.unsupported("SetPlayerBerryDataInBattleStruct is not ported")
    }

    /// `static void SetAllPlayersBerryData(void)` (battle_main.c:787)
    #[allow(unused_variables)]
    pub fn set_all_players_berry_data(&mut self) {
        self.unsupported("SetAllPlayersBerryData is not ported")
    }

    /// `static void FindLinkBattleMaster(u8 numPlayers, u8 multiPlayerId)` (battle_main.c:897)
    #[allow(unused_variables)]
    pub fn find_link_battle_master(&mut self, num_players: u8, multi_player_id: u8) {
        self.unsupported("FindLinkBattleMaster is not ported")
    }

    /// `static void CB2_HandleStartBattle(void)` (battle_main.c:953)
    #[allow(unused_variables)]
    pub fn cb2_handle_start_battle(&mut self) {
        self.unsupported("CB2_HandleStartBattle is not ported")
    }

    /// `static void CB2_HandleStartMultiPartnerBattle(void)` (battle_main.c:1162)
    #[allow(unused_variables)]
    pub fn cb2_handle_start_multi_partner_battle(&mut self) {
        self.unsupported("CB2_HandleStartMultiPartnerBattle is not ported")
    }

    /// `static void SetMultiPartnerMenuParty(u8 offset)` (battle_main.c:1412)
    #[allow(unused_variables)]
    pub fn set_multi_partner_menu_party(&mut self, offset: u8) {
        self.unsupported("SetMultiPartnerMenuParty is not ported")
    }

    /// `static void CB2_PreInitMultiBattle(void)` (battle_main.c:1434)
    #[allow(unused_variables)]
    pub fn cb2_pre_init_multi_battle(&mut self) {
        self.unsupported("CB2_PreInitMultiBattle is not ported")
    }

    /// `static void CB2_PreInitIngamePlayerPartnerBattle(void)` (battle_main.c:1530)
    #[allow(unused_variables)]
    pub fn cb2_pre_init_ingame_player_partner_battle(&mut self) {
        self.unsupported("CB2_PreInitIngamePlayerPartnerBattle is not ported")
    }

    /// `static void CB2_HandleStartMultiBattle(void)` (battle_main.c:1566)
    #[allow(unused_variables)]
    pub fn cb2_handle_start_multi_battle(&mut self) {
        self.unsupported("CB2_HandleStartMultiBattle is not ported")
    }

    /// `static void FreeRestoreBattleData(void)` (battle_main.c:1882)
    #[allow(unused_variables)]
    pub fn free_restore_battle_data(&mut self) {
        self.unsupported("FreeRestoreBattleData is not ported")
    }

    /// `void CB2_QuitRecordedBattle(void)` (battle_main.c:1895)
    #[allow(unused_variables)]
    pub fn cb2_quit_recorded_battle(&mut self) {
        self.unsupported("CB2_QuitRecordedBattle is not ported")
    }

    /// `static void SpriteCB_UnusedBattleInit(struct Sprite *sprite)` (battle_main.c:1911)
    #[allow(unused_variables)]
    pub fn sprite_cb_unused_battle_init(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_UnusedBattleInit is not ported")
    }

    /// `static void SpriteCB_UnusedBattleInit_Main(struct Sprite *sprite)` (battle_main.c:1917)
    #[allow(unused_variables)]
    pub fn sprite_cb_unused_battle_init_main(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_UnusedBattleInit_Main is not ported")
    }

    /// `static u8 CreateNPCTrainerParty(struct Pokemon *party, u16 trainerNum, bool8 firstTrainer)` (battle_main.c:1962)
    #[allow(unused_variables)]
    pub fn create_npc_trainer_party(&mut self, party: u32 /* struct Pokemon *party (an address) */, trainer_num: u16, first_trainer: bool) -> u8 {
        self.unsupported("CreateNPCTrainerParty is not ported")
    }

    /// `static void UNUSED HBlankCB_Battle(void)` (battle_main.c:2080)
    #[allow(unused_variables)]
    pub fn h_blank_cb_battle(&mut self) {
        self.unsupported("HBlankCB_Battle is not ported")
    }

    /// `void VBlankCB_Battle(void)` (battle_main.c:2086)
    #[allow(unused_variables)]
    pub fn v_blank_cb_battle(&mut self) {
        self.unsupported("VBlankCB_Battle is not ported")
    }

    /// `void SpriteCB_VsLetterDummy(struct Sprite *sprite)` (battle_main.c:2110)
    #[allow(unused_variables)]
    pub fn sprite_cb_vs_letter_dummy(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_VsLetterDummy is not ported")
    }

    /// `static void SpriteCB_VsLetter(struct Sprite *sprite)` (battle_main.c:2115)
    #[allow(unused_variables)]
    pub fn sprite_cb_vs_letter(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_VsLetter is not ported")
    }

    /// `void SpriteCB_VsLetterInit(struct Sprite *sprite)` (battle_main.c:2133)
    #[allow(unused_variables)]
    pub fn sprite_cb_vs_letter_init(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_VsLetterInit is not ported")
    }

    /// `static void BufferPartyVsScreenHealth_AtEnd(u8 taskId)` (battle_main.c:2140)
    #[allow(unused_variables)]
    pub fn buffer_party_vs_screen_health_at_end(&mut self, task_id: u8) {
        self.unsupported("BufferPartyVsScreenHealth_AtEnd is not ported")
    }

    /// `void CB2_InitEndLinkBattle(void)` (battle_main.c:2179)
    #[allow(unused_variables)]
    pub fn cb2_init_end_link_battle(&mut self) {
        self.unsupported("CB2_InitEndLinkBattle is not ported")
    }

    /// `static void CB2_EndLinkBattle(void)` (battle_main.c:2256)
    #[allow(unused_variables)]
    pub fn cb2_end_link_battle(&mut self) {
        self.unsupported("CB2_EndLinkBattle is not ported")
    }

    /// `static void EndLinkBattleInSteps(void)` (battle_main.c:2266)
    #[allow(unused_variables)]
    pub fn end_link_battle_in_steps(&mut self) {
        self.unsupported("EndLinkBattleInSteps is not ported")
    }

    /// `u32 GetBattleBgTemplateData(u8 arrayId, u8 caseId)` (battle_main.c:2387)
    #[allow(unused_variables)]
    pub fn get_battle_bg_template_data(&mut self, array_id: u8, case_id: u8) -> u32 {
        self.unsupported("GetBattleBgTemplateData is not ported")
    }

    /// `static void CB2_InitAskRecordBattle(void)` (battle_main.c:2419)
    #[allow(unused_variables)]
    pub fn cb2_init_ask_record_battle(&mut self) {
        self.unsupported("CB2_InitAskRecordBattle is not ported")
    }

    /// `static void CB2_AskRecordBattle(void)` (battle_main.c:2452)
    #[allow(unused_variables)]
    pub fn cb2_ask_record_battle(&mut self) {
        self.unsupported("CB2_AskRecordBattle is not ported")
    }

    /// `static void AskRecordBattle(void)` (battle_main.c:2478)
    #[allow(unused_variables)]
    pub fn ask_record_battle(&mut self) {
        self.unsupported("AskRecordBattle is not ported")
    }

    /// `static void TryCorrectShedinjaLanguage(struct Pokemon *mon)` (battle_main.c:2647)
    #[allow(unused_variables)]
    pub fn try_correct_shedinja_language(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        self.unsupported("TryCorrectShedinjaLanguage is not ported")
    }

    /// `u32 GetBattleWindowTemplatePixelWidth(u32 windowsType, u32 tableId)` (battle_main.c:2661)
    #[allow(unused_variables)]
    pub fn get_battle_window_template_pixel_width(&mut self, windows_type: u32, table_id: u32) -> u32 {
        self.unsupported("GetBattleWindowTemplatePixelWidth is not ported")
    }

    /// `void SpriteCB_WildMon(struct Sprite *sprite)` (battle_main.c:2669)
    #[allow(unused_variables)]
    pub fn sprite_cb_wild_mon(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_WildMon is not ported")
    }

    /// `static void SpriteCB_MoveWildMonToRight(struct Sprite *sprite)` (battle_main.c:2676)
    #[allow(unused_variables)]
    pub fn sprite_cb_move_wild_mon_to_right(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_MoveWildMonToRight is not ported")
    }

    /// `static void SpriteCB_WildMonShowHealthbox(struct Sprite *sprite)` (battle_main.c:2688)
    #[allow(unused_variables)]
    pub fn sprite_cb_wild_mon_show_healthbox(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_WildMonShowHealthbox is not ported")
    }

    /// `static void SpriteCB_WildMonAnimate(struct Sprite *sprite)` (battle_main.c:2700)
    #[allow(unused_variables)]
    pub fn sprite_cb_wild_mon_animate(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_WildMonAnimate is not ported")
    }

    /// `void SpriteCallbackDummy_2(struct Sprite *sprite)` (battle_main.c:2708)
    #[allow(unused_variables)]
    pub fn sprite_callback_dummy_2(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCallbackDummy_2 is not ported")
    }

    /// `static void UNUSED SpriteCB_InitFlicker(struct Sprite *sprite)` (battle_main.c:2716)
    #[allow(unused_variables)]
    pub fn sprite_cb_init_flicker(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_InitFlicker is not ported")
    }

    /// `static void SpriteCB_Flicker(struct Sprite *sprite)` (battle_main.c:2723)
    #[allow(unused_variables)]
    pub fn sprite_cb_flicker(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_Flicker is not ported")
    }

    /// `void SpriteCB_FaintOpponentMon(struct Sprite *sprite)` (battle_main.c:2746)
    #[allow(unused_variables)]
    pub fn sprite_cb_faint_opponent_mon(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_FaintOpponentMon is not ported")
    }

    /// `static void SpriteCB_AnimFaintOpponent(struct Sprite *sprite)` (battle_main.c:2790)
    #[allow(unused_variables)]
    pub fn sprite_cb_anim_faint_opponent(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_AnimFaintOpponent is not ported")
    }

    /// `void SpriteCB_ShowAsMoveTarget(struct Sprite *sprite)` (battle_main.c:2816)
    #[allow(unused_variables)]
    pub fn sprite_cb_show_as_move_target(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_ShowAsMoveTarget is not ported")
    }

    /// `static void SpriteCB_BlinkVisible(struct Sprite *sprite)` (battle_main.c:2823)
    #[allow(unused_variables)]
    pub fn sprite_cb_blink_visible(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_BlinkVisible is not ported")
    }

    /// `void SpriteCB_HideAsMoveTarget(struct Sprite *sprite)` (battle_main.c:2832)
    #[allow(unused_variables)]
    pub fn sprite_cb_hide_as_move_target(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_HideAsMoveTarget is not ported")
    }

    /// `void SpriteCB_OpponentMonFromBall(struct Sprite *sprite)` (battle_main.c:2839)
    #[allow(unused_variables)]
    pub fn sprite_cb_opponent_mon_from_ball(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_OpponentMonFromBall is not ported")
    }

    /// `void SpriteCB_BattleSpriteStartSlideLeft(struct Sprite *sprite)` (battle_main.c:2853)
    #[allow(unused_variables)]
    pub fn sprite_cb_battle_sprite_start_slide_left(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_BattleSpriteStartSlideLeft is not ported")
    }

    /// `static void SpriteCB_BattleSpriteSlideLeft(struct Sprite *sprite)` (battle_main.c:2858)
    #[allow(unused_variables)]
    pub fn sprite_cb_battle_sprite_slide_left(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_BattleSpriteSlideLeft is not ported")
    }

    /// `static void UNUSED SetIdleSpriteCallback(struct Sprite *sprite)` (battle_main.c:2871)
    #[allow(unused_variables)]
    pub fn set_idle_sprite_callback(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SetIdleSpriteCallback is not ported")
    }

    /// `static void SpriteCB_Idle(struct Sprite *sprite)` (battle_main.c:2876)
    #[allow(unused_variables)]
    pub fn sprite_cb_idle(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_Idle is not ported")
    }

    /// `void SpriteCB_FaintSlideAnim(struct Sprite *sprite)` (battle_main.c:2883)
    #[allow(unused_variables)]
    pub fn sprite_cb_faint_slide_anim(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_FaintSlideAnim is not ported")
    }

    /// `void DoBounceEffect(u8 battler, u8 which, s8 delta, s8 amplitude)` (battle_main.c:2901)
    #[allow(unused_variables)]
    pub fn do_bounce_effect(&mut self, battler: u8, which: u8, delta: i8, amplitude: i8) {
        self.unsupported("DoBounceEffect is not ported")
    }

    /// `void EndBounceEffect(u8 battler, u8 which)` (battle_main.c:2942)
    #[allow(unused_variables)]
    pub fn end_bounce_effect(&mut self, battler: u8, which: u8) {
        self.unsupported("EndBounceEffect is not ported")
    }

    /// `static void SpriteCB_BounceEffect(struct Sprite *sprite)` (battle_main.c:2969)
    #[allow(unused_variables)]
    pub fn sprite_cb_bounce_effect(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_BounceEffect is not ported")
    }

    /// `void SpriteCB_PlayerMonFromBall(struct Sprite *sprite)` (battle_main.c:2989)
    #[allow(unused_variables)]
    pub fn sprite_cb_player_mon_from_ball(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_PlayerMonFromBall is not ported")
    }

    /// `static void SpriteCB_TrainerThrowObject_Main(struct Sprite *sprite)` (battle_main.c:2995)
    #[allow(unused_variables)]
    pub fn sprite_cb_trainer_throw_object_main(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_TrainerThrowObject_Main is not ported")
    }

    /// `void SpriteCB_TrainerThrowObject(struct Sprite *sprite)` (battle_main.c:3004)
    #[allow(unused_variables)]
    pub fn sprite_cb_trainer_throw_object(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("SpriteCB_TrainerThrowObject is not ported")
    }

    /// `void AnimSetCenterToCornerVecX(struct Sprite *sprite)` (battle_main.c:3010)
    #[allow(unused_variables)]
    pub fn anim_set_center_to_corner_vec_x(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */) {
        self.unsupported("AnimSetCenterToCornerVecX is not ported")
    }

    /// `void BeginBattleIntroDummy(void)` (battle_main.c:3016)
    #[allow(unused_variables)]
    pub fn begin_battle_intro_dummy(&mut self) {
        self.unsupported("BeginBattleIntroDummy is not ported")
    }

    /// `void BeginBattleIntro(void)` (battle_main.c:3021)
    #[allow(unused_variables)]
    pub fn begin_battle_intro(&mut self) {
        self.unsupported("BeginBattleIntro is not ported")
    }

    /// `static void BattleStartClearSetData(void)` (battle_main.c:3036)
    #[allow(unused_variables)]
    pub fn battle_start_clear_set_data(&mut self) {
        self.unsupported("BattleStartClearSetData is not ported")
    }

    /// `void SwitchInClearSetData(void)` (battle_main.c:3152)
    #[allow(unused_variables)]
    pub fn switch_in_clear_set_data(&mut self) {
        self.unsupported("SwitchInClearSetData is not ported")
    }

    /// `void FaintClearSetData(void)` (battle_main.c:3264)
    #[allow(unused_variables)]
    pub fn faint_clear_set_data(&mut self) {
        self.unsupported("FaintClearSetData is not ported")
    }

    /// `static void BattleIntroGetMonsData(void)` (battle_main.c:3357)
    #[allow(unused_variables)]
    pub fn battle_intro_get_mons_data(&mut self) {
        self.unsupported("BattleIntroGetMonsData is not ported")
    }

    /// `static void BattleIntroPrepareBackgroundSlide(void)` (battle_main.c:3380)
    #[allow(unused_variables)]
    pub fn battle_intro_prepare_background_slide(&mut self) {
        self.unsupported("BattleIntroPrepareBackgroundSlide is not ported")
    }

    /// `static void BattleIntroDrawTrainersOrMonsSprites(void)` (battle_main.c:3393)
    #[allow(unused_variables)]
    pub fn battle_intro_draw_trainers_or_mons_sprites(&mut self) {
        self.unsupported("BattleIntroDrawTrainersOrMonsSprites is not ported")
    }

    /// `static void BattleIntroDrawPartySummaryScreens(void)` (battle_main.c:3491)
    #[allow(unused_variables)]
    pub fn battle_intro_draw_party_summary_screens(&mut self) {
        self.unsupported("BattleIntroDrawPartySummaryScreens is not ported")
    }

    /// `static void BattleIntroPrintTrainerWantsToBattle(void)` (battle_main.c:3564)
    #[allow(unused_variables)]
    pub fn battle_intro_print_trainer_wants_to_battle(&mut self) {
        self.unsupported("BattleIntroPrintTrainerWantsToBattle is not ported")
    }

    /// `static void BattleIntroPrintWildMonAttacked(void)` (battle_main.c:3574)
    #[allow(unused_variables)]
    pub fn battle_intro_print_wild_mon_attacked(&mut self) {
        self.unsupported("BattleIntroPrintWildMonAttacked is not ported")
    }

    /// `static void BattleIntroPrintOpponentSendsOut(void)` (battle_main.c:3583)
    #[allow(unused_variables)]
    pub fn battle_intro_print_opponent_sends_out(&mut self) {
        self.unsupported("BattleIntroPrintOpponentSendsOut is not ported")
    }

    /// `static void BattleIntroOpponent2SendsOutMonAnimation(void)` (battle_main.c:3606)
    #[allow(unused_variables)]
    pub fn battle_intro_opponent2_sends_out_mon_animation(&mut self) {
        self.unsupported("BattleIntroOpponent2SendsOutMonAnimation is not ported")
    }

    /// `static void BattleIntroOpponent1SendsOutMonAnimation(void)` (battle_main.c:3634)
    #[allow(unused_variables)]
    pub fn battle_intro_opponent1_sends_out_mon_animation(&mut self) {
        self.unsupported("BattleIntroOpponent1SendsOutMonAnimation is not ported")
    }

    /// `static void BattleIntroRecordMonsToDex(void)` (battle_main.c:3673)
    #[allow(unused_variables)]
    pub fn battle_intro_record_mons_to_dex(&mut self) {
        self.unsupported("BattleIntroRecordMonsToDex is not ported")
    }

    /// `static void UNUSED BattleIntroSkipRecordMonsToDex(void)` (battle_main.c:3693)
    #[allow(unused_variables)]
    pub fn battle_intro_skip_record_mons_to_dex(&mut self) {
        self.unsupported("BattleIntroSkipRecordMonsToDex is not ported")
    }

    /// `static void BattleIntroPrintPlayerSendsOut(void)` (battle_main.c:3699)
    #[allow(unused_variables)]
    pub fn battle_intro_print_player_sends_out(&mut self) {
        self.unsupported("BattleIntroPrintPlayerSendsOut is not ported")
    }

    /// `static void BattleIntroPlayer2SendsOutMonAnimation(void)` (battle_main.c:3724)
    #[allow(unused_variables)]
    pub fn battle_intro_player2_sends_out_mon_animation(&mut self) {
        self.unsupported("BattleIntroPlayer2SendsOutMonAnimation is not ported")
    }

    /// `static void BattleIntroPlayer1SendsOutMonAnimation(void)` (battle_main.c:3756)
    #[allow(unused_variables)]
    pub fn battle_intro_player1_sends_out_mon_animation(&mut self) {
        self.unsupported("BattleIntroPlayer1SendsOutMonAnimation is not ported")
    }

    /// `static void UNUSED BattleIntroSwitchInPlayerMons(void)` (battle_main.c:3796)
    #[allow(unused_variables)]
    pub fn battle_intro_switch_in_player_mons(&mut self) {
        self.unsupported("BattleIntroSwitchInPlayerMons is not ported")
    }

    /// `static void TryDoEventsBeforeFirstTurn(void)` (battle_main.c:3817)
    #[allow(unused_variables)]
    pub fn try_do_events_before_first_turn(&mut self) {
        self.unsupported("TryDoEventsBeforeFirstTurn is not ported")
    }

    /// `static void HandleEndTurn_ContinueBattle(void)` (battle_main.c:3908)
    #[allow(unused_variables)]
    pub fn handle_end_turn_continue_battle(&mut self) {
        self.unsupported("HandleEndTurn_ContinueBattle is not ported")
    }

    /// `void BattleTurnPassed(void)` (battle_main.c:3932)
    #[allow(unused_variables)]
    pub fn battle_turn_passed(&mut self) {
        self.unsupported("BattleTurnPassed is not ported")
    }

    /// `u8 IsRunningFromBattleImpossible(void)` (battle_main.c:3997)
    #[allow(unused_variables)]
    pub fn is_running_from_battle_impossible(&mut self) -> u8 {
        self.unsupported("IsRunningFromBattleImpossible is not ported")
    }

    /// `void SwitchPartyOrder(u8 battler)` (battle_main.c:4062)
    #[allow(unused_variables)]
    pub fn switch_party_order(&mut self, battler: u8) {
        self.unsupported("SwitchPartyOrder is not ported")
    }

    /// `static void HandleTurnActionSelectionState(void)` (battle_main.c:4105)
    #[allow(unused_variables)]
    pub fn handle_turn_action_selection_state(&mut self) {
        self.unsupported("HandleTurnActionSelectionState is not ported")
    }

    /// `static bool8 AllAtActionConfirmed(void)` (battle_main.c:4534)
    #[allow(unused_variables)]
    pub fn all_at_action_confirmed(&mut self) -> bool {
        self.unsupported("AllAtActionConfirmed is not ported")
    }

    /// `static void UpdateBattlerPartyOrdersOnSwitch(void)` (battle_main.c:4550)
    #[allow(unused_variables)]
    pub fn update_battler_party_orders_on_switch(&mut self) {
        self.unsupported("UpdateBattlerPartyOrdersOnSwitch is not ported")
    }

    /// `void SwapTurnOrder(u8 id1, u8 id2)` (battle_main.c:4567)
    #[allow(unused_variables)]
    pub fn swap_turn_order(&mut self, id1: u8, id2: u8) {
        self.unsupported("SwapTurnOrder is not ported")
    }

    /// `u8 GetWhoStrikesFirst(u8 battler1, u8 battler2, bool8 ignoreChosenMoves)` (battle_main.c:4575)
    #[allow(unused_variables)]
    pub fn get_who_strikes_first(&mut self, battler1: u8, battler2: u8, ignore_chosen_moves: bool) -> u8 {
        self.unsupported("GetWhoStrikesFirst is not ported")
    }

    /// `static void SetActionsAndBattlersTurnOrder(void)` (battle_main.c:4730)
    #[allow(unused_variables)]
    pub fn set_actions_and_battlers_turn_order(&mut self) {
        self.unsupported("SetActionsAndBattlersTurnOrder is not ported")
    }

    /// `static void TurnValuesCleanUp(bool8 var0)` (battle_main.c:4831)
    #[allow(unused_variables)]
    pub fn turn_values_clean_up(&mut self, var0: bool) {
        self.unsupported("TurnValuesCleanUp is not ported")
    }

    /// `void SpecialStatusesClear(void)` (battle_main.c:4868)
    #[allow(unused_variables)]
    pub fn special_statuses_clear(&mut self) {
        self.unsupported("SpecialStatusesClear is not ported")
    }

    /// `static void CheckFocusPunch_ClearVarsBeforeTurnStarts(void)` (battle_main.c:4880)
    #[allow(unused_variables)]
    pub fn check_focus_punch_clear_vars_before_turn_starts(&mut self) {
        self.unsupported("CheckFocusPunch_ClearVarsBeforeTurnStarts is not ported")
    }

    /// `static void RunTurnActionsFunctions(void)` (battle_main.c:4911)
    #[allow(unused_variables)]
    pub fn run_turn_actions_functions(&mut self) {
        self.unsupported("RunTurnActionsFunctions is not ported")
    }

    /// `static void HandleEndTurn_BattleWon(void)` (battle_main.c:4934)
    #[allow(unused_variables)]
    pub fn handle_end_turn_battle_won(&mut self) {
        self.unsupported("HandleEndTurn_BattleWon is not ported")
    }

    /// `static void HandleEndTurn_BattleLost(void)` (battle_main.c:4992)
    #[allow(unused_variables)]
    pub fn handle_end_turn_battle_lost(&mut self) {
        self.unsupported("HandleEndTurn_BattleLost is not ported")
    }

    /// `static void HandleEndTurn_RanFromBattle(void)` (battle_main.c:5028)
    #[allow(unused_variables)]
    pub fn handle_end_turn_ran_from_battle(&mut self) {
        self.unsupported("HandleEndTurn_RanFromBattle is not ported")
    }

    /// `static void HandleEndTurn_MonFled(void)` (battle_main.c:5062)
    #[allow(unused_variables)]
    pub fn handle_end_turn_mon_fled(&mut self) {
        self.unsupported("HandleEndTurn_MonFled is not ported")
    }

    /// `static void HandleEndTurn_FinishBattle(void)` (battle_main.c:5072)
    #[allow(unused_variables)]
    pub fn handle_end_turn_finish_battle(&mut self) {
        self.unsupported("HandleEndTurn_FinishBattle is not ported")
    }

    /// `static void FreeResetData_ReturnToOvOrDoEvolutions(void)` (battle_main.c:5129)
    #[allow(unused_variables)]
    pub fn free_reset_data_return_to_ov_or_do_evolutions(&mut self) {
        self.unsupported("FreeResetData_ReturnToOvOrDoEvolutions is not ported")
    }

    /// `static void TryEvolvePokemon(void)` (battle_main.c:5154)
    #[allow(unused_variables)]
    pub fn try_evolve_pokemon(&mut self) {
        self.unsupported("TryEvolvePokemon is not ported")
    }

    /// `static void WaitForEvoSceneToFinish(void)` (battle_main.c:5185)
    #[allow(unused_variables)]
    pub fn wait_for_evo_scene_to_finish(&mut self) {
        self.unsupported("WaitForEvoSceneToFinish is not ported")
    }

    /// `static void ReturnFromBattleToOverworld(void)` (battle_main.c:5191)
    #[allow(unused_variables)]
    pub fn return_from_battle_to_overworld(&mut self) {
        self.unsupported("ReturnFromBattleToOverworld is not ported")
    }

    /// `void RunBattleScriptCommands_PopCallbacksStack(void)` (battle_main.c:5223)
    #[allow(unused_variables)]
    pub fn run_battle_script_commands_pop_callbacks_stack(&mut self) {
        self.unsupported("RunBattleScriptCommands_PopCallbacksStack is not ported")
    }

    /// `void RunBattleScriptCommands(void)` (battle_main.c:5238)
    #[allow(unused_variables)]
    pub fn run_battle_script_commands(&mut self) {
        self.unsupported("RunBattleScriptCommands is not ported")
    }

    /// `void AllocateBattleResources(void)` (battle_util2.c:15)
    #[allow(unused_variables)]
    pub fn allocate_battle_resources(&mut self) {
        self.unsupported("AllocateBattleResources is not ported")
    }

    /// `void FreeBattleResources(void)` (battle_util2.c:47)
    #[allow(unused_variables)]
    pub fn free_battle_resources(&mut self) {
        self.unsupported("FreeBattleResources is not ported")
    }

    /// `void AdjustFriendshipOnBattleFaint(u8 battlerId)` (battle_util2.c:74)
    #[allow(unused_variables)]
    pub fn adjust_friendship_on_battle_faint(&mut self, battler_id: u8) {
        self.unsupported("AdjustFriendshipOnBattleFaint is not ported")
    }

    /// `void SwitchPartyOrderInGameMulti(u8 battlerId, u8 arg1)` (battle_util2.c:106)
    #[allow(unused_variables)]
    pub fn switch_party_order_in_game_multi(&mut self, battler_id: u8, arg1: u8) {
        self.unsupported("SwitchPartyOrderInGameMulti is not ported")
    }

    /// `u32 BattlePalace_TryEscapeStatus(u8 battlerId)` (battle_util2.c:123)
    #[allow(unused_variables)]
    pub fn battle_palace_try_escape_status(&mut self, battler_id: u8) -> u32 {
        self.unsupported("BattlePalace_TryEscapeStatus is not ported")
    }

}
