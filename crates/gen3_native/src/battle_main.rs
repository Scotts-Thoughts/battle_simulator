//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;
use crate::consts::emerald as em;
use crate::consts::firered as fr;

// HandleTurnActionSelectionState's states (battle_main.c's enum).
const STATE_TURN_START_RECORD: u8 = 0;
const STATE_BEFORE_ACTION_CHOSEN: u8 = 1;
const STATE_WAIT_ACTION_CHOSEN: u8 = 2;
const STATE_WAIT_ACTION_CASE_CHOSEN: u8 = 3;
const STATE_WAIT_ACTION_CONFIRMED_STANDBY: u8 = 4;
const STATE_WAIT_ACTION_CONFIRMED: u8 = 5;
const STATE_SELECTION_SCRIPT: u8 = 6;
const STATE_WAIT_SET_BEFORE_ACTION: u8 = 7;
const STATE_SELECTION_SCRIPT_MAY_RUN: u8 = 8;

// FireRed's HandleTurnActionSelectionState states (its battle_main.c's enum: no
// STATE_TURN_START_RECORD, no STATE_SELECTION_SCRIPT_MAY_RUN).
const FR_STATE_BEFORE_ACTION_CHOSEN: u8 = 0;
const FR_STATE_WAIT_ACTION_CHOSEN: u8 = 1;
const FR_STATE_WAIT_ACTION_CASE_CHOSEN: u8 = 2;
const FR_STATE_WAIT_ACTION_CONFIRMED_STANDBY: u8 = 3;
const FR_STATE_WAIT_ACTION_CONFIRMED: u8 = 4;
const FR_STATE_SELECTION_SCRIPT: u8 = 5;
const FR_STATE_WAIT_SET_BEFORE_ACTION: u8 = 6;

// recorded_battle.h
const B_RECORD_MODE_RECORDING: u8 = 1;
const B_RECORD_MODE_PLAYBACK: u8 = 2;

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

    /// `static void BattleStartClearSetData(void)` (battle_main.c:3036). Runs at the battle's start,
    /// before the snapshot.
    #[allow(unused_variables)]
    pub fn battle_start_clear_set_data(&mut self) {
        self.unsupported("BattleStartClearSetData is not ported (it runs before the snapshot)")
    }

    /// `void SwitchInClearSetData(void)` (battle_main.c:3152)
    pub fn switch_in_clear_set_data(&mut self) {
        // struct DisableStruct disableStructCopy = gDisableStructs[gActiveBattler];
        let ds_size = DisableStruct::sizeof(self.l) as usize;
        let copy_addr = self.tmp(ds_size);
        let src = self.disable_structs(self.bm_ab() as usize).addr;
        self.memcpy(copy_addr, src, ds_size);
        let copy = DisableStruct::at(copy_addr, self.l);

        let baton_pass = EFFECT_BATON_PASS as u8;
        if self.get(self.battle_moves(self.get(self.current_move()) as usize).effect()) != baton_pass {
            let ab = self.bm_ab();
            for i in 0..NUM_BATTLE_STATS as usize {
                self.set(self.battle_mons(ab as usize).stat_stages(i), DEFAULT_STAT_STAGE as i8);
            }
            let mut i = 0u8;
            while i < self.bm_count() {
                let ab = self.bm_ab();
                if self.get(self.battle_mons(i as usize).status2()) & STATUS2_ESCAPE_PREVENTION != 0
                    && self.get(self.disable_structs(i as usize).battler_preventing_escape()) == ab
                {
                    self.update(self.battle_mons(i as usize).status2(), |s| s & !STATUS2_ESCAPE_PREVENTION);
                }
                if self.get(self.statuses3(i as usize)) & STATUS3_ALWAYS_HITS != 0
                    && self.get(self.disable_structs(i as usize).battler_with_sure_hit()) == ab
                {
                    self.update(self.statuses3(i as usize), |s| s & !STATUS3_ALWAYS_HITS);
                    self.set(self.disable_structs(i as usize).battler_with_sure_hit(), 0);
                }
                i += 1;
            }
        }
        if self.get(self.battle_moves(self.get(self.current_move()) as usize).effect()) == baton_pass {
            let ab = self.bm_ab() as usize;
            self.update(self.battle_mons(ab).status2(), |s| {
                s & (STATUS2_CONFUSION | STATUS2_FOCUS_ENERGY | STATUS2_SUBSTITUTE | STATUS2_ESCAPE_PREVENTION | STATUS2_CURSED)
            });
            self.update(self.statuses3(ab), |s| {
                s & (STATUS3_LEECHSEED_BATTLER
                    | STATUS3_LEECHSEED
                    | STATUS3_ALWAYS_HITS
                    | STATUS3_PERISH_SONG
                    | STATUS3_ROOTED
                    | STATUS3_MUDSPORT
                    | STATUS3_WATERSPORT)
            });
            let mut i = 0u8;
            while i < self.bm_count() {
                let ab = self.bm_ab();
                let s1 = self.get_battler_side(ab);
                let s2 = self.get_battler_side(i);
                if s1 != s2
                    && (self.get(self.statuses3(i as usize)) & STATUS3_ALWAYS_HITS) != 0
                    && self.get(self.disable_structs(i as usize).battler_with_sure_hit()) == self.bm_ab()
                {
                    self.update(self.statuses3(i as usize), |s| s & !STATUS3_ALWAYS_HITS);
                    // STATUS3_ALWAYS_HITS_TURN(2)
                    self.update(self.statuses3(i as usize), |s| s | ((2 << 3) & STATUS3_ALWAYS_HITS));
                }
                i += 1;
            }
        } else {
            let ab = self.bm_ab() as usize;
            self.set(self.battle_mons(ab).status2(), 0);
            self.set(self.statuses3(ab), 0);
        }

        let mut i = 0u8;
        while i < self.bm_count() {
            let ab = self.bm_ab();
            // STATUS2_INFATUATED_WITH(gActiveBattler)
            let inf = Self::bm_bit(ab) << 16;
            if self.get(self.battle_mons(i as usize).status2()) & inf != 0 {
                self.update(self.battle_mons(i as usize).status2(), |s| s & !inf);
            }
            if self.get(self.battle_mons(i as usize).status2()) & STATUS2_WRAPPED != 0
                && self.get(self.battle_struct().wrapped_by(i as usize)) == self.bm_ab()
            {
                self.update(self.battle_mons(i as usize).status2(), |s| s & !STATUS2_WRAPPED);
            }
            i += 1;
        }

        let ab = self.bm_ab() as usize;
        self.set(self.action_selection_cursor(ab), 0);
        self.set(self.move_selection_cursor(ab), 0);

        let ptr = self.disable_structs(ab).addr;
        self.memset(ptr, 0, ds_size);

        if self.get(self.battle_moves(self.get(self.current_move()) as usize).effect()) == baton_pass {
            let d = self.disable_structs(self.bm_ab() as usize);
            self.set(d.substitute_hp(), self.get(copy.substitute_hp()));
            self.set(d.battler_with_sure_hit(), self.get(copy.battler_with_sure_hit()));
            self.set(d.perish_song_timer(), self.get(copy.perish_song_timer()));
            self.set(d.perish_song_timer_start_value(), self.get(copy.perish_song_timer_start_value()));
            self.set(d.battler_preventing_escape(), self.get(copy.battler_preventing_escape()));
        }

        self.set(self.move_result_flags(), 0);
        let ab = self.bm_ab() as usize;
        self.set(self.disable_structs(ab).is_first_turn(), 2);
        if self.emerald() {
            // FireRed leaves truantSwitchInHack zeroed.
            self.set(self.disable_structs(ab).truant_switch_in_hack(), self.get(copy.truant_switch_in_hack()));
        }
        self.set(self.last_moves(ab), MOVE_NONE as u16);
        self.set(self.last_landed_moves(ab), MOVE_NONE as u16);
        self.set(self.last_hit_by_type(ab), 0);
        self.set(self.last_resulting_moves(ab), MOVE_NONE as u16);
        self.set(self.last_printed_moves(ab), MOVE_NONE as u16);
        self.set(self.last_hit_by(ab), 0xFF);

        self.bm_clear_last_taken_moves();

        let ab = self.bm_ab() as usize;
        let cm = self.battle_struct().choiced_move(ab).addr;
        self.w8(cm, MOVE_NONE as u8);
        self.w8(cm + 1, MOVE_NONE as u8);

        let flags = self.bm_resource_flags();
        self.set(flags.flags(ab), 0);
        self.set(self.current_move(), MOVE_NONE as u16);
        if self.firered() {
            // FireRed has no Arena counter and never clears the AI's move and ability memory.
            return;
        }
        self.set(self.battle_struct().arena_turn_counter(), 0xFF);

        let ab = self.bm_ab();
        self.clear_battler_move_history(ab);
        let ab = self.bm_ab();
        self.clear_battler_ability_history(ab);
    }

    /// The part SwitchInClearSetData and FaintClearSetData share: `lastTakenMove` and
    /// `lastTakenMoveFrom` of gActiveBattler, `palaceFlags`, and the other battlers' entries.
    /// FireRed has no `palaceFlags` and clears `lastTakenMove` of every other battler (the
    /// partner too); Emerald only of the other side's.
    fn bm_clear_last_taken_moves(&mut self) {
        let ab = self.bm_ab() as usize;
        let bs = self.battle_struct();
        self.set(bs.last_taken_move(ab * 2), MOVE_NONE as u8);
        self.set(bs.last_taken_move(ab * 2 + 1), MOVE_NONE as u8);
        for k in 0..8 {
            self.set(bs.last_taken_move_from(ab * 8 + k), 0);
        }

        if self.emerald() {
            self.update(self.battle_struct().palace_flags(), |f| f & !(Self::bm_bit(ab as u8) as u8));
        }

        let mut i = 0u8;
        while i < self.bm_count() {
            let ab = self.bm_ab();
            if i != ab && (self.firered() || self.get_battler_side(i) != self.get_battler_side(ab)) {
                let bs = self.battle_struct();
                self.set(bs.last_taken_move(i as usize * 2), MOVE_NONE as u8);
                self.set(bs.last_taken_move(i as usize * 2 + 1), MOVE_NONE as u8);
            }
            let ab = self.bm_ab() as usize;
            let bs = self.battle_struct();
            self.set(bs.last_taken_move_from(i as usize * 8 + ab * 2), 0);
            self.set(bs.last_taken_move_from(i as usize * 8 + ab * 2 + 1), 0);
            i += 1;
        }
    }

    /// `void FaintClearSetData(void)` (battle_main.c:3264)
    pub fn faint_clear_set_data(&mut self) {
        let ab = self.bm_ab() as usize;
        for i in 0..NUM_BATTLE_STATS as usize {
            self.set(self.battle_mons(ab).stat_stages(i), DEFAULT_STAT_STAGE as i8);
        }

        self.set(self.battle_mons(ab).status2(), 0);
        self.set(self.statuses3(ab), 0);

        let mut i = 0u8;
        while i < self.bm_count() {
            let ab = self.bm_ab();
            let s2 = self.battle_mons(i as usize).status2();
            if self.get(s2) & STATUS2_ESCAPE_PREVENTION != 0 && self.get(self.disable_structs(i as usize).battler_preventing_escape()) == ab {
                self.update(s2, |s| s & !STATUS2_ESCAPE_PREVENTION);
            }
            let inf = Self::bm_bit(ab) << 16;
            if self.get(s2) & inf != 0 {
                self.update(s2, |s| s & !inf);
            }
            if self.get(s2) & STATUS2_WRAPPED != 0 && self.get(self.battle_struct().wrapped_by(i as usize)) == ab {
                self.update(s2, |s| s & !STATUS2_WRAPPED);
            }
            i += 1;
        }

        let ab = self.bm_ab() as usize;
        self.set(self.action_selection_cursor(ab), 0);
        self.set(self.move_selection_cursor(ab), 0);

        let ds_size = DisableStruct::sizeof(self.l) as usize;
        let ptr = self.disable_structs(ab).addr;
        self.memset(ptr, 0, ds_size);

        let p = self.protect_structs(ab);
        self.set(p.protected(), 0);
        self.set(p.endured(), 0);
        self.set(p.no_valid_moves(), 0);
        self.set(p.helping_hand(), 0);
        self.set(p.bounce_move(), 0);
        self.set(p.steal_move(), 0);
        self.set(p.flag0_unknown(), 0);
        self.set(p.prlz_immobility(), 0);
        self.set(p.confusion_self_dmg(), 0);
        self.set(p.target_not_affected(), 0);
        self.set(p.charging_turn(), 0);
        self.set(p.flee_type(), 0);
        self.set(p.used_imprisoned_move(), 0);
        self.set(p.love_immobility(), 0);
        self.set(p.used_disabled_move(), 0);
        self.set(p.used_taunted_move(), 0);
        self.set(p.flag2_unknown(), 0);
        self.set(p.flinch_immobility(), 0);
        self.set(p.not_first_strike(), 0);

        self.set(self.disable_structs(ab).is_first_turn(), 2);

        self.set(self.last_moves(ab), MOVE_NONE as u16);
        self.set(self.last_landed_moves(ab), MOVE_NONE as u16);
        self.set(self.last_hit_by_type(ab), 0);
        self.set(self.last_resulting_moves(ab), MOVE_NONE as u16);
        self.set(self.last_printed_moves(ab), MOVE_NONE as u16);
        self.set(self.last_hit_by(ab), 0xFF);

        let cm = self.battle_struct().choiced_move(ab).addr;
        self.w8(cm, MOVE_NONE as u8);
        self.w8(cm + 1, MOVE_NONE as u8);

        self.bm_clear_last_taken_moves();

        let ab = self.bm_ab() as usize;
        let flags = self.bm_resource_flags();
        self.set(flags.flags(ab), 0);

        let species = self.get(self.battle_mons(ab).species()) as usize;
        let t1 = self.get(self.species_info(species).types(0));
        self.set(self.battle_mons(ab).type1(), t1);
        let ab = self.bm_ab() as usize;
        let species = self.get(self.battle_mons(ab).species()) as usize;
        let t2 = self.get(self.species_info(species).types(1));
        self.set(self.battle_mons(ab).type2(), t2);

        if self.firered() {
            // FireRed never clears the AI's move and ability memory.
            return;
        }
        let ab = self.bm_ab();
        self.clear_battler_move_history(ab);
        let ab = self.bm_ab();
        self.clear_battler_ability_history(ab);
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

    /// FireRed's `static void BattleIntroOpponentSendsOutMonAnimation(void)` (FR battle_main.c:2751;
    /// Emerald's BattleIntroOpponent1/2SendsOutMonAnimation). The intro runs before the snapshot.
    pub fn battle_intro_opponent_sends_out_mon_animation(&mut self) {
        self.unsupported("BattleIntroOpponentSendsOutMonAnimation is not ported")
    }

    /// FireRed's `static void BattleIntroPlayerSendsOutMonAnimation(void)` (FR battle_main.c:2806;
    /// Emerald's BattleIntroPlayer1/2SendsOutMonAnimation). The intro runs before the snapshot.
    pub fn battle_intro_player_sends_out_mon_animation(&mut self) {
        self.unsupported("BattleIntroPlayerSendsOutMonAnimation is not ported")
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
    pub fn try_do_events_before_first_turn(&mut self) {
        let mut effect: u8 = 0;

        if self.get(self.battle_controller_exec_flags()) != 0 {
            return;
        }

        if self.get(self.battle_struct().switch_in_abilities_counter()) == 0 {
            let mut i = 0i32;
            while i < self.bm_count() as i32 {
                self.set(self.battler_by_turn_order(i as usize), i as u8);
                i += 1;
            }
            let mut i = 0i32;
            while i < self.bm_count() as i32 - 1 {
                let mut j = i + 1;
                while j < self.bm_count() as i32 {
                    let b1 = self.get(self.battler_by_turn_order(i as usize));
                    let b2 = self.get(self.battler_by_turn_order(j as usize));
                    if self.get_who_strikes_first(b1, b2, true) != 0 {
                        self.swap_turn_order(i as u8, j as u8);
                    }
                    j += 1;
                }
                i += 1;
            }
        }
        if self.get(self.battle_struct().overworld_weather_done()) == 0
            && self.ability_battle_effects(0, 0, 0, ABILITYEFFECT_SWITCH_IN_WEATHER as u8, 0) != 0
        {
            self.set(self.battle_struct().overworld_weather_done(), 1);
            return;
        }
        // Check all switch in abilities happening from the fastest mon to slowest.
        while self.get(self.battle_struct().switch_in_abilities_counter()) < self.bm_count() {
            let c = self.get(self.battle_struct().switch_in_abilities_counter());
            let b = self.get(self.battler_by_turn_order(c as usize));
            if self.ability_battle_effects(ABILITYEFFECT_ON_SWITCHIN as u8, b, 0, 0, 0) != 0 {
                effect = effect.wrapping_add(1);
            }

            self.update(self.battle_struct().switch_in_abilities_counter(), |c| c.wrapping_add(1));

            if effect != 0 {
                return;
            }
        }
        if self.ability_battle_effects(ABILITYEFFECT_INTIMIDATE1 as u8, 0, 0, 0, 0) != 0 {
            return;
        }
        if self.ability_battle_effects(ABILITYEFFECT_TRACE as u8, 0, 0, 0, 0) != 0 {
            return;
        }
        // Check all switch in items having effect from the fastest mon to slowest.
        while self.get(self.battle_struct().switch_in_items_counter()) < self.bm_count() {
            let c = self.get(self.battle_struct().switch_in_items_counter());
            let b = self.get(self.battler_by_turn_order(c as usize));
            if self.item_battle_effects(ITEMEFFECT_ON_SWITCH_IN as u8, b, false) != 0 {
                effect = effect.wrapping_add(1);
            }

            self.update(self.battle_struct().switch_in_items_counter(), |c| c.wrapping_add(1));

            if effect != 0 {
                return;
            }
        }
        for i in 0..MAX_BATTLERS_COUNT as usize {
            self.set(self.battle_struct().mon_to_switch_into_id(i), PARTY_SIZE as u8);
            self.set(self.chosen_action_by_battler(i), B_ACTION_NONE as u8);
            self.set(self.chosen_move_by_battler(i), MOVE_NONE as u16);
        }
        self.turn_values_clean_up(false);
        self.special_statuses_clear();
        let abf = self.get(self.absent_battler_flags());
        self.set(self.battle_struct().absent_battler_flags(), abf);
        // BattlePutTextOnWindow(gText_EmptyString3, B_WIN_MSG); // display
        self.set_main_func("HandleTurnActionSelectionState");
        self.reset_sent_pokes_to_opponent_value();

        for i in 0..BATTLE_COMMUNICATION_ENTRIES_COUNT as usize {
            self.set(self.battle_communication(i), 0);
        }

        let mut i = 0u8;
        while i < self.bm_count() {
            self.update(self.battle_mons(i as usize).status2(), |s| s & !STATUS2_FLINCHED);
            i += 1;
        }

        let bs = self.battle_struct();
        self.set(bs.turn_effects_tracker(), 0);
        self.set(bs.turn_effects_battler_id(), 0);
        self.set(bs.wish_perish_song_state(), 0);
        self.set(bs.wish_perish_song_battler_id(), 0);
        self.set(self.battle_scripting().moveend_state(), 0);
        let bs = self.battle_struct();
        self.set(bs.fainted_actions_state(), 0);
        self.set(bs.turn_counters_tracker(), 0);
        self.set(self.move_result_flags(), 0);

        let r = self.random("TryDoEventsBeforeFirstTurn");
        self.set(self.random_turn_number(), r);

        if self.bm_flags() & self.bm_em(em::BATTLE_TYPE_ARENA) != 0 {
            // StopCryAndClearCrySongs(); BattleScriptExecute(BattleScript_ArenaTurnBeginning);
            self.unsupported("TryDoEventsBeforeFirstTurn: Battle Arena");
        }
    }

    /// `static void HandleEndTurn_ContinueBattle(void)` (battle_main.c:3908)
    pub fn handle_end_turn_continue_battle(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            self.set_main_func("BattleTurnPassed");
            for i in 0..BATTLE_COMMUNICATION_ENTRIES_COUNT as usize {
                self.set(self.battle_communication(i), 0);
            }
            let mut i = 0u8;
            while i < self.bm_count() {
                self.update(self.battle_mons(i as usize).status2(), |s| s & !STATUS2_FLINCHED);
                if self.get(self.battle_mons(i as usize).status1()) & STATUS1_SLEEP != 0
                    && self.get(self.battle_mons(i as usize).status2()) & STATUS2_MULTIPLETURNS != 0
                {
                    self.cancel_multi_turn_moves(i);
                }
                i += 1;
            }
            let bs = self.battle_struct();
            self.set(bs.turn_effects_tracker(), 0);
            self.set(bs.turn_effects_battler_id(), 0);
            self.set(bs.wish_perish_song_state(), 0);
            self.set(bs.wish_perish_song_battler_id(), 0);
            self.set(bs.turn_counters_tracker(), 0);
            self.set(self.move_result_flags(), 0);
        }
    }

    /// `void BattleTurnPassed(void)` (battle_main.c:3932)
    pub fn battle_turn_passed(&mut self) {
        self.turn_values_clean_up(true);
        if self.get(self.battle_outcome()) == 0 {
            if self.do_field_end_turn_effects() != 0 {
                return;
            }
            if self.do_battler_end_turn_effects() != 0 {
                return;
            }
        }
        if self.handle_fainted_mon_actions() {
            return;
        }
        self.set(self.battle_struct().fainted_actions_state(), 0);
        if self.handle_wish_perish_song_on_turn_end() {
            return;
        }

        self.turn_values_clean_up(false);
        self.update(self.hit_marker(), |h| h & !HITMARKER_NO_ATTACKSTRING);
        self.update(self.hit_marker(), |h| h & !HITMARKER_UNABLE_TO_USE_MOVE);
        self.update(self.hit_marker(), |h| h & !HITMARKER_PLAYER_FAINTED);
        self.update(self.hit_marker(), |h| h & !HITMARKER_PASSIVE_DAMAGE);
        let sc = self.battle_scripting();
        self.set(sc.anim_turn(), 0);
        self.set(sc.anim_targets_hit(), 0);
        self.set(sc.moveend_state(), 0);
        self.set(self.battle_move_damage(), 0);
        self.set(self.move_result_flags(), 0);

        for i in 0..5 {
            self.set(self.battle_communication(i), 0);
        }

        if self.get(self.battle_outcome()) != 0 {
            self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
            self.set_main_func("RunTurnActionsFunctions");
            return;
        }

        if self.get(self.battle_results().battle_turn_counter()) < 0xFF {
            self.update(self.battle_results().battle_turn_counter(), |c| c.wrapping_add(1));
            if self.emerald() {
                self.update(self.battle_struct().arena_turn_counter(), |c| c.wrapping_add(1));
            }
        }

        let mut i = 0u8;
        while i < self.bm_count() {
            self.set(self.chosen_action_by_battler(i as usize), B_ACTION_NONE as u8);
            self.set(self.chosen_move_by_battler(i as usize), MOVE_NONE as u16);
            i += 1;
        }

        for i in 0..MAX_BATTLERS_COUNT as usize {
            self.set(self.battle_struct().mon_to_switch_into_id(i), PARTY_SIZE as u8);
        }

        let abf = self.get(self.absent_battler_flags());
        self.set(self.battle_struct().absent_battler_flags(), abf);
        // BattlePutTextOnWindow(gText_EmptyString3, B_WIN_MSG); // display
        self.set_main_func("HandleTurnActionSelectionState");
        let r = self.random("BattleTurnPassed");
        self.set(self.random_turn_number(), r);

        if self.firered() {
            return;
        }
        if self.bm_flags() & em::BATTLE_TYPE_PALACE != 0 {
            // BattleScriptExecute(BattleScript_PalacePrintFlavorText);
            self.unsupported("BattleTurnPassed: Battle Palace");
        } else if self.bm_flags() & em::BATTLE_TYPE_ARENA != 0 && self.get(self.battle_struct().arena_turn_counter()) == 0 {
            // BattleScriptExecute(BattleScript_ArenaTurnBeginning);
            self.unsupported("BattleTurnPassed: Battle Arena");
        }
    }

    /// `u8 IsRunningFromBattleImpossible(void)` (battle_main.c:3997)
    pub fn is_running_from_battle_impossible(&mut self) -> u8 {
        let hold_effect: u8;

        let ab = self.bm_ab();
        let item = self.get(self.battle_mons(ab as usize).item());
        if item == ITEM_ENIGMA_BERRY as u16 {
            hold_effect = self.get(self.enigma_berries(ab as usize).hold_effect());
        } else {
            hold_effect = self.item_id_get_hold_effect(item);
        }

        let ab = self.bm_ab();
        self.set(self.potential_item_effect_battler(), ab);

        if hold_effect == HOLD_EFFECT_CAN_ALWAYS_RUN as u8 {
            return BATTLE_RUN_SUCCESS as u8;
        }
        if self.bm_flags() & BATTLE_TYPE_LINK != 0 {
            return BATTLE_RUN_SUCCESS as u8;
        }
        if self.get(self.battle_mons(ab as usize).ability()) == ABILITY_RUN_AWAY as u8 {
            return BATTLE_RUN_SUCCESS as u8;
        }

        let side = self.get_battler_side(ab);

        let mut i = 0u8;
        while i < self.bm_count() {
            if side != self.get_battler_side(i) && self.get(self.battle_mons(i as usize).ability()) == ABILITY_SHADOW_TAG as u8 {
                self.set(self.battle_scripting().battler(), i);
                let a = self.get(self.battle_mons(i as usize).ability());
                self.set(self.last_used_ability(), a);
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_PREVENTS_ESCAPE as u8);
                return BATTLE_RUN_FAILURE as u8;
            }
            let ab = self.bm_ab();
            if side != self.get_battler_side(i)
                && self.get(self.battle_mons(ab as usize).ability()) != ABILITY_LEVITATE as u8
                && !self.bm_is_of_type(ab, TYPE_FLYING)
                && self.get(self.battle_mons(i as usize).ability()) == ABILITY_ARENA_TRAP as u8
            {
                self.set(self.battle_scripting().battler(), i);
                let a = self.get(self.battle_mons(i as usize).ability());
                self.set(self.last_used_ability(), a);
                self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_PREVENTS_ESCAPE as u8);
                return BATTLE_RUN_FAILURE as u8;
            }
            i += 1;
        }
        let ab = self.bm_ab();
        let i = self.ability_battle_effects(ABILITYEFFECT_CHECK_FIELD_EXCEPT_BATTLER as u8, ab, ABILITY_MAGNET_PULL as u8, 0, 0) as i32;
        if i != 0 && self.bm_is_of_type(self.bm_ab(), TYPE_STEEL) {
            self.set(self.battle_scripting().battler(), (i - 1) as u8);
            let a = self.get(self.battle_mons((i - 1) as usize).ability());
            self.set(self.last_used_ability(), a);
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_PREVENTS_ESCAPE as u8);
            return BATTLE_RUN_FAILURE as u8;
        }
        let ab = self.bm_ab() as usize;
        if (self.get(self.battle_mons(ab).status2()) & (STATUS2_ESCAPE_PREVENTION | STATUS2_WRAPPED)) != 0
            || (self.get(self.statuses3(ab)) & STATUS3_ROOTED) != 0
        {
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_CANT_ESCAPE as u8);
            return BATTLE_RUN_FORBIDDEN as u8;
        }
        if self.bm_flags() & BATTLE_TYPE_FIRST_BATTLE != 0 {
            self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), B_MSG_DONT_LEAVE_BIRCH as u8);
            return BATTLE_RUN_FORBIDDEN as u8;
        }
        BATTLE_RUN_SUCCESS as u8
    }

    /// `void SwitchPartyOrder(u8 battler)` (battle_main.c:4062)
    pub fn switch_party_order(&mut self, battler: u8) {
        let order = self.sym_addr("gBattlePartyCurrentOrder");
        let n = (PARTY_SIZE / 2) as usize; // ARRAY_COUNT(gBattlePartyCurrentOrder)

        for i in 0..n {
            let v = self.get(self.battle_struct().battler_party_orders(0, battler as usize * 3 + i));
            self.w8(order + i as u32, v);
        }

        let pi = self.get(self.battler_party_indexes(battler as usize)) as u8;
        let party_id1 = self.get_party_id_from_battle_party_id(pi);
        let to = self.get(self.battle_struct().mon_to_switch_into_id(battler as usize));
        let party_id2 = self.get_party_id_from_battle_party_id(to);
        self.switch_party_mon_slots(party_id1, party_id2);

        if self.bm_flags() & BATTLE_TYPE_DOUBLE != 0 {
            for i in 0..n {
                let v = self.r8(order + i as u32);
                self.set(self.battle_struct().battler_party_orders(0, battler as usize * 3 + i), v);
                let v = self.r8(order + i as u32);
                let partner = (battler ^ BIT_FLANK as u8) as usize;
                self.set(self.battle_struct().battler_party_orders(0, partner * 3 + i), v);
            }
        } else {
            for i in 0..n {
                let v = self.r8(order + i as u32);
                self.set(self.battle_struct().battler_party_orders(0, battler as usize * 3 + i), v);
            }
        }
    }

    /// `static void HandleTurnActionSelectionState(void)` (battle_main.c:4105)
    pub fn handle_turn_action_selection_state(&mut self) {
        if self.firered() {
            return self.handle_turn_action_selection_state_fr();
        }
        let mut i: i32;
        let comm = |s: &Self, b: u8| s.battle_communication(b as usize);
        let buf_b = |s: &Self, b: u8, k: usize| s.get(s.battle_buffer_b(b as usize, k));

        self.set(self.battle_communication(ACTIONS_CONFIRMED_COUNT as usize), 0);
        self.set(self.active_battler(), 0);
        while self.bm_ab() < self.bm_count() {
            let position = self.get_battler_position(self.bm_ab());
            match self.get(comm(self, self.bm_ab())) {
                STATE_TURN_START_RECORD => {
                    // Recorded battle related action on start of every turn.
                    self.recorded_battle_copy_battler_moves();
                    self.set(comm(self, self.bm_ab()), STATE_BEFORE_ACTION_CHOSEN);
                }
                STATE_BEFORE_ACTION_CHOSEN => {
                    // Choose an action.
                    self.set(self.battle_struct().mon_to_switch_into_id(self.bm_ab() as usize), PARTY_SIZE as u8);
                    if self.bm_flags() & BATTLE_TYPE_MULTI != 0
                        || (position as u32 & BIT_FLANK) == B_FLANK_LEFT
                        || {
                            let p = self.get_battler_at_position(position ^ BIT_FLANK as u8);
                            self.get(self.battle_struct().absent_battler_flags()) as u32 & Self::bm_bit(p) != 0
                        }
                        || {
                            let p = self.get_battler_at_position(position ^ BIT_FLANK as u8);
                            self.get(comm(self, p)) == STATE_WAIT_ACTION_CONFIRMED
                        }
                    {
                        if self.get(self.battle_struct().absent_battler_flags()) as u32 & Self::bm_bit(self.bm_ab()) != 0 {
                            self.set(self.chosen_action_by_battler(self.bm_ab() as usize), B_ACTION_NOTHING_FAINTED as u8);
                            if self.bm_flags() & BATTLE_TYPE_MULTI == 0 {
                                self.set(comm(self, self.bm_ab()), STATE_WAIT_ACTION_CONFIRMED);
                            } else {
                                self.set(comm(self, self.bm_ab()), STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                            }
                        } else if self.get(self.battle_mons(self.bm_ab() as usize).status2()) & STATUS2_MULTIPLETURNS != 0
                            || self.get(self.battle_mons(self.bm_ab() as usize).status2()) & STATUS2_RECHARGE != 0
                        {
                            self.set(self.chosen_action_by_battler(self.bm_ab() as usize), B_ACTION_USE_MOVE as u8);
                            self.set(comm(self, self.bm_ab()), STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                        } else {
                            let action = self.get(self.chosen_action_by_battler(0));
                            let item = buf_b(self, 0, 1) as u16 | ((buf_b(self, 0, 2) as u16) << 8);
                            self.btl_controller_emit_choose_action(BUFFER_A as u8, action, item);
                            self.mark_battler_for_controller_exec(self.bm_ab());
                            self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                        }
                    }
                }
                STATE_WAIT_ACTION_CHOSEN => {
                    // Try to perform an action.
                    if !self.bm_exec_busy(self.bm_ab()) {
                        let ab = self.bm_ab();
                        self.recorded_battle_set_battler_action(ab, buf_b(self, ab, 1));
                        let ab = self.bm_ab();
                        self.set(self.chosen_action_by_battler(ab as usize), buf_b(self, ab, 1));

                        match buf_b(self, self.bm_ab(), 1) as u32 {
                            B_ACTION_USE_MOVE => {
                                if self.are_all_moves_unusable() {
                                    let ab = self.bm_ab();
                                    self.set(comm(self, ab), STATE_SELECTION_SCRIPT);
                                    self.set(self.battle_struct().selection_script_finished(ab as usize), 0);
                                    self.set(self.battle_struct().state_id_after_sel_script(ab as usize), STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                                    self.set(self.battle_struct().move_target(ab as usize), buf_b(self, ab, 3));
                                    return;
                                } else if self.get(self.disable_structs(self.bm_ab() as usize).encored_move()) != 0 {
                                    let ab = self.bm_ab() as usize;
                                    let em_move = self.get(self.disable_structs(ab).encored_move());
                                    self.set(self.chosen_move_by_battler(ab), em_move);
                                    let pos = self.get(self.disable_structs(ab).encored_move_pos());
                                    self.set(self.battle_struct().chosen_move_positions(ab), pos);
                                    self.set(comm(self, ab as u8), STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                                    return;
                                } else {
                                    let mi = self.tmp(ChooseMoveStruct::sizeof(self.l) as usize);
                                    let move_info = ChooseMoveStruct::at(mi, self.l);
                                    let ab = self.bm_ab() as usize;
                                    let bm = self.battle_mons(ab);
                                    self.set(move_info.species(), self.get(bm.species()));
                                    self.set(move_info.mon_type1(), self.get(bm.type1()));
                                    self.set(move_info.mon_type2(), self.get(bm.type2()));

                                    for k in 0..MAX_MON_MOVES as usize {
                                        let bm = self.battle_mons(self.bm_ab() as usize);
                                        self.set(move_info.moves(k), self.get(bm.moves(k)));
                                        self.set(move_info.current_pp(k), self.get(bm.pp(k)));
                                        let mv = self.get(bm.moves(k));
                                        let bonuses = self.get(bm.pp_bonuses());
                                        let max = self.calculate_pp_with_bonus(mv, bonuses, k as u8);
                                        self.set(move_info.max_pp(k), max);
                                    }

                                    let double = self.bm_flags() & BATTLE_TYPE_DOUBLE != 0;
                                    self.btl_controller_emit_choose_move(BUFFER_A as u8, double, false, mi);
                                    self.mark_battler_for_controller_exec(self.bm_ab());
                                }
                            }
                            B_ACTION_USE_ITEM => {
                                if self.bm_flags()
                                    & (BATTLE_TYPE_LINK
                                        | em::BATTLE_TYPE_FRONTIER_NO_PYRAMID
                                        | BATTLE_TYPE_EREADER_TRAINER
                                        | em::BATTLE_TYPE_RECORDED_LINK)
                                    != 0
                                {
                                    self.recorded_battle_clear_battler_action(self.bm_ab(), 1);
                                    let ab = self.bm_ab();
                                    let s = self.sym_addr("BattleScript_ActionSelectionItemsCantBeUsed");
                                    self.set(self.selection_battle_scripts(ab as usize), s);
                                    self.bm_start_selection_script(STATE_SELECTION_SCRIPT, STATE_BEFORE_ACTION_CHOSEN);
                                    return;
                                } else {
                                    let orders = self.battle_struct().battler_party_orders(self.bm_ab() as usize, 0).addr;
                                    self.btl_controller_emit_choose_item(BUFFER_A as u8, orders);
                                    self.mark_battler_for_controller_exec(self.bm_ab());
                                }
                            }
                            B_ACTION_SWITCH => {
                                let ab = self.bm_ab() as usize;
                                let pi = self.get(self.battler_party_indexes(ab)) as u8;
                                self.set(self.battle_struct().battler_party_indexes(ab), pi);
                                let orders = |s: &Self| s.battle_struct().battler_party_orders(s.bm_ab() as usize, 0).addr;
                                if self.get(self.battle_mons(ab).status2()) & (STATUS2_WRAPPED | STATUS2_ESCAPE_PREVENTION) != 0
                                    || self.bm_flags() & em::BATTLE_TYPE_ARENA != 0
                                    || self.get(self.statuses3(ab)) & STATUS3_ROOTED != 0
                                {
                                    let o = orders(self);
                                    self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CANT_SWITCH as u8, PARTY_SIZE as u8, ABILITY_NONE as u8, o);
                                } else if {
                                    // i = ABILITY_ON_OPPOSING_FIELD(gActiveBattler, ABILITY_SHADOW_TAG)
                                    i = self.ability_battle_effects(ABILITYEFFECT_CHECK_OTHER_SIDE as u8, self.bm_ab(), ABILITY_SHADOW_TAG as u8, 0, 0) as i32;
                                    i != 0
                                } || {
                                    i = self.ability_battle_effects(ABILITYEFFECT_CHECK_OTHER_SIDE as u8, self.bm_ab(), ABILITY_ARENA_TRAP as u8, 0, 0) as i32;
                                    i != 0
                                        && !self.bm_is_of_type(self.bm_ab(), TYPE_FLYING)
                                        && self.get(self.battle_mons(self.bm_ab() as usize).ability()) != ABILITY_LEVITATE as u8
                                } || {
                                    i = self.ability_battle_effects(
                                        ABILITYEFFECT_CHECK_FIELD_EXCEPT_BATTLER as u8,
                                        self.bm_ab(),
                                        ABILITY_MAGNET_PULL as u8,
                                        0,
                                        0,
                                    ) as i32;
                                    i != 0 && self.bm_is_of_type(self.bm_ab(), TYPE_STEEL)
                                } {
                                    let case_id = (((i - 1) << 4) | PARTY_ACTION_ABILITY_PREVENTS as i32) as u8;
                                    let a = self.get(self.last_used_ability());
                                    let o = orders(self);
                                    self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, case_id, PARTY_SIZE as u8, a, o);
                                } else {
                                    let ab = self.bm_ab();
                                    if ab == 2 && self.get(self.chosen_action_by_battler(0)) == B_ACTION_SWITCH as u8 {
                                        let slot = self.get(self.battle_struct().mon_to_switch_into_id(0));
                                        let o = orders(self);
                                        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CHOOSE_MON as u8, slot, ABILITY_NONE as u8, o);
                                    } else if ab == 3 && self.get(self.chosen_action_by_battler(1)) == B_ACTION_SWITCH as u8 {
                                        let slot = self.get(self.battle_struct().mon_to_switch_into_id(1));
                                        let o = orders(self);
                                        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CHOOSE_MON as u8, slot, ABILITY_NONE as u8, o);
                                    } else {
                                        let o = orders(self);
                                        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CHOOSE_MON as u8, PARTY_SIZE as u8, ABILITY_NONE as u8, o);
                                    }
                                }
                                self.mark_battler_for_controller_exec(self.bm_ab());
                            }
                            B_ACTION_SAFARI_BALL => {
                                if self.is_player_party_and_pokemon_storage_full() {
                                    let ab = self.bm_ab();
                                    let s = self.sym_addr("BattleScript_PrintFullBox");
                                    self.set(self.selection_battle_scripts(ab as usize), s);
                                    self.bm_start_selection_script(STATE_SELECTION_SCRIPT, STATE_BEFORE_ACTION_CHOSEN);
                                    return;
                                }
                            }
                            em::B_ACTION_SAFARI_POKEBLOCK => {
                                let orders = self.battle_struct().battler_party_orders(self.bm_ab() as usize, 0).addr;
                                self.btl_controller_emit_choose_item(BUFFER_A as u8, orders);
                                self.mark_battler_for_controller_exec(self.bm_ab());
                            }
                            B_ACTION_CANCEL_PARTNER => {
                                let partner = |s: &mut Self| {
                                    let pos = s.get_battler_position(s.bm_ab());
                                    s.get_battler_at_position(pos ^ BIT_FLANK as u8)
                                };
                                self.set(comm(self, self.bm_ab()), STATE_WAIT_SET_BEFORE_ACTION);
                                let p = partner(self);
                                self.set(comm(self, p), STATE_BEFORE_ACTION_CHOSEN);
                                self.recorded_battle_clear_battler_action(self.bm_ab(), 1);
                                let p = partner(self);
                                let p2 = partner(self);
                                if self.get(self.battle_mons(p as usize).status2()) & STATUS2_MULTIPLETURNS != 0
                                    || self.get(self.battle_mons(p2 as usize).status2()) & STATUS2_RECHARGE != 0
                                {
                                    self.btl_controller_emit_end_bounce_effect(BUFFER_A as u8);
                                    self.mark_battler_for_controller_exec(self.bm_ab());
                                    return;
                                } else if {
                                    let p = partner(self);
                                    self.get(self.chosen_action_by_battler(p as usize)) == B_ACTION_SWITCH as u8
                                } {
                                    let p = partner(self);
                                    self.recorded_battle_clear_battler_action(p, 2);
                                } else if {
                                    let p = partner(self);
                                    self.get(self.chosen_action_by_battler(p as usize)) == B_ACTION_RUN as u8
                                } {
                                    let p = partner(self);
                                    self.recorded_battle_clear_battler_action(p, 1);
                                } else if {
                                    let p = partner(self);
                                    self.get(self.chosen_action_by_battler(p as usize)) == B_ACTION_USE_MOVE as u8 && {
                                        let p = partner(self);
                                        self.get(self.protect_structs(p as usize).no_valid_moves()) != 0 || {
                                            let p = partner(self);
                                            self.get(self.disable_structs(p as usize).encored_move()) != 0
                                        }
                                    }
                                } {
                                    let p = partner(self);
                                    self.recorded_battle_clear_battler_action(p, 1);
                                } else if self.bm_flags() & em::BATTLE_TYPE_PALACE != 0 && {
                                    let p = partner(self);
                                    self.get(self.chosen_action_by_battler(p as usize)) == B_ACTION_USE_MOVE as u8
                                } {
                                    // gRngValue = gBattlePalaceMoveSelectionRngValue;
                                    self.unsupported("HandleTurnActionSelectionState: Battle Palace");
                                } else {
                                    let p = partner(self);
                                    self.recorded_battle_clear_battler_action(p, 3);
                                }
                                self.btl_controller_emit_end_bounce_effect(BUFFER_A as u8);
                                self.mark_battler_for_controller_exec(self.bm_ab());
                                return;
                            }
                            _ => {}
                        }

                        let flags = self.bm_flags();
                        if flags & BATTLE_TYPE_TRAINER != 0
                            && flags & (em::BATTLE_TYPE_FRONTIER | em::BATTLE_TYPE_TRAINER_HILL) != 0
                            && buf_b(self, self.bm_ab(), 1) == B_ACTION_RUN as u8
                        {
                            let ab = self.bm_ab();
                            let s = self.sym_addr("BattleScript_AskIfWantsToForfeitMatch");
                            self.set(self.selection_battle_scripts(ab as usize), s);
                            self.bm_start_selection_script(STATE_SELECTION_SCRIPT_MAY_RUN, STATE_BEFORE_ACTION_CHOSEN);
                            return;
                        } else if flags & BATTLE_TYPE_TRAINER != 0
                            && flags & (BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) == 0
                            && buf_b(self, self.bm_ab(), 1) == B_ACTION_RUN as u8
                        {
                            let s = self.sym_addr("BattleScript_PrintCantRunFromTrainer");
                            self.battle_script_execute(s);
                            self.set(comm(self, self.bm_ab()), STATE_BEFORE_ACTION_CHOSEN);
                        } else if self.is_running_from_battle_impossible() != BATTLE_RUN_SUCCESS as u8
                            && buf_b(self, self.bm_ab(), 1) == B_ACTION_RUN as u8
                        {
                            let ab = self.bm_ab();
                            let s = self.sym_addr("BattleScript_PrintCantEscapeFromBattle");
                            self.set(self.selection_battle_scripts(ab as usize), s);
                            self.bm_start_selection_script(STATE_SELECTION_SCRIPT, STATE_BEFORE_ACTION_CHOSEN);
                            return;
                        } else {
                            self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                        }
                    }
                }
                STATE_WAIT_ACTION_CASE_CHOSEN => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        match self.get(self.chosen_action_by_battler(self.bm_ab() as usize)) as u32 {
                            B_ACTION_USE_MOVE => match buf_b(self, self.bm_ab(), 1) {
                                3..=9 => {
                                    let ab = self.bm_ab();
                                    self.set(self.chosen_action_by_battler(ab as usize), buf_b(self, ab, 1));
                                    return;
                                }
                                15 => {
                                    self.set(self.chosen_action_by_battler(self.bm_ab() as usize), B_ACTION_SWITCH as u8);
                                    self.update_battler_party_orders_on_switch();
                                    return;
                                }
                                _ => {
                                    self.recorded_battle_check_moveset_changes(B_RECORD_MODE_PLAYBACK);
                                    let ab = self.bm_ab();
                                    if (buf_b(self, ab, 2) as u32 | ((buf_b(self, ab, 3) as u32) << 8)) == 0xFFFF {
                                        self.set(comm(self, ab), STATE_BEFORE_ACTION_CHOSEN);
                                        self.recorded_battle_clear_battler_action(self.bm_ab(), 1);
                                    } else if self.try_set_cant_select_move_battle_script() != 0 {
                                        self.recorded_battle_clear_battler_action(self.bm_ab(), 1);
                                        let ab = self.bm_ab();
                                        self.set(comm(self, ab), STATE_SELECTION_SCRIPT);
                                        self.set(self.battle_struct().selection_script_finished(ab as usize), 0);
                                        self.set(self.battle_buffer_b(ab as usize, 1), B_ACTION_USE_MOVE as u8);
                                        self.set(self.battle_struct().state_id_after_sel_script(ab as usize), STATE_WAIT_ACTION_CHOSEN);
                                        return;
                                    } else {
                                        if self.bm_flags() & em::BATTLE_TYPE_PALACE == 0 {
                                            let ab = self.bm_ab();
                                            self.recorded_battle_set_battler_action(ab, buf_b(self, ab, 2));
                                            let ab = self.bm_ab();
                                            self.recorded_battle_set_battler_action(ab, buf_b(self, ab, 3));
                                        }
                                        let ab = self.bm_ab();
                                        self.set(self.battle_struct().chosen_move_positions(ab as usize), buf_b(self, ab, 2));
                                        let pos = self.get(self.battle_struct().chosen_move_positions(ab as usize));
                                        let mv = self.get(self.battle_mons(ab as usize).moves(pos as usize));
                                        self.set(self.chosen_move_by_battler(ab as usize), mv);
                                        self.set(self.battle_struct().move_target(ab as usize), buf_b(self, ab, 3));
                                        self.update(comm(self, ab), |c| c.wrapping_add(1));
                                    }
                                }
                            },
                            B_ACTION_USE_ITEM => {
                                let ab = self.bm_ab();
                                let item = buf_b(self, ab, 1) as u16 | ((buf_b(self, ab, 2) as u16) << 8);
                                if item == 0 {
                                    self.set(comm(self, ab), STATE_BEFORE_ACTION_CHOSEN);
                                } else {
                                    self.set(self.last_used_item(), item);
                                    self.update(comm(self, ab), |c| c.wrapping_add(1));
                                }
                            }
                            B_ACTION_SWITCH => {
                                if buf_b(self, self.bm_ab(), 1) == PARTY_SIZE as u8 {
                                    self.set(comm(self, self.bm_ab()), STATE_BEFORE_ACTION_CHOSEN);
                                    self.recorded_battle_clear_battler_action(self.bm_ab(), 1);
                                } else {
                                    self.update_battler_party_orders_on_switch();
                                    self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                                }
                            }
                            B_ACTION_RUN => {
                                self.update(self.hit_marker(), |h| h | HITMARKER_RUN);
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            B_ACTION_SAFARI_WATCH_CAREFULLY => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            B_ACTION_SAFARI_BALL => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            em::B_ACTION_SAFARI_POKEBLOCK => {
                                let ab = self.bm_ab();
                                if (buf_b(self, ab, 1) as u32 | ((buf_b(self, ab, 2) as u32) << 8)) != 0 {
                                    self.update(comm(self, ab), |c| c.wrapping_add(1));
                                } else {
                                    self.set(comm(self, ab), STATE_BEFORE_ACTION_CHOSEN);
                                }
                            }
                            B_ACTION_SAFARI_GO_NEAR => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            B_ACTION_SAFARI_RUN => {
                                self.update(self.hit_marker(), |h| h | HITMARKER_RUN);
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            em::B_ACTION_WALLY_THROW => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            _ => {}
                        }
                    }
                }
                STATE_WAIT_ACTION_CONFIRMED_STANDBY => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        i = if self.all_at_action_confirmed() { 1 } else { 0 };

                        let flags = self.bm_flags();
                        if (flags & BATTLE_TYPE_MULTI != 0 || flags & BATTLE_TYPE_DOUBLE == 0)
                            || (position as u32 & BIT_FLANK) != B_FLANK_LEFT
                            || {
                                let p = self.get_battler_at_position(position ^ BIT_FLANK as u8);
                                self.get(self.battle_struct().absent_battler_flags()) as u32 & Self::bm_bit(p) != 0
                            }
                        {
                            self.btl_controller_emit_link_standby_msg(BUFFER_A as u8, LINK_STANDBY_MSG_STOP_BOUNCE as u8, i != 0);
                        } else {
                            self.btl_controller_emit_link_standby_msg(BUFFER_A as u8, LINK_STANDBY_STOP_BOUNCE_ONLY as u8, i != 0);
                        }
                        self.mark_battler_for_controller_exec(self.bm_ab());
                        self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                    }
                }
                STATE_WAIT_ACTION_CONFIRMED => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        self.update(self.battle_communication(ACTIONS_CONFIRMED_COUNT as usize), |c| c.wrapping_add(1));
                    }
                }
                STATE_SELECTION_SCRIPT => {
                    let ab = self.bm_ab();
                    if self.get(self.battle_struct().selection_script_finished(ab as usize)) != 0 {
                        let st = self.get(self.battle_struct().state_id_after_sel_script(ab as usize));
                        self.set(comm(self, ab), st);
                    } else {
                        self.bm_run_selection_script();
                    }
                }
                STATE_WAIT_SET_BEFORE_ACTION => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        self.set(comm(self, self.bm_ab()), STATE_BEFORE_ACTION_CHOSEN);
                    }
                }
                STATE_SELECTION_SCRIPT_MAY_RUN => {
                    let ab = self.bm_ab();
                    if self.get(self.battle_struct().selection_script_finished(ab as usize)) != 0 {
                        if buf_b(self, ab, 1) == B_ACTION_NOTHING_FAINTED as u8 {
                            self.update(self.hit_marker(), |h| h | HITMARKER_RUN);
                            self.set(self.chosen_action_by_battler(ab as usize), B_ACTION_RUN as u8);
                            self.set(comm(self, ab), STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                        } else {
                            self.recorded_battle_clear_battler_action(ab, 1);
                            let ab = self.bm_ab();
                            let st = self.get(self.battle_struct().state_id_after_sel_script(ab as usize));
                            self.set(comm(self, ab), st);
                        }
                    } else {
                        self.bm_run_selection_script();
                    }
                }
                _ => {}
            }
            let ab = self.bm_ab();
            self.set(self.active_battler(), ab.wrapping_add(1));
        }

        // Check if everyone chose actions.
        if self.get(self.battle_communication(ACTIONS_CONFIRMED_COUNT as usize)) == self.bm_count() {
            self.recorded_battle_check_moveset_changes(B_RECORD_MODE_RECORDING);
            self.set_main_func("SetActionsAndBattlersTurnOrder");

            if self.bm_flags() & em::BATTLE_TYPE_INGAME_PARTNER != 0 {
                let mut i = 0u8;
                while i < self.bm_count() {
                    if self.get(self.chosen_action_by_battler(i as usize)) == B_ACTION_SWITCH as u8 {
                        let to = self.get(self.battle_struct().mon_to_switch_into_id(i as usize));
                        self.switch_party_order_in_game_multi(i, to);
                    }
                    i += 1;
                }
            }
        }
    }

    /// FireRed's `static void HandleTurnActionSelectionState(void)` (FR battle_main.c:3096): its
    /// own state numbers, no recorded battles, no Palace/Arena/Frontier branches, the Safari bait
    /// and the Old Man's throw.
    fn handle_turn_action_selection_state_fr(&mut self) {
        let mut i: i32;
        let comm = |s: &Self, b: u8| s.battle_communication(b as usize);
        let buf_b = |s: &Self, b: u8, k: usize| s.get(s.battle_buffer_b(b as usize, k));

        self.set(self.battle_communication(ACTIONS_CONFIRMED_COUNT as usize), 0);
        self.set(self.active_battler(), 0);
        while self.bm_ab() < self.bm_count() {
            let position = self.get_battler_position(self.bm_ab());
            match self.get(comm(self, self.bm_ab())) {
                FR_STATE_BEFORE_ACTION_CHOSEN => {
                    // Choose an action.
                    self.set(self.battle_struct().mon_to_switch_into_id(self.bm_ab() as usize), PARTY_SIZE as u8);
                    if self.bm_flags() & BATTLE_TYPE_MULTI != 0
                        || (position as u32 & BIT_FLANK) == B_FLANK_LEFT
                        || {
                            let p = self.get_battler_at_position(position ^ BIT_FLANK as u8);
                            self.get(self.battle_struct().absent_battler_flags()) as u32 & Self::bm_bit(p) != 0
                        }
                        || {
                            let p = self.get_battler_at_position(position ^ BIT_FLANK as u8);
                            self.get(comm(self, p)) == FR_STATE_WAIT_ACTION_CONFIRMED
                        }
                    {
                        if self.get(self.battle_struct().absent_battler_flags()) as u32 & Self::bm_bit(self.bm_ab()) != 0 {
                            self.set(self.chosen_action_by_battler(self.bm_ab() as usize), B_ACTION_NOTHING_FAINTED as u8);
                            if self.bm_flags() & BATTLE_TYPE_MULTI == 0 {
                                self.set(comm(self, self.bm_ab()), FR_STATE_WAIT_ACTION_CONFIRMED);
                            } else {
                                self.set(comm(self, self.bm_ab()), FR_STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                            }
                        } else if self.get(self.battle_mons(self.bm_ab() as usize).status2()) & STATUS2_MULTIPLETURNS != 0
                            || self.get(self.battle_mons(self.bm_ab() as usize).status2()) & STATUS2_RECHARGE != 0
                        {
                            self.set(self.chosen_action_by_battler(self.bm_ab() as usize), B_ACTION_USE_MOVE as u8);
                            self.set(comm(self, self.bm_ab()), FR_STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                        } else {
                            let action = self.get(self.chosen_action_by_battler(0));
                            let item = buf_b(self, 0, 1) as u16 | ((buf_b(self, 0, 2) as u16) << 8);
                            self.btl_controller_emit_choose_action(BUFFER_A as u8, action, item);
                            self.mark_battler_for_controller_exec(self.bm_ab());
                            self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                        }
                    }
                }
                FR_STATE_WAIT_ACTION_CHOSEN => {
                    // Try to perform an action.
                    if !self.bm_exec_busy(self.bm_ab()) {
                        let ab = self.bm_ab();
                        self.set(self.chosen_action_by_battler(ab as usize), buf_b(self, ab, 1));

                        match buf_b(self, self.bm_ab(), 1) as u32 {
                            B_ACTION_USE_MOVE => {
                                if self.are_all_moves_unusable() {
                                    let ab = self.bm_ab();
                                    self.set(comm(self, ab), FR_STATE_SELECTION_SCRIPT);
                                    self.set(self.battle_struct().selection_script_finished(ab as usize), 0);
                                    self.set(self.battle_struct().state_id_after_sel_script(ab as usize), FR_STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                                    self.set(self.battle_struct().move_target(ab as usize), buf_b(self, ab, 3));
                                    return;
                                } else if self.get(self.disable_structs(self.bm_ab() as usize).encored_move()) != MOVE_NONE as u16 {
                                    let ab = self.bm_ab() as usize;
                                    let em_move = self.get(self.disable_structs(ab).encored_move());
                                    self.set(self.chosen_move_by_battler(ab), em_move);
                                    let pos = self.get(self.disable_structs(ab).encored_move_pos());
                                    self.set(self.battle_struct().chosen_move_positions(ab), pos);
                                    self.set(comm(self, ab as u8), FR_STATE_WAIT_ACTION_CONFIRMED_STANDBY);
                                    return;
                                } else {
                                    let mi = self.tmp(ChooseMoveStruct::sizeof(self.l) as usize);
                                    let move_info = ChooseMoveStruct::at(mi, self.l);
                                    let ab = self.bm_ab() as usize;
                                    let bm = self.battle_mons(ab);
                                    self.set(move_info.species(), self.get(bm.species()));
                                    self.set(move_info.mon_type1(), self.get(bm.type1()));
                                    self.set(move_info.mon_type2(), self.get(bm.type2()));

                                    for k in 0..MAX_MON_MOVES as usize {
                                        let bm = self.battle_mons(self.bm_ab() as usize);
                                        self.set(move_info.moves(k), self.get(bm.moves(k)));
                                        self.set(move_info.current_pp(k), self.get(bm.pp(k)));
                                        let mv = self.get(bm.moves(k));
                                        let bonuses = self.get(bm.pp_bonuses());
                                        let max = self.calculate_pp_with_bonus(mv, bonuses, k as u8);
                                        self.set(move_info.max_pp(k), max);
                                    }

                                    let double = self.bm_flags() & BATTLE_TYPE_DOUBLE != 0;
                                    self.btl_controller_emit_choose_move(BUFFER_A as u8, double, false, mi);
                                    self.mark_battler_for_controller_exec(self.bm_ab());
                                }
                            }
                            B_ACTION_USE_ITEM => {
                                if self.bm_flags() & (BATTLE_TYPE_LINK | BATTLE_TYPE_BATTLE_TOWER | BATTLE_TYPE_EREADER_TRAINER) != 0 {
                                    let ab = self.bm_ab();
                                    let s = self.sym_addr("BattleScript_ActionSelectionItemsCantBeUsed");
                                    self.set(self.selection_battle_scripts(ab as usize), s);
                                    self.bm_start_selection_script(FR_STATE_SELECTION_SCRIPT, FR_STATE_BEFORE_ACTION_CHOSEN);
                                    return;
                                } else {
                                    let orders = self.battle_struct().battler_party_orders(self.bm_ab() as usize, 0).addr;
                                    self.btl_controller_emit_choose_item(BUFFER_A as u8, orders);
                                    self.mark_battler_for_controller_exec(self.bm_ab());
                                }
                            }
                            B_ACTION_SWITCH => {
                                let ab = self.bm_ab() as usize;
                                let pi = self.get(self.battler_party_indexes(ab)) as u8;
                                self.set(self.battle_struct().battler_party_indexes(ab), pi);
                                let orders = |s: &Self| s.battle_struct().battler_party_orders(s.bm_ab() as usize, 0).addr;
                                if self.get(self.battle_mons(ab).status2()) & (STATUS2_WRAPPED | STATUS2_ESCAPE_PREVENTION) != 0
                                    || self.get(self.statuses3(ab)) & STATUS3_ROOTED != 0
                                {
                                    let o = orders(self);
                                    self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CANT_SWITCH as u8, 6, ABILITY_NONE as u8, o);
                                } else if {
                                    // i = ABILITY_ON_OPPOSING_FIELD(gActiveBattler, ABILITY_SHADOW_TAG)
                                    i = self.ability_battle_effects(ABILITYEFFECT_CHECK_OTHER_SIDE as u8, self.bm_ab(), ABILITY_SHADOW_TAG as u8, 0, 0) as i32;
                                    i != 0
                                } || {
                                    i = self.ability_battle_effects(ABILITYEFFECT_CHECK_OTHER_SIDE as u8, self.bm_ab(), ABILITY_ARENA_TRAP as u8, 0, 0) as i32;
                                    i != 0
                                        && !self.bm_is_of_type(self.bm_ab(), TYPE_FLYING)
                                        && self.get(self.battle_mons(self.bm_ab() as usize).ability()) != ABILITY_LEVITATE as u8
                                } || {
                                    i = self.ability_battle_effects(
                                        ABILITYEFFECT_CHECK_FIELD_EXCEPT_BATTLER as u8,
                                        self.bm_ab(),
                                        ABILITY_MAGNET_PULL as u8,
                                        0,
                                        0,
                                    ) as i32;
                                    i != 0 && self.bm_is_of_type(self.bm_ab(), TYPE_STEEL)
                                } {
                                    let case_id = (((i - 1) << 4) | PARTY_ACTION_ABILITY_PREVENTS as i32) as u8;
                                    let a = self.get(self.last_used_ability());
                                    let o = orders(self);
                                    self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, case_id, 6, a, o);
                                } else {
                                    let ab = self.bm_ab();
                                    if ab == 2 && self.get(self.chosen_action_by_battler(0)) == B_ACTION_SWITCH as u8 {
                                        let slot = self.get(self.battle_struct().mon_to_switch_into_id(0));
                                        let o = orders(self);
                                        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CHOOSE_MON as u8, slot, ABILITY_NONE as u8, o);
                                    } else if ab == 3 && self.get(self.chosen_action_by_battler(1)) == B_ACTION_SWITCH as u8 {
                                        let slot = self.get(self.battle_struct().mon_to_switch_into_id(1));
                                        let o = orders(self);
                                        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CHOOSE_MON as u8, slot, ABILITY_NONE as u8, o);
                                    } else {
                                        let o = orders(self);
                                        self.btl_controller_emit_choose_pokemon(BUFFER_A as u8, PARTY_ACTION_CHOOSE_MON as u8, 6, ABILITY_NONE as u8, o);
                                    }
                                }
                                self.mark_battler_for_controller_exec(self.bm_ab());
                            }
                            B_ACTION_SAFARI_BALL => {
                                if self.is_player_party_and_pokemon_storage_full() {
                                    let ab = self.bm_ab();
                                    let s = self.sym_addr("BattleScript_PrintFullBox");
                                    self.set(self.selection_battle_scripts(ab as usize), s);
                                    self.bm_start_selection_script(FR_STATE_SELECTION_SCRIPT, FR_STATE_BEFORE_ACTION_CHOSEN);
                                    return;
                                }
                            }
                            B_ACTION_CANCEL_PARTNER => {
                                self.set(comm(self, self.bm_ab()), FR_STATE_WAIT_SET_BEFORE_ACTION);
                                let pos = self.get_battler_position(self.bm_ab());
                                let p = self.get_battler_at_position(pos ^ BIT_FLANK as u8);
                                self.set(comm(self, p), FR_STATE_BEFORE_ACTION_CHOSEN);
                                self.btl_controller_emit_end_bounce_effect(BUFFER_A as u8);
                                self.mark_battler_for_controller_exec(self.bm_ab());
                                return;
                            }
                            _ => {}
                        }
                        let flags = self.bm_flags();
                        if flags & BATTLE_TYPE_TRAINER != 0
                            && flags & BATTLE_TYPE_LINK == 0
                            && buf_b(self, self.bm_ab(), 1) == B_ACTION_RUN as u8
                        {
                            let s = self.sym_addr("BattleScript_PrintCantRunFromTrainer");
                            self.battle_script_execute(s);
                            self.set(comm(self, self.bm_ab()), FR_STATE_BEFORE_ACTION_CHOSEN);
                        } else if self.is_running_from_battle_impossible() != BATTLE_RUN_SUCCESS as u8
                            && buf_b(self, self.bm_ab(), 1) == B_ACTION_RUN as u8
                        {
                            let ab = self.bm_ab();
                            let s = self.sym_addr("BattleScript_PrintCantEscapeFromBattle");
                            self.set(self.selection_battle_scripts(ab as usize), s);
                            self.bm_start_selection_script(FR_STATE_SELECTION_SCRIPT, FR_STATE_BEFORE_ACTION_CHOSEN);
                            return;
                        } else {
                            self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                        }
                    }
                }
                FR_STATE_WAIT_ACTION_CASE_CHOSEN => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        match self.get(self.chosen_action_by_battler(self.bm_ab() as usize)) as u32 {
                            B_ACTION_USE_MOVE => match buf_b(self, self.bm_ab(), 1) {
                                3..=9 => {
                                    let ab = self.bm_ab();
                                    self.set(self.chosen_action_by_battler(ab as usize), buf_b(self, ab, 1));
                                    return;
                                }
                                _ => {
                                    let ab = self.bm_ab();
                                    if (buf_b(self, ab, 2) as u32 | ((buf_b(self, ab, 3) as u32) << 8)) == 0xFFFF {
                                        self.set(comm(self, ab), FR_STATE_BEFORE_ACTION_CHOSEN);
                                    } else if self.try_set_cant_select_move_battle_script() != 0 {
                                        let ab = self.bm_ab();
                                        self.set(comm(self, ab), FR_STATE_SELECTION_SCRIPT);
                                        self.set(self.battle_struct().selection_script_finished(ab as usize), 0);
                                        self.set(self.battle_buffer_b(ab as usize, 1), 0);
                                        self.set(self.battle_struct().state_id_after_sel_script(ab as usize), FR_STATE_WAIT_ACTION_CHOSEN);
                                        return;
                                    } else {
                                        let ab = self.bm_ab();
                                        self.set(self.battle_struct().chosen_move_positions(ab as usize), buf_b(self, ab, 2));
                                        let pos = self.get(self.battle_struct().chosen_move_positions(ab as usize));
                                        let mv = self.get(self.battle_mons(ab as usize).moves(pos as usize));
                                        self.set(self.chosen_move_by_battler(ab as usize), mv);
                                        self.set(self.battle_struct().move_target(ab as usize), buf_b(self, ab, 3));
                                        self.update(comm(self, ab), |c| c.wrapping_add(1));
                                    }
                                }
                            },
                            B_ACTION_USE_ITEM => {
                                let ab = self.bm_ab();
                                let item = buf_b(self, ab, 1) as u16 | ((buf_b(self, ab, 2) as u16) << 8);
                                if item == 0 {
                                    self.set(comm(self, ab), FR_STATE_BEFORE_ACTION_CHOSEN);
                                } else {
                                    self.set(self.last_used_item(), item);
                                    self.update(comm(self, ab), |c| c.wrapping_add(1));
                                }
                            }
                            B_ACTION_SWITCH => {
                                let ab = self.bm_ab();
                                if buf_b(self, ab, 1) == PARTY_SIZE as u8 {
                                    self.set(comm(self, ab), FR_STATE_BEFORE_ACTION_CHOSEN);
                                } else {
                                    self.set(self.battle_struct().mon_to_switch_into_id(ab as usize), buf_b(self, ab, 1));
                                    if self.bm_flags() & BATTLE_TYPE_MULTI != 0 {
                                        let ab = self.bm_ab() as usize;
                                        let partner = ab ^ BIT_FLANK as usize;
                                        let o = |s: &Self, b: usize, k: usize| s.battle_struct().battler_party_orders(0, b * 3 + k);
                                        self.update(o(self, ab, 0), |x| x & 0xF);
                                        let b2 = self.get(self.battle_buffer_b(ab, 2));
                                        self.update(o(self, ab, 0), |x| x | (b2 & 0xF0));
                                        let b3 = self.get(self.battle_buffer_b(ab, 3));
                                        self.set(o(self, ab, 1), b3);
                                        self.update(o(self, partner, 0), |x| x & 0xF0);
                                        let b2 = self.get(self.battle_buffer_b(ab, 2));
                                        self.update(o(self, partner, 0), |x| x | ((b2 & 0xF0) >> 4));
                                        let b3 = self.get(self.battle_buffer_b(ab, 3));
                                        self.set(o(self, partner, 2), b3);
                                    }
                                    self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                                }
                            }
                            B_ACTION_RUN => {
                                self.update(self.hit_marker(), |h| h | HITMARKER_RUN);
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            B_ACTION_SAFARI_WATCH_CAREFULLY => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            B_ACTION_SAFARI_BALL => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            fr::B_ACTION_SAFARI_BAIT | B_ACTION_SAFARI_GO_NEAR => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            B_ACTION_SAFARI_RUN => {
                                self.update(self.hit_marker(), |h| h | HITMARKER_RUN);
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            fr::B_ACTION_OLDMAN_THROW => {
                                self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                            }
                            _ => {}
                        }
                    }
                }
                FR_STATE_WAIT_ACTION_CONFIRMED_STANDBY => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        let flags = self.bm_flags();
                        if (flags & (BATTLE_TYPE_MULTI | BATTLE_TYPE_DOUBLE)) != BATTLE_TYPE_DOUBLE
                            || (position as u32 & BIT_FLANK) != B_FLANK_LEFT
                            || {
                                let p = self.get_battler_at_position(position ^ BIT_FLANK as u8);
                                self.get(self.battle_struct().absent_battler_flags()) as u32 & Self::bm_bit(p) != 0
                            }
                        {
                            self.btl_controller_emit_link_standby_msg(BUFFER_A as u8, LINK_STANDBY_MSG_STOP_BOUNCE as u8, false);
                        } else {
                            self.btl_controller_emit_link_standby_msg(BUFFER_A as u8, LINK_STANDBY_STOP_BOUNCE_ONLY as u8, false);
                        }
                        self.mark_battler_for_controller_exec(self.bm_ab());
                        self.update(comm(self, self.bm_ab()), |c| c.wrapping_add(1));
                    }
                }
                FR_STATE_WAIT_ACTION_CONFIRMED => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        self.update(self.battle_communication(ACTIONS_CONFIRMED_COUNT as usize), |c| c.wrapping_add(1));
                    }
                }
                FR_STATE_SELECTION_SCRIPT => {
                    let ab = self.bm_ab();
                    if self.get(self.battle_struct().selection_script_finished(ab as usize)) != 0 {
                        let st = self.get(self.battle_struct().state_id_after_sel_script(ab as usize));
                        self.set(comm(self, ab), st);
                    } else {
                        self.bm_run_selection_script();
                    }
                }
                FR_STATE_WAIT_SET_BEFORE_ACTION => {
                    if !self.bm_exec_busy(self.bm_ab()) {
                        self.set(comm(self, self.bm_ab()), FR_STATE_BEFORE_ACTION_CHOSEN);
                    }
                }
                _ => {}
            }
            let ab = self.bm_ab();
            self.set(self.active_battler(), ab.wrapping_add(1));
        }

        // Check if everyone chose actions.
        if self.get(self.battle_communication(ACTIONS_CONFIRMED_COUNT as usize)) == self.bm_count() {
            self.set_main_func("SetActionsAndBattlersTurnOrder");
        }
    }

    /// HandleTurnActionSelectionState's `gBattleCommunication[gActiveBattler] = state;
    /// selectionScriptFinished = FALSE; stateIdAfterSelScript = after;`.
    fn bm_start_selection_script(&mut self, state: u8, after: u8) {
        let ab = self.bm_ab() as usize;
        self.set(self.battle_communication(ab), state);
        self.set(self.battle_struct().selection_script_finished(ab), 0);
        self.set(self.battle_struct().state_id_after_sel_script(ab), after);
    }

    /// HandleTurnActionSelectionState's selection script step (STATE_SELECTION_SCRIPT and
    /// STATE_SELECTION_SCRIPT_MAY_RUN, when the script has not finished).
    fn bm_run_selection_script(&mut self) {
        let ab = self.bm_ab();
        self.set(self.battler_attacker(), ab);
        let s = self.get(self.selection_battle_scripts(ab as usize));
        self.set_instr(s);
        if !self.bm_exec_busy(self.bm_ab()) {
            self.exec_script_cmd();
        }
        let ab = self.bm_ab();
        let s = self.instr();
        self.set(self.selection_battle_scripts(ab as usize), s);
    }

    /// `static bool8 AllAtActionConfirmed(void)` (battle_main.c:4534)
    pub fn all_at_action_confirmed(&mut self) -> bool {
        let mut count = 0i32;
        let mut i = 0u8;
        while i < self.bm_count() {
            if self.get(self.battle_communication(i as usize)) == STATE_WAIT_ACTION_CONFIRMED {
                count += 1;
            }
            i += 1;
        }

        count + 1 == self.bm_count() as i32
    }

    /// `static void UpdateBattlerPartyOrdersOnSwitch(void)` (battle_main.c:4550)
    pub fn update_battler_party_orders_on_switch(&mut self) {
        let ab = self.bm_ab();
        let v = self.get(self.battle_buffer_b(ab as usize, 1));
        self.set(self.battle_struct().mon_to_switch_into_id(ab as usize), v);
        let ab = self.bm_ab();
        let v = self.get(self.battle_buffer_b(ab as usize, 1));
        self.recorded_battle_set_battler_action(ab, v);

        if self.bm_flags() & BATTLE_TYPE_LINK != 0 && self.bm_flags() & BATTLE_TYPE_MULTI != 0 {
            let ab = self.bm_ab() as usize;
            let partner = ab ^ BIT_FLANK as usize;
            let b2 = self.get(self.battle_buffer_b(ab, 2));
            let b3 = self.get(self.battle_buffer_b(ab, 3));
            let o = |s: &Self, b: usize, k: usize| s.battle_struct().battler_party_orders(0, b * 3 + k);
            self.update(o(self, ab, 0), |x| x & 0xF);
            self.update(o(self, ab, 0), |x| x | (b2 & 0xF0));
            self.set(o(self, ab, 1), b3);

            self.update(o(self, partner, 0), |x| x & 0xF0);
            self.update(o(self, partner, 0), |x| x | ((b2 & 0xF0) >> 4));
            self.set(o(self, partner, 2), b3);
        }
    }

    /// `void SwapTurnOrder(u8 id1, u8 id2)` (battle_main.c:4567)
    pub fn swap_turn_order(&mut self, id1: u8, id2: u8) {
        let (a, b) = (self.actions_by_turn_order(id1 as usize), self.actions_by_turn_order(id2 as usize));
        let temp = self.get(a);
        self.set(a, self.get(b));
        self.set(b, temp);
        let (a, b) = (self.battler_by_turn_order(id1 as usize), self.battler_by_turn_order(id2 as usize));
        let temp = self.get(a);
        self.set(a, self.get(b));
        self.set(b, temp);
    }

    /// A battler's speed for GetWhoStrikesFirst: the stat with its weather multiplier and stage.
    fn bm_stage_speed(&mut self, battler: u8, multiplier: u8) -> u32 {
        let bm = self.battle_mons(battler as usize);
        let stage = self.get(bm.stat_stages(STAT_SPEED as usize));
        if !(0..=12).contains(&stage) {
            self.unsupported(format!("GetWhoStrikesFirst: speed stage {stage} is outside gStatStageRatios"));
        }
        let num = self.get(self.stat_stage_ratios(stage as usize, 0)) as i32;
        let den = self.get(self.stat_stage_ratios(stage as usize, 1)) as i32;
        if den == 0 {
            self.unsupported("division by zero in GetWhoStrikesFirst");
        }
        ((self.get(bm.speed()) as i32 * multiplier as i32) * num / den) as u32
    }

    /// The hold effect and its parameter of a battler's item (`gEnigmaBerries` for the Enigma Berry).
    fn bm_hold_effect(&mut self, battler: u8) -> (u8, u8) {
        let item = self.get(self.battle_mons(battler as usize).item());
        if item == ITEM_ENIGMA_BERRY as u16 {
            let e = self.enigma_berries(battler as usize);
            (self.get(e.hold_effect()), self.get(e.hold_effect_param()))
        } else {
            let he = self.item_id_get_hold_effect(item);
            let item = self.get(self.battle_mons(battler as usize).item());
            let hp = self.item_id_get_hold_effect_param(item);
            (he, hp)
        }
    }

    /// `u8 GetWhoStrikesFirst(u8 battler1, u8 battler2, bool8 ignoreChosenMoves)` (battle_main.c:4575)
    pub fn get_who_strikes_first(&mut self, battler1: u8, battler2: u8, ignore_chosen_moves: bool) -> u8 {
        let mut strikes_first: u8 = 0;
        let speed_multiplier_battler1: u8;
        let speed_multiplier_battler2: u8;
        let move_battler1: u16;
        let move_battler2: u16;

        // WEATHER_HAS_EFFECT
        let weather_has_effect = self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_CLOUD_NINE as u8, 0, 0) == 0
            && self.ability_battle_effects(ABILITYEFFECT_CHECK_ON_FIELD as u8, 0, ABILITY_AIR_LOCK as u8, 0, 0) == 0;
        if weather_has_effect {
            let w = self.get(self.battle_weather()) as u32;
            let a1 = self.get(self.battle_mons(battler1 as usize).ability()) as u32;
            if (a1 == ABILITY_SWIFT_SWIM && w & B_WEATHER_RAIN != 0) || (a1 == ABILITY_CHLOROPHYLL && w & B_WEATHER_SUN != 0) {
                speed_multiplier_battler1 = 2;
            } else {
                speed_multiplier_battler1 = 1;
            }

            let a2 = self.get(self.battle_mons(battler2 as usize).ability()) as u32;
            if (a2 == ABILITY_SWIFT_SWIM && w & B_WEATHER_RAIN != 0) || (a2 == ABILITY_CHLOROPHYLL && w & B_WEATHER_SUN != 0) {
                speed_multiplier_battler2 = 2;
            } else {
                speed_multiplier_battler2 = 1;
            }
        } else {
            speed_multiplier_battler1 = 1;
            speed_multiplier_battler2 = 1;
        }

        let rtn = self.get(self.random_turn_number()) as i32;

        let mut speed_battler1 = self.bm_stage_speed(battler1, speed_multiplier_battler1);
        let (hold_effect, hold_effect_param) = self.bm_hold_effect(battler1);

        // badge boost
        if self.bm_flags() & (BATTLE_TYPE_LINK | self.bm_em(em::BATTLE_TYPE_RECORDED_LINK | em::BATTLE_TYPE_FRONTIER)) == 0
            && self.flag_get(self.bm_badge03())
            && self.get_battler_side(battler1) == B_SIDE_PLAYER as u8
        {
            speed_battler1 = speed_battler1.wrapping_mul(110) / 100;
        }

        if hold_effect == HOLD_EFFECT_MACHO_BRACE as u8 {
            speed_battler1 /= 2;
        }

        if self.get(self.battle_mons(battler1 as usize).status1()) & STATUS1_PARALYSIS != 0 {
            speed_battler1 /= 4;
        }

        if hold_effect == HOLD_EFFECT_QUICK_CLAW as u8 && rtn < (0xFFFF * hold_effect_param as i32) / 100 {
            speed_battler1 = u32::MAX;
        }

        // check second battlerId's speed

        let mut speed_battler2 = self.bm_stage_speed(battler2, speed_multiplier_battler2);
        let (hold_effect, hold_effect_param) = self.bm_hold_effect(battler2);

        // badge boost
        if self.bm_flags() & (BATTLE_TYPE_LINK | self.bm_em(em::BATTLE_TYPE_RECORDED_LINK | em::BATTLE_TYPE_FRONTIER)) == 0
            && self.flag_get(self.bm_badge03())
            && self.get_battler_side(battler2) == B_SIDE_PLAYER as u8
        {
            speed_battler2 = speed_battler2.wrapping_mul(110) / 100;
        }

        if hold_effect == HOLD_EFFECT_MACHO_BRACE as u8 {
            speed_battler2 /= 2;
        }

        if self.get(self.battle_mons(battler2 as usize).status1()) & STATUS1_PARALYSIS != 0 {
            speed_battler2 /= 4;
        }

        let rtn = self.get(self.random_turn_number()) as i32;
        if hold_effect == HOLD_EFFECT_QUICK_CLAW as u8 && rtn < (0xFFFF * hold_effect_param as i32) / 100 {
            speed_battler2 = u32::MAX;
        }

        if ignore_chosen_moves {
            move_battler1 = MOVE_NONE as u16;
            move_battler2 = MOVE_NONE as u16;
        } else {
            move_battler1 = self.bm_chosen_move_for_order(battler1);
            move_battler2 = self.bm_chosen_move_for_order(battler2);
        }

        let p1 = self.get(self.battle_moves(move_battler1 as usize).priority());
        let p2 = self.get(self.battle_moves(move_battler2 as usize).priority());
        // both move priorities are different than 0
        if p1 != 0 || p2 != 0 {
            // both priorities are the same
            if p1 == p2 {
                if speed_battler1 == speed_battler2 && self.random("GetWhoStrikesFirst") & 1 != 0 {
                    strikes_first = 2; // same speeds, same priorities
                } else if speed_battler1 < speed_battler2 {
                    strikes_first = 1; // battler2 has more speed
                }
                // else battler1 has more speed
            } else if p1 < p2 {
                strikes_first = 1; // battler2's move has greater priority
            }
            // else battler1's move has greater priority
        }
        // both priorities are equal to 0
        else if speed_battler1 == speed_battler2 && self.random("GetWhoStrikesFirst") & 1 != 0 {
            strikes_first = 2; // same speeds, same priorities
        } else if speed_battler1 < speed_battler2 {
            strikes_first = 1; // battler2 has more speed
        }
        // else battler1 has more speed

        strikes_first
    }

    /// GetWhoStrikesFirst's move of a battler (when the chosen moves count).
    fn bm_chosen_move_for_order(&mut self, battler: u8) -> u16 {
        if self.get(self.chosen_action_by_battler(battler as usize)) == B_ACTION_USE_MOVE as u8 {
            if self.get(self.protect_structs(battler as usize).no_valid_moves()) != 0 {
                MOVE_STRUGGLE as u16
            } else {
                let pos = self.get(self.battle_struct().chosen_move_positions(battler as usize));
                self.get(self.battle_mons(battler as usize).moves(pos as usize))
            }
        } else {
            MOVE_NONE as u16
        }
    }

    /// `static void SetActionsAndBattlersTurnOrder(void)` (battle_main.c:4730)
    pub fn set_actions_and_battlers_turn_order(&mut self) {
        let mut turn_order_id: i32 = 0;

        if self.bm_flags() & BATTLE_TYPE_SAFARI != 0 {
            self.set(self.active_battler(), 0);
            while self.bm_ab() < self.bm_count() {
                let ab = self.bm_ab();
                let a = self.get(self.chosen_action_by_battler(ab as usize));
                self.set(self.actions_by_turn_order(turn_order_id as usize), a);
                self.set(self.battler_by_turn_order(turn_order_id as usize), ab);
                turn_order_id += 1;
                self.set(self.active_battler(), ab.wrapping_add(1));
            }
        } else {
            if self.bm_flags() & BATTLE_TYPE_LINK != 0 {
                self.set(self.active_battler(), 0);
                while self.bm_ab() < self.bm_count() {
                    let ab = self.bm_ab();
                    if self.get(self.chosen_action_by_battler(ab as usize)) == B_ACTION_RUN as u8 {
                        turn_order_id = 5;
                        break;
                    }
                    self.set(self.active_battler(), ab.wrapping_add(1));
                }
            } else {
                if self.get(self.chosen_action_by_battler(0)) == B_ACTION_RUN as u8 {
                    self.set(self.active_battler(), 0);
                    turn_order_id = 5;
                }
                // FireRed checks battler 0 only.
                if self.emerald() && self.get(self.chosen_action_by_battler(2)) == B_ACTION_RUN as u8 {
                    self.set(self.active_battler(), 2);
                    turn_order_id = 5;
                }
            }

            if turn_order_id == 5 {
                // One of battlers wants to run.
                let ab = self.bm_ab();
                let a = self.get(self.chosen_action_by_battler(ab as usize));
                self.set(self.actions_by_turn_order(0), a);
                self.set(self.battler_by_turn_order(0), ab);
                turn_order_id = 1;
                let mut i = 0u8;
                while i < self.bm_count() {
                    if i != self.bm_ab() {
                        let a = self.get(self.chosen_action_by_battler(i as usize));
                        self.set(self.actions_by_turn_order(turn_order_id as usize), a);
                        self.set(self.battler_by_turn_order(turn_order_id as usize), i);
                        turn_order_id += 1;
                    }
                    i += 1;
                }
                self.set_main_func("CheckFocusPunch_ClearVarsBeforeTurnStarts");
                self.set(self.battle_struct().focus_punch_battler_id(), 0);
                return;
            } else {
                self.set(self.active_battler(), 0);
                while self.bm_ab() < self.bm_count() {
                    let ab = self.bm_ab();
                    let a = self.get(self.chosen_action_by_battler(ab as usize));
                    if a == B_ACTION_USE_ITEM as u8 || a == B_ACTION_SWITCH as u8 {
                        self.set(self.actions_by_turn_order(turn_order_id as usize), a);
                        self.set(self.battler_by_turn_order(turn_order_id as usize), ab);
                        turn_order_id += 1;
                    }
                    self.set(self.active_battler(), ab.wrapping_add(1));
                }
                self.set(self.active_battler(), 0);
                while self.bm_ab() < self.bm_count() {
                    let ab = self.bm_ab();
                    let a = self.get(self.chosen_action_by_battler(ab as usize));
                    if a != B_ACTION_USE_ITEM as u8 && a != B_ACTION_SWITCH as u8 {
                        self.set(self.actions_by_turn_order(turn_order_id as usize), a);
                        self.set(self.battler_by_turn_order(turn_order_id as usize), ab);
                        turn_order_id += 1;
                    }
                    self.set(self.active_battler(), ab.wrapping_add(1));
                }
                let mut i = 0i32;
                while i < self.bm_count() as i32 - 1 {
                    let mut j = i + 1;
                    while j < self.bm_count() as i32 {
                        let battler1 = self.get(self.battler_by_turn_order(i as usize));
                        let battler2 = self.get(self.battler_by_turn_order(j as usize));
                        let ai = self.get(self.actions_by_turn_order(i as usize));
                        let aj = self.get(self.actions_by_turn_order(j as usize));
                        if ai != B_ACTION_USE_ITEM as u8
                            && aj != B_ACTION_USE_ITEM as u8
                            && ai != B_ACTION_SWITCH as u8
                            && aj != B_ACTION_SWITCH as u8
                            && self.get_who_strikes_first(battler1, battler2, false) != 0
                        {
                            self.swap_turn_order(i as u8, j as u8);
                        }
                        j += 1;
                    }
                    i += 1;
                }
            }
        }
        self.set_main_func("CheckFocusPunch_ClearVarsBeforeTurnStarts");
        self.set(self.battle_struct().focus_punch_battler_id(), 0);
    }

    /// `static void TurnValuesCleanUp(bool8 var0)` (battle_main.c:4831)
    pub fn turn_values_clean_up(&mut self, var0: bool) {
        let ps_size = ProtectStruct::sizeof(self.l) as usize;

        self.set(self.active_battler(), 0);
        while self.bm_ab() < self.bm_count() {
            let ab = self.bm_ab() as usize;
            if var0 {
                self.set(self.protect_structs(ab).protected(), 0);
                self.set(self.protect_structs(ab).endured(), 0);
            } else {
                let p = self.protect_structs(ab).addr;
                self.memset(p, 0, ps_size);

                let d = self.disable_structs(ab);
                if self.get(d.is_first_turn()) != 0 {
                    self.update(d.is_first_turn(), |v| v.wrapping_sub(1));
                }

                if self.get(d.recharge_timer()) != 0 {
                    self.update(d.recharge_timer(), |v| v.wrapping_sub(1));
                    if self.get(d.recharge_timer()) == 0 {
                        self.update(self.battle_mons(ab).status2(), |s| s & !STATUS2_RECHARGE);
                    }
                }
            }

            if self.get(self.disable_structs(ab).substitute_hp()) == 0 {
                self.update(self.battle_mons(ab).status2(), |s| s & !STATUS2_SUBSTITUTE);
            }
            self.set(self.active_battler(), (ab as u8).wrapping_add(1));
        }

        self.set(self.side_timers(0).followme_timer(), 0);
        self.set(self.side_timers(1).followme_timer(), 0);
    }

    /// `void SpecialStatusesClear(void)` (battle_main.c:4868)
    pub fn special_statuses_clear(&mut self) {
        let size = SpecialStatus::sizeof(self.l) as usize;
        self.set(self.active_battler(), 0);
        while self.bm_ab() < self.bm_count() {
            let ab = self.bm_ab();
            let p = self.special_statuses(ab as usize).addr;
            self.memset(p, 0, size);
            self.set(self.active_battler(), ab.wrapping_add(1));
        }
    }

    /// `static void CheckFocusPunch_ClearVarsBeforeTurnStarts(void)` (battle_main.c:4880)
    pub fn check_focus_punch_clear_vars_before_turn_starts(&mut self) {
        if self.get(self.hit_marker()) & HITMARKER_RUN == 0 {
            while self.get(self.battle_struct().focus_punch_battler_id()) < self.bm_count() {
                let id = self.get(self.battle_struct().focus_punch_battler_id());
                self.set(self.battler_attacker(), id);
                self.set(self.active_battler(), id);
                self.update(self.battle_struct().focus_punch_battler_id(), |v| v.wrapping_add(1));
                let ab = self.bm_ab() as usize;
                let attacker = self.get(self.battler_attacker()) as usize;
                if self.get(self.chosen_move_by_battler(ab)) == MOVE_FOCUS_PUNCH as u16
                    && self.get(self.battle_mons(ab).status1()) & STATUS1_SLEEP == 0
                    && self.get(self.disable_structs(attacker).truant_counter()) == 0
                    && self.get(self.protect_structs(ab).no_valid_moves()) == 0
                {
                    let s = self.sym_addr("BattleScript_FocusPunchSetUp");
                    self.battle_script_execute(s);
                    return;
                }
            }
        }

        self.try_clear_rage_statuses();
        self.set(self.current_turn_action_number(), 0);
        let n = self.get(self.current_turn_action_number());
        let a = self.get(self.actions_by_turn_order(n as usize));
        self.set(self.current_action_func_id(), a);
        self.set(self.dynamic_base_power(), 0);
        self.set(self.battle_struct().dynamic_move_type(), 0);
        self.set_main_func("RunTurnActionsFunctions");
        self.set(self.battle_communication(3), 0);
        self.set(self.battle_communication(4), 0);
        self.set(self.battle_scripting().multihit_move_effect(), 0);
        let st = self.bm_scripts_stack();
        self.set(st.size(), 0);
    }

    /// `static void RunTurnActionsFunctions(void)` (battle_main.c:4911)
    pub fn run_turn_actions_functions(&mut self) {
        if self.get(self.battle_outcome()) != 0 {
            self.set(self.current_action_func_id(), B_ACTION_FINISHED as u8);
        }

        let n = self.get(self.current_turn_action_number());
        self.set(self.battle_struct().saved_turn_action_number(), n);
        // sTurnActionsFuncsTable[gCurrentActionFuncId]();
        let table = self.sym_addr("sTurnActionsFuncsTable");
        let id = self.get(self.current_action_func_id()) as u32;
        let f = self.r32(table + id * 4);
        self.call_fn(f);

        if self.get(self.current_turn_action_number()) >= self.bm_count() {
            // everyone did their actions, turn finished
            self.update(self.hit_marker(), |h| h & !HITMARKER_PASSIVE_DAMAGE);
            // gBattleMainFunc = sEndTurnFuncsTable[gBattleOutcome & 0x7F];
            let table = self.sym_addr("sEndTurnFuncsTable");
            let o = (self.get(self.battle_outcome()) & 0x7F) as u32;
            let f = self.r32(table + o * 4);
            self.set(self.battle_main_func(), f);
        } else if self.get(self.battle_struct().saved_turn_action_number()) != self.get(self.current_turn_action_number()) {
            // action turn has been done, clear hitmarker bits for another battlerId
            self.update(self.hit_marker(), |h| h & !HITMARKER_NO_ATTACKSTRING);
            self.update(self.hit_marker(), |h| h & !HITMARKER_UNABLE_TO_USE_MOVE);
        }
    }

    /// `static void HandleEndTurn_BattleWon(void)` (battle_main.c:4934)
    pub fn handle_end_turn_battle_won(&mut self) {
        self.set(self.current_action_func_id(), 0);

        if self.firered() {
            // FireRed's (battle_main.c:3725).
            let flags = self.bm_flags();
            if flags & BATTLE_TYPE_LINK != 0 {
                self.unsupported("HandleEndTurn_BattleWon: link battle");
            } else if flags & (fr::BATTLE_TYPE_TRAINER_TOWER | BATTLE_TYPE_EREADER_TRAINER | BATTLE_TYPE_BATTLE_TOWER) != 0 {
                self.battle_stop_low_hp_sound();
                // PlayBGM(MUS_VICTORY_TRAINER); // display (sound)
                let s = self.sym_addr("BattleScript_BattleTowerTrainerBattleWon");
                self.set_instr(s);
            } else if flags & BATTLE_TYPE_TRAINER != 0 && flags & BATTLE_TYPE_LINK == 0 {
                self.battle_stop_low_hp_sound();
                let s = self.sym_addr("BattleScript_LocalTrainerBattleWon");
                self.set_instr(s);
                // PlayBGM(...) by gTrainers[gTrainerBattleOpponent_A].trainerClass // display (sound)
            } else {
                let s = self.sym_addr("BattleScript_PayDayMoneyAndPickUpItems");
                self.set_instr(s);
            }
            self.set_main_func("HandleEndTurn_FinishBattle");
            return;
        }

        let flags = self.bm_flags();
        if flags & (BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) != 0 {
            self.unsupported("HandleEndTurn_BattleWon: link battle");
        } else if flags & BATTLE_TYPE_TRAINER != 0
            && flags & (em::BATTLE_TYPE_FRONTIER | em::BATTLE_TYPE_TRAINER_HILL | BATTLE_TYPE_EREADER_TRAINER) != 0
        {
            self.unsupported("HandleEndTurn_BattleWon: Frontier, Trainer Hill or e-Reader trainer");
        } else if flags & BATTLE_TYPE_TRAINER != 0 && flags & BATTLE_TYPE_LINK == 0 {
            self.battle_stop_low_hp_sound();
            let s = self.sym_addr("BattleScript_LocalTrainerBattleWon");
            self.set_instr(s);
            // PlayBGM(...) by gTrainers[gTrainerBattleOpponent_A].trainerClass // display (sound)
        } else {
            let s = self.sym_addr("BattleScript_PayDayMoneyAndPickUpItems");
            self.set_instr(s);
        }

        self.set_main_func("HandleEndTurn_FinishBattle");
    }

    /// `static void HandleEndTurn_BattleLost(void)` (battle_main.c:4992)
    pub fn handle_end_turn_battle_lost(&mut self) {
        self.set(self.current_action_func_id(), 0);

        if self.firered() {
            // FireRed's (battle_main.c:3768).
            if self.bm_flags() & BATTLE_TYPE_LINK != 0 {
                self.unsupported("HandleEndTurn_BattleLost: link battle");
            } else {
                // GetTrainerBattleMode() (a u8 of the u16 sTrainerBattleMode), GetRivalBattleFlags()
                let mode = self.r16(self.sym_addr_in("sTrainerBattleMode", "battle_setup.o")) as u8;
                if self.bm_flags() & BATTLE_TYPE_TRAINER != 0 && mode as u32 == fr::TRAINER_BATTLE_EARLY_RIVAL {
                    let rival = self.r16(self.sym_addr_in("sRivalBattleFlags", "battle_setup.o"));
                    if rival as u32 & fr::RIVAL_BATTLE_HEAL_AFTER != 0 {
                        self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), 1); // Dont do white out text
                    } else {
                        self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), 2); // Do white out text
                    }
                    let b = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
                    self.set(self.battler_attacker(), b);
                } else {
                    self.set(self.battle_communication(MULTISTRING_CHOOSER as usize), 0);
                }
                let s = self.sym_addr("BattleScript_LocalBattleLost");
                self.set_instr(s);
            }
            self.set_main_func("HandleEndTurn_FinishBattle");
            return;
        }

        if self.bm_flags() & (BATTLE_TYPE_LINK | em::BATTLE_TYPE_RECORDED_LINK) != 0 {
            self.unsupported("HandleEndTurn_BattleLost: link battle");
        } else {
            let s = self.sym_addr("BattleScript_LocalBattleLost");
            self.set_instr(s);
        }

        self.set_main_func("HandleEndTurn_FinishBattle");
    }

    /// `static void HandleEndTurn_RanFromBattle(void)` (battle_main.c:5028)
    pub fn handle_end_turn_ran_from_battle(&mut self) {
        self.set(self.current_action_func_id(), 0);

        let flags = self.bm_flags();
        if flags & self.bm_em(em::BATTLE_TYPE_FRONTIER) != 0 && flags & BATTLE_TYPE_TRAINER != 0 {
            self.unsupported("HandleEndTurn_RanFromBattle: Battle Frontier");
        } else if flags & self.bm_em(em::BATTLE_TYPE_TRAINER_HILL) != 0 {
            self.unsupported("HandleEndTurn_RanFromBattle: Trainer Hill");
        } else {
            let attacker = self.get(self.battler_attacker()) as usize;
            let s = match self.get(self.protect_structs(attacker).flee_type()) {
                FLEE_ITEM => self.sym_addr("BattleScript_SmokeBallEscape"),
                FLEE_ABILITY => self.sym_addr("BattleScript_RanAwayUsingMonAbility"),
                _ => self.sym_addr("BattleScript_GotAwaySafely"),
            };
            self.set_instr(s);
        }

        self.set_main_func("HandleEndTurn_FinishBattle");
    }

    /// `static void HandleEndTurn_MonFled(void)` (battle_main.c:5062)
    pub fn handle_end_turn_mon_fled(&mut self) {
        self.set(self.current_action_func_id(), 0);

        // PREPARE_MON_NICK_BUFFER(gBattleTextBuff1, ...) // display (text buffer)
        let s = self.sym_addr("BattleScript_WildMonFled");
        self.set_instr(s);

        self.set_main_func("HandleEndTurn_FinishBattle");
    }

    /// `static void HandleEndTurn_FinishBattle(void)` (battle_main.c:5072). The native battle ends
    /// when gBattleMainFunc becomes this function, so only the script-running branch is ported.
    pub fn handle_end_turn_finish_battle(&mut self) {
        let id = self.get(self.current_action_func_id()) as u32;
        if id == B_ACTION_TRY_FINISH || id == B_ACTION_FINISHED {
            self.unsupported("HandleEndTurn_FinishBattle: the end of the battle is not ported");
        } else if self.get(self.battle_controller_exec_flags()) == 0 {
            self.exec_script_cmd();
        }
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
    pub fn run_battle_script_commands_pop_callbacks_stack(&mut self) {
        let id = self.get(self.current_action_func_id()) as u32;
        if id == B_ACTION_TRY_FINISH || id == B_ACTION_FINISHED {
            let st = self.bm_callback_stack();
            if self.get(st.size()) != 0 {
                self.update(st.size(), |s| s.wrapping_sub(1));
            }
            let f = self.get(st.function(self.get(st.size()) as usize));
            self.set(self.battle_main_func(), f);
        } else if self.get(self.battle_controller_exec_flags()) == 0 {
            self.exec_script_cmd();
        }
    }

    /// `void RunBattleScriptCommands(void)` (battle_main.c:5238)
    pub fn run_battle_script_commands(&mut self) {
        if self.get(self.battle_controller_exec_flags()) == 0 {
            self.exec_script_cmd();
        }
    }

    /// `void AllocateBattleResources(void)` (battle_util2.c:15). Runs before the snapshot.
    #[allow(unused_variables)]
    pub fn allocate_battle_resources(&mut self) {
        self.unsupported("AllocateBattleResources is not ported (it runs before the snapshot)")
    }

    /// `void FreeBattleResources(void)` (battle_util2.c:47). Runs after the native battle ends.
    #[allow(unused_variables)]
    pub fn free_battle_resources(&mut self) {
        self.unsupported("FreeBattleResources is not ported (it runs after the battle)")
    }

    /// `void AdjustFriendshipOnBattleFaint(u8 battlerId)` (battle_util2.c:74)
    pub fn adjust_friendship_on_battle_faint(&mut self, battler_id: u8) {
        let mut opposing_battler_id: u8;

        if self.bm_flags() & BATTLE_TYPE_DOUBLE != 0 {
            opposing_battler_id = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
            let opposing_battler_id2 = self.get_battler_at_position(B_POSITION_OPPONENT_RIGHT as u8);

            if self.get(self.battle_mons(opposing_battler_id2 as usize).level()) > self.get(self.battle_mons(opposing_battler_id as usize).level()) {
                opposing_battler_id = opposing_battler_id2;
            }
        } else {
            opposing_battler_id = self.get_battler_at_position(B_POSITION_OPPONENT_LEFT as u8);
        }

        let opp_level = self.get(self.battle_mons(opposing_battler_id as usize).level()) as i32;
        let level = self.get(self.battle_mons(battler_id as usize).level()) as i32;
        let mon = self.player_party(self.get(self.battler_party_indexes(battler_id as usize)) as usize).addr;
        let (small, large) = if self.firered() {
            (fr::FRIENDSHIP_EVENT_FAINT_SMALL, fr::FRIENDSHIP_EVENT_FAINT_LARGE)
        } else {
            (em::FRIENDSHIP_EVENT_FAINT_SMALL, em::FRIENDSHIP_EVENT_FAINT_LARGE)
        };
        if opp_level > level {
            if opp_level - level > 29 {
                self.adjust_friendship(mon, large as u8);
            } else {
                self.adjust_friendship(mon, small as u8);
            }
        } else {
            self.adjust_friendship(mon, small as u8);
        }
    }

    /// `void SwitchPartyOrderInGameMulti(u8 battlerId, u8 arg1)` (battle_util2.c:106)
    pub fn switch_party_order_in_game_multi(&mut self, battler_id: u8, arg1: u8) {
        if self.get_battler_side(battler_id) != B_SIDE_OPPONENT as u8 {
            let order = self.sym_addr("gBattlePartyCurrentOrder");
            let n = (PARTY_SIZE / 2) as usize; // ARRAY_COUNT(gBattlePartyCurrentOrder)
            for i in 0..n {
                let v = self.get(self.battle_struct().battler_party_orders(0, i));
                self.w8(order + i as u32, v);
            }

            let pi = self.get(self.battler_party_indexes(battler_id as usize)) as u8;
            let a = self.get_party_id_from_battle_party_id(pi);
            let b = self.get_party_id_from_battle_party_id(arg1);
            self.switch_party_mon_slots(a, b);

            for i in 0..n {
                let v = self.r8(order + i as u32);
                self.set(self.battle_struct().battler_party_orders(0, i), v);
            }
        }
    }

    /// `u32 BattlePalace_TryEscapeStatus(u8 battlerId)` (battle_util2.c:123). Battle Palace only.
    #[allow(unused_variables)]
    pub fn battle_palace_try_escape_status(&mut self, battler_id: u8) -> u32 {
        self.unsupported("BattlePalace_TryEscapeStatus: Battle Palace")
    }

    // --- Helpers of this file --------------------------------------------------------------------

    /// An Emerald-only `BATTLE_TYPE_*` mask: itself in Emerald, 0 in FireRed (which reuses some of
    /// those bits for its own battle types and has none of those battles).
    #[inline]
    fn bm_em(&self, mask: u32) -> u32 {
        if self.firered() { 0 } else { mask }
    }

    /// `FLAG_BADGE03_GET` of the game.
    fn bm_badge03(&self) -> u16 {
        (if self.firered() { fr::FLAG_BADGE03_GET } else { em::FLAG_BADGE03_GET }) as u16
    }

    /// `gActiveBattler`.
    #[inline]
    fn bm_ab(&self) -> u8 {
        self.get(self.active_battler())
    }

    /// `gBattlersCount`.
    #[inline]
    fn bm_count(&self) -> u8 {
        self.get(self.battlers_count())
    }

    /// `gBattleTypeFlags`.
    #[inline]
    fn bm_flags(&self) -> u32 {
        self.get(self.battle_type_flags())
    }

    /// `gBitTable[i]`.
    #[inline]
    fn bm_bit(i: u8) -> u32 {
        1u32.wrapping_shl(i as u32)
    }

    /// `gBattleControllerExecFlags & (gBitTable[b] | (0xF << 28) | (gBitTable[b] << 4) |
    /// (gBitTable[b] << 8) | (gBitTable[b] << 12))`: the battler's controller (or a link
    /// partner's) is busy.
    fn bm_exec_busy(&self, b: u8) -> bool {
        let bit = Self::bm_bit(b);
        self.get(self.battle_controller_exec_flags()) & (bit | (0xF << 28) | (bit << 4) | (bit << 8) | (bit << 12)) != 0
    }

    /// `IS_BATTLER_OF_TYPE(battler, type)`.
    fn bm_is_of_type(&self, b: u8, t: u32) -> bool {
        let m = self.battle_mons(b as usize);
        self.get(m.type1()) as u32 == t || self.get(m.type2()) as u32 == t
    }

    /// `gBattleResources->flags`.
    fn bm_resource_flags(&self) -> ResourceFlags {
        self.deref(self.battle_resources().flags())
    }

    /// `gBattleResources->battleScriptsStack`.
    fn bm_scripts_stack(&self) -> BattleScriptsStack {
        self.deref(self.battle_resources().battle_scripts_stack())
    }

    /// `gBattleResources->battleCallbackStack`.
    fn bm_callback_stack(&self) -> BattleCallbacksStack {
        self.deref(self.battle_resources().battle_callback_stack())
    }
}
