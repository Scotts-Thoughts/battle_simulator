//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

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
        self.unsupported("ShouldIgnoreDeoxysForm is not ported")
    }

    /// `static u16 GetDeoxysStat(struct Pokemon *mon, s32 statId)` (pokemon.c:2703)
    #[allow(unused_variables)]
    pub fn get_deoxys_stat(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, stat_id: i32) -> u16 {
        self.unsupported("GetDeoxysStat is not ported")
    }

    /// `void SetDeoxysStats(void)` (pokemon.c:2720)
    #[allow(unused_variables)]
    pub fn set_deoxys_stats(&mut self) {
        self.unsupported("SetDeoxysStats is not ported")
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
        self.unsupported("CalculateBoxMonChecksum is not ported")
    }

    /// `void CalculateMonStats(struct Pokemon *mon)` (pokemon.c:2828)
    #[allow(unused_variables)]
    pub fn calculate_mon_stats(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        self.unsupported("CalculateMonStats is not ported")
    }

    /// `void BoxMonToMon(const struct BoxPokemon *src, struct Pokemon *dest)` (pokemon.c:2898)
    #[allow(unused_variables)]
    pub fn box_mon_to_mon(&mut self, src: u32 /* struct BoxPokemon *src (an address) */, dest: u32 /* struct Pokemon *dest (an address) */) {
        self.unsupported("BoxMonToMon is not ported")
    }

    /// `u8 GetLevelFromMonExp(struct Pokemon *mon)` (pokemon.c:2910)
    #[allow(unused_variables)]
    pub fn get_level_from_mon_exp(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("GetLevelFromMonExp is not ported")
    }

    /// `u8 GetLevelFromBoxMonExp(struct BoxPokemon *boxMon)` (pokemon.c:2922)
    #[allow(unused_variables)]
    pub fn get_level_from_box_mon_exp(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) -> u8 {
        self.unsupported("GetLevelFromBoxMonExp is not ported")
    }

    /// `u16 GiveMoveToMon(struct Pokemon *mon, u16 move)` (pokemon.c:2934)
    #[allow(unused_variables)]
    pub fn give_move_to_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_: u16) -> u16 {
        self.unsupported("GiveMoveToMon is not ported")
    }

    /// `static u16 GiveMoveToBoxMon(struct BoxPokemon *boxMon, u16 move)` (pokemon.c:2939)
    #[allow(unused_variables)]
    pub fn give_move_to_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, move_: u16) -> u16 {
        self.unsupported("GiveMoveToBoxMon is not ported")
    }

    /// `u16 GiveMoveToBattleMon(struct BattlePokemon *mon, u16 move)` (pokemon.c:2957)
    #[allow(unused_variables)]
    pub fn give_move_to_battle_mon(&mut self, mon: u32 /* struct BattlePokemon *mon (an address) */, move_: u16) -> u16 {
        self.unsupported("GiveMoveToBattleMon is not ported")
    }

    /// `void SetMonMoveSlot(struct Pokemon *mon, u16 move, u8 slot)` (pokemon.c:2974)
    #[allow(unused_variables)]
    pub fn set_mon_move_slot(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_: u16, slot: u8) {
        self.unsupported("SetMonMoveSlot is not ported")
    }

    /// `void SetBattleMonMoveSlot(struct BattlePokemon *mon, u16 move, u8 slot)` (pokemon.c:2980)
    #[allow(unused_variables)]
    pub fn set_battle_mon_move_slot(&mut self, mon: u32 /* struct BattlePokemon *mon (an address) */, move_: u16, slot: u8) {
        self.unsupported("SetBattleMonMoveSlot is not ported")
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
        self.unsupported("MonTryLearningNewMove is not ported")
    }

    /// `void DeleteFirstMoveAndGiveMoveToMon(struct Pokemon *mon, u16 move)` (pokemon.c:3046)
    #[allow(unused_variables)]
    pub fn delete_first_move_and_give_move_to_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_: u16) {
        self.unsupported("DeleteFirstMoveAndGiveMoveToMon is not ported")
    }

    /// `void DeleteFirstMoveAndGiveMoveToBoxMon(struct BoxPokemon *boxMon, u16 move)` (pokemon.c:3073)
    #[allow(unused_variables)]
    pub fn delete_first_move_and_give_move_to_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, move_: u16) {
        self.unsupported("DeleteFirstMoveAndGiveMoveToBoxMon is not ported")
    }

    /// `s32 CalculateBaseDamage(struct BattlePokemon *attacker, struct BattlePokemon *defender, u32 move, u16 sideStatus, u16 powerOverride, u8 typeOverride, u8 battlerIdAtk, u8 battlerIdDef)` (pokemon.c:3106)
    #[allow(unused_variables)]
    pub fn calculate_base_damage(&mut self, attacker: u32 /* struct BattlePokemon *attacker (an address) */, defender: u32 /* struct BattlePokemon *defender (an address) */, move_: u32, side_status: u16, power_override: u16, type_override: u8, battler_id_atk: u8, battler_id_def: u8) -> i32 {
        self.unsupported("CalculateBaseDamage is not ported")
    }

    /// `u8 CountAliveMonsInBattle(u8 caseId)` (pokemon.c:3374)
    #[allow(unused_variables)]
    pub fn count_alive_mons_in_battle(&mut self, case_id: u8) -> u8 {
        self.unsupported("CountAliveMonsInBattle is not ported")
    }

    /// `static bool8 ShouldGetStatBadgeBoost(u16 badgeFlag, u8 battlerId)` (pokemon.c:3407)
    #[allow(unused_variables)]
    pub fn should_get_stat_badge_boost(&mut self, badge_flag: u16, battler_id: u8) -> bool {
        self.unsupported("ShouldGetStatBadgeBoost is not ported")
    }

    /// `u8 GetDefaultMoveTarget(u8 battlerId)` (pokemon.c:3421)
    #[allow(unused_variables)]
    pub fn get_default_move_target(&mut self, battler_id: u8) -> u8 {
        self.unsupported("GetDefaultMoveTarget is not ported")
    }

    /// `u8 GetMonGender(struct Pokemon *mon)` (pokemon.c:3447)
    #[allow(unused_variables)]
    pub fn get_mon_gender(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("GetMonGender is not ported")
    }

    /// `u8 GetBoxMonGender(struct BoxPokemon *boxMon)` (pokemon.c:3452)
    #[allow(unused_variables)]
    pub fn get_box_mon_gender(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) -> u8 {
        self.unsupported("GetBoxMonGender is not ported")
    }

    /// `u8 GetGenderFromSpeciesAndPersonality(u16 species, u32 personality)` (pokemon.c:3471)
    #[allow(unused_variables)]
    pub fn get_gender_from_species_and_personality(&mut self, species: u16, personality: u32) -> u8 {
        self.unsupported("GetGenderFromSpeciesAndPersonality is not ported")
    }

    /// `void SetMultiuseSpriteTemplateToPokemon(u16 speciesTag, u8 battlerPosition)` (pokemon.c:3487)
    #[allow(unused_variables)]
    pub fn set_multiuse_sprite_template_to_pokemon(&mut self, species_tag: u16, battler_position: u8) {
        self.unsupported("SetMultiuseSpriteTemplateToPokemon is not ported")
    }

    /// `void SetMultiuseSpriteTemplateToTrainerBack(u16 trainerPicId, u8 battlerPosition)` (pokemon.c:3507)
    #[allow(unused_variables)]
    pub fn set_multiuse_sprite_template_to_trainer_back(&mut self, trainer_pic_id: u16, battler_position: u8) {
        self.unsupported("SetMultiuseSpriteTemplateToTrainerBack is not ported")
    }

    /// `void SetMultiuseSpriteTemplateToTrainerFront(u16 trainerPicId, u8 battlerPosition)` (pokemon.c:3525)
    #[allow(unused_variables)]
    pub fn set_multiuse_sprite_template_to_trainer_front(&mut self, trainer_pic_id: u16, battler_position: u8) {
        self.unsupported("SetMultiuseSpriteTemplateToTrainerFront is not ported")
    }

    /// `static void EncryptBoxMon(struct BoxPokemon *boxMon)` (pokemon.c:3536)
    #[allow(unused_variables)]
    pub fn encrypt_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        self.unsupported("EncryptBoxMon is not ported")
    }

    /// `static void DecryptBoxMon(struct BoxPokemon *boxMon)` (pokemon.c:3546)
    #[allow(unused_variables)]
    pub fn decrypt_box_mon(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        self.unsupported("DecryptBoxMon is not ported")
    }

    /// `static union PokemonSubstruct *GetSubstruct(struct BoxPokemon *boxMon, u32 personality, u8 substructType)` (pokemon.c:3603) (returns `union PokemonSubstruct *`: an address)
    #[allow(unused_variables)]
    pub fn get_substruct(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, personality: u32, substruct_type: u8) -> u32 {
        self.unsupported("GetSubstruct is not ported")
    }

    /// `u32 GetMonData3(struct Pokemon *mon, s32 field, u8 *data)` (pokemon.c:3643)
    #[allow(unused_variables)]
    pub fn get_mon_data3(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, field: i32, data: u32 /* u8 *data (an address) */) -> u32 {
        self.unsupported("GetMonData3 is not ported")
    }

    /// `u32 GetBoxMonData3(struct BoxPokemon *boxMon, s32 field, u8 *data)` (pokemon.c:3717)
    #[allow(unused_variables)]
    pub fn get_box_mon_data3(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, field: i32, data: u32 /* u8 *data (an address) */) -> u32 {
        self.unsupported("GetBoxMonData3 is not ported")
    }

    /// `void SetMonData(struct Pokemon *mon, s32 field, const void *dataArg)` (pokemon.c:4072)
    #[allow(unused_variables)]
    pub fn set_mon_data(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, field: i32, data_arg: u32 /* void *dataArg (an address) */) {
        self.unsupported("SetMonData is not ported")
    }

    /// `void SetBoxMonData(struct BoxPokemon *boxMon, s32 field, const void *dataArg)` (pokemon.c:4116)
    #[allow(unused_variables)]
    pub fn set_box_mon_data(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */, field: i32, data_arg: u32 /* void *dataArg (an address) */) {
        self.unsupported("SetBoxMonData is not ported")
    }

    /// `void CopyMon(void *dest, void *src, size_t size)` (pokemon.c:4378)
    #[allow(unused_variables)]
    pub fn copy_mon(&mut self, dest: u32 /* void *dest (an address) */, src: u32 /* void *src (an address) */, size: u32 /* size_t size */) {
        self.unsupported("CopyMon is not ported")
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
        self.unsupported("CalculatePlayerPartyCount is not ported")
    }

    /// `u8 CalculateEnemyPartyCount(void)` (pokemon.c:4452)
    #[allow(unused_variables)]
    pub fn calculate_enemy_party_count(&mut self) -> u8 {
        self.unsupported("CalculateEnemyPartyCount is not ported")
    }

    /// `u8 GetMonsStateToDoubles(void)` (pokemon.c:4465)
    #[allow(unused_variables)]
    pub fn get_mons_state_to_doubles(&mut self) -> u8 {
        self.unsupported("GetMonsStateToDoubles is not ported")
    }

    /// `u8 GetMonsStateToDoubles_2(void)` (pokemon.c:4485)
    #[allow(unused_variables)]
    pub fn get_mons_state_to_doubles_2(&mut self) -> u8 {
        self.unsupported("GetMonsStateToDoubles_2 is not ported")
    }

    /// `u8 GetAbilityBySpecies(u16 species, u8 abilityNum)` (pokemon.c:4504)
    #[allow(unused_variables)]
    pub fn get_ability_by_species(&mut self, species: u16, ability_num: u8) -> u8 {
        self.unsupported("GetAbilityBySpecies is not ported")
    }

    /// `u8 GetMonAbility(struct Pokemon *mon)` (pokemon.c:4514)
    #[allow(unused_variables)]
    pub fn get_mon_ability(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("GetMonAbility is not ported")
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
        self.unsupported("IsPlayerPartyAndPokemonStorageFull is not ported")
    }

    /// `bool8 IsPokemonStorageFull(void)` (pokemon.c:4578)
    #[allow(unused_variables)]
    pub fn is_pokemon_storage_full(&mut self) -> bool {
        self.unsupported("IsPokemonStorageFull is not ported")
    }

    /// `void GetSpeciesName(u8 *name, u16 species)` (pokemon.c:4590)
    #[allow(unused_variables)]
    pub fn get_species_name(&mut self, name: u32 /* u8 *name (an address) */, species: u16) {
        self.unsupported("GetSpeciesName is not ported")
    }

    /// `u8 CalculatePPWithBonus(u16 move, u8 ppBonuses, u8 moveIndex)` (pokemon.c:4608)
    #[allow(unused_variables)]
    pub fn calculate_pp_with_bonus(&mut self, move_: u16, pp_bonuses: u8, move_index: u8) -> u8 {
        self.unsupported("CalculatePPWithBonus is not ported")
    }

    /// `void RemoveMonPPBonus(struct Pokemon *mon, u8 moveIndex)` (pokemon.c:4614)
    #[allow(unused_variables)]
    pub fn remove_mon_pp_bonus(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, move_index: u8) {
        self.unsupported("RemoveMonPPBonus is not ported")
    }

    /// `void RemoveBattleMonPPBonus(struct BattlePokemon *mon, u8 moveIndex)` (pokemon.c:4621)
    #[allow(unused_variables)]
    pub fn remove_battle_mon_pp_bonus(&mut self, mon: u32 /* struct BattlePokemon *mon (an address) */, move_index: u8) {
        self.unsupported("RemoveBattleMonPPBonus is not ported")
    }

    /// `void CopyPlayerPartyMonToBattleData(u8 battlerId, u8 partyIndex)` (pokemon.c:4626)
    #[allow(unused_variables)]
    pub fn copy_player_party_mon_to_battle_data(&mut self, battler_id: u8, party_index: u8) {
        self.unsupported("CopyPlayerPartyMonToBattleData is not ported")
    }

    /// `bool8 ExecuteTableBasedItemEffect(struct Pokemon *mon, u16 item, u8 partyIndex, u8 moveIndex)` (pokemon.c:4681)
    #[allow(unused_variables)]
    pub fn execute_table_based_item_effect(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, item: u16, party_index: u8, move_index: u8) -> bool {
        self.unsupported("ExecuteTableBasedItemEffect is not ported")
    }

    /// `bool8 PokemonUseItemEffects(struct Pokemon *mon, u16 item, u8 partyIndex, u8 moveIndex, bool8 usedByAI)` (pokemon.c:4713)
    #[allow(unused_variables)]
    pub fn pokemon_use_item_effects(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, item: u16, party_index: u8, move_index: u8, used_by_ai: bool) -> bool {
        self.unsupported("PokemonUseItemEffects is not ported")
    }

    /// `bool8 HealStatusConditions(struct Pokemon *mon, u32 battlePartyId, u32 healMask, u8 battlerId)` (pokemon.c:5264)
    #[allow(unused_variables)]
    pub fn heal_status_conditions(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, battle_party_id: u32, heal_mask: u32, battler_id: u8) -> bool {
        self.unsupported("HealStatusConditions is not ported")
    }

    /// `u8 GetItemEffectParamOffset(u16 itemId, u8 effectByte, u8 effectBit)` (pokemon.c:5282)
    #[allow(unused_variables)]
    pub fn get_item_effect_param_offset(&mut self, item_id: u16, effect_byte: u8, effect_bit: u8) -> u8 {
        self.unsupported("GetItemEffectParamOffset is not ported")
    }

    /// `static void BufferStatRoseMessage(s32 statIdx)` (pokemon.c:5396)
    #[allow(unused_variables)]
    pub fn buffer_stat_rose_message(&mut self, stat_idx: i32) {
        self.unsupported("BufferStatRoseMessage is not ported")
    }

    /// `u8 *UseStatIncreaseItem(u16 itemId)` (pokemon.c:5404) (returns `u8 *`: an address)
    #[allow(unused_variables)]
    pub fn use_stat_increase_item(&mut self, item_id: u16) -> u32 {
        self.unsupported("UseStatIncreaseItem is not ported")
    }

    /// `u8 GetNature(struct Pokemon *mon)` (pokemon.c:5451)
    #[allow(unused_variables)]
    pub fn get_nature(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u8 {
        self.unsupported("GetNature is not ported")
    }

    /// `u8 GetNatureFromPersonality(u32 personality)` (pokemon.c:5456)
    #[allow(unused_variables)]
    pub fn get_nature_from_personality(&mut self, personality: u32) -> u8 {
        self.unsupported("GetNatureFromPersonality is not ported")
    }

    /// `u16 GetEvolutionTargetSpecies(struct Pokemon *mon, u8 mode, u16 evolutionItem)` (pokemon.c:5461)
    #[allow(unused_variables)]
    pub fn get_evolution_target_species(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, mode: u8, evolution_item: u16) -> u16 {
        self.unsupported("GetEvolutionTargetSpecies is not ported")
    }

    /// `u16 HoennPokedexNumToSpecies(u16 hoennNum)` (pokemon.c:5581)
    #[allow(unused_variables)]
    pub fn hoenn_pokedex_num_to_species(&mut self, hoenn_num: u16) -> u16 {
        self.unsupported("HoennPokedexNumToSpecies is not ported")
    }

    /// `u16 NationalPokedexNumToSpecies(u16 nationalNum)` (pokemon.c:5599)
    #[allow(unused_variables)]
    pub fn national_pokedex_num_to_species(&mut self, national_num: u16) -> u16 {
        self.unsupported("NationalPokedexNumToSpecies is not ported")
    }

    /// `u16 NationalToHoennOrder(u16 nationalNum)` (pokemon.c:5617)
    #[allow(unused_variables)]
    pub fn national_to_hoenn_order(&mut self, national_num: u16) -> u16 {
        self.unsupported("NationalToHoennOrder is not ported")
    }

    /// `u16 SpeciesToNationalPokedexNum(u16 species)` (pokemon.c:5635)
    #[allow(unused_variables)]
    pub fn species_to_national_pokedex_num(&mut self, species: u16) -> u16 {
        self.unsupported("SpeciesToNationalPokedexNum is not ported")
    }

    /// `u16 SpeciesToHoennPokedexNum(u16 species)` (pokemon.c:5643)
    #[allow(unused_variables)]
    pub fn species_to_hoenn_pokedex_num(&mut self, species: u16) -> u16 {
        self.unsupported("SpeciesToHoennPokedexNum is not ported")
    }

    /// `u16 HoennToNationalOrder(u16 hoennNum)` (pokemon.c:5651)
    #[allow(unused_variables)]
    pub fn hoenn_to_national_order(&mut self, hoenn_num: u16) -> u16 {
        self.unsupported("HoennToNationalOrder is not ported")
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
        self.unsupported("GetPlayerFlankId is not ported")
    }

    /// `u16 GetLinkTrainerFlankId(u8 linkPlayerId)` (pokemon.c:5798)
    #[allow(unused_variables)]
    pub fn get_link_trainer_flank_id(&mut self, link_player_id: u8) -> u16 {
        self.unsupported("GetLinkTrainerFlankId is not ported")
    }

    /// `s32 GetBattlerMultiplayerId(u16 id)` (pokemon.c:5815)
    #[allow(unused_variables)]
    pub fn get_battler_multiplayer_id(&mut self, id: u16) -> i32 {
        self.unsupported("GetBattlerMultiplayerId is not ported")
    }

    /// `u8 GetTrainerEncounterMusicId(u16 trainerOpponentId)` (pokemon.c:5824)
    #[allow(unused_variables)]
    pub fn get_trainer_encounter_music_id(&mut self, trainer_opponent_id: u16) -> u8 {
        self.unsupported("GetTrainerEncounterMusicId is not ported")
    }

    /// `u16 ModifyStatByNature(u8 nature, u16 stat, u8 statIndex)` (pokemon.c:5834)
    #[allow(unused_variables)]
    pub fn modify_stat_by_nature(&mut self, nature: u8, stat: u16, stat_index: u8) -> u16 {
        self.unsupported("ModifyStatByNature is not ported")
    }

    /// `void AdjustFriendship(struct Pokemon *mon, u8 event)` (pokemon.c:5876)
    #[allow(unused_variables)]
    pub fn adjust_friendship(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, event: u8) {
        self.unsupported("AdjustFriendship is not ported")
    }

    /// `void MonGainEVs(struct Pokemon *mon, u16 defeatedSpecies)` (pokemon.c:5932)
    #[allow(unused_variables)]
    pub fn mon_gain_e_vs(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, defeated_species: u16) {
        self.unsupported("MonGainEVs is not ported")
    }

    /// `u16 GetMonEVCount(struct Pokemon *mon)` (pokemon.c:6011)
    #[allow(unused_variables)]
    pub fn get_mon_ev_count(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> u16 {
        self.unsupported("GetMonEVCount is not ported")
    }

    /// `void RandomlyGivePartyPokerus(struct Pokemon *party)` (pokemon.c:6022)
    #[allow(unused_variables)]
    pub fn randomly_give_party_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */) {
        self.unsupported("RandomlyGivePartyPokerus is not ported")
    }

    /// `u8 CheckPartyPokerus(struct Pokemon *party, u8 selection)` (pokemon.c:6062)
    #[allow(unused_variables)]
    pub fn check_party_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */, selection: u8) -> u8 {
        self.unsupported("CheckPartyPokerus is not ported")
    }

    /// `u8 CheckPartyHasHadPokerus(struct Pokemon *party, u8 selection)` (pokemon.c:6090)
    #[allow(unused_variables)]
    pub fn check_party_has_had_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */, selection: u8) -> u8 {
        self.unsupported("CheckPartyHasHadPokerus is not ported")
    }

    /// `void UpdatePartyPokerusTime(u16 days)` (pokemon.c:6118)
    #[allow(unused_variables)]
    pub fn update_party_pokerus_time(&mut self, days: u16) {
        self.unsupported("UpdatePartyPokerusTime is not ported")
    }

    /// `void PartySpreadPokerus(struct Pokemon *party)` (pokemon.c:6142)
    #[allow(unused_variables)]
    pub fn party_spread_pokerus(&mut self, party: u32 /* struct Pokemon *party (an address) */) {
        self.unsupported("PartySpreadPokerus is not ported")
    }

    /// `bool8 TryIncrementMonLevel(struct Pokemon *mon)` (pokemon.c:6172)
    #[allow(unused_variables)]
    pub fn try_increment_mon_level(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> bool {
        self.unsupported("TryIncrementMonLevel is not ported")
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
    pub fn species_to_pokedex_num(&mut self, species: u16) -> u16 {
        self.unsupported("SpeciesToPokedexNum is not ported")
    }

    /// `bool32 IsSpeciesInHoennDex(u16 species)` (pokemon.c:6359)
    #[allow(unused_variables)]
    pub fn is_species_in_hoenn_dex(&mut self, species: u16) -> bool {
        self.unsupported("IsSpeciesInHoennDex is not ported")
    }

    /// `void ClearBattleMonForms(void)` (pokemon.c:6367)
    #[allow(unused_variables)]
    pub fn clear_battle_mon_forms(&mut self) {
        self.unsupported("ClearBattleMonForms is not ported")
    }

    /// `u16 GetBattleBGM(void)` (pokemon.c:6374)
    #[allow(unused_variables)]
    pub fn get_battle_bgm(&mut self) -> u16 {
        self.unsupported("GetBattleBGM is not ported")
    }

    /// `void PlayBattleBGM(void)` (pokemon.c:6431)
    #[allow(unused_variables)]
    pub fn play_battle_bgm(&mut self) {
        self.unsupported("PlayBattleBGM is not ported")
    }

    /// `void PlayMapChosenOrBattleBGM(u16 songId)` (pokemon.c:6438)
    #[allow(unused_variables)]
    pub fn play_map_chosen_or_battle_bgm(&mut self, song_id: u16) {
        self.unsupported("PlayMapChosenOrBattleBGM is not ported")
    }

    /// `void CreateTask_PlayMapChosenOrBattleBGM(u16 songId)` (pokemon.c:6451)
    #[allow(unused_variables)]
    pub fn create_task_play_map_chosen_or_battle_bgm(&mut self, song_id: u16) {
        self.unsupported("CreateTask_PlayMapChosenOrBattleBGM is not ported")
    }

    /// `static void Task_PlayMapChosenOrBattleBGM(u8 taskId)` (pokemon.c:6462)
    #[allow(unused_variables)]
    pub fn task_play_map_chosen_or_battle_bgm(&mut self, task_id: u8) {
        self.unsupported("Task_PlayMapChosenOrBattleBGM is not ported")
    }

    /// `bool32 IsHMMove2(u16 move)` (pokemon.c:6514)
    #[allow(unused_variables)]
    pub fn is_hm_move2(&mut self, move_: u16) -> bool {
        self.unsupported("IsHMMove2 is not ported")
    }

    /// `bool8 IsMonSpriteNotFlipped(u16 species)` (pokemon.c:6525)
    #[allow(unused_variables)]
    pub fn is_mon_sprite_not_flipped(&mut self, species: u16) -> bool {
        self.unsupported("IsMonSpriteNotFlipped is not ported")
    }

    /// `s8 GetMonFlavorRelation(struct Pokemon *mon, u8 flavor)` (pokemon.c:6530)
    #[allow(unused_variables)]
    pub fn get_mon_flavor_relation(&mut self, mon: u32 /* struct Pokemon *mon (an address) */, flavor: u8) -> i8 {
        self.unsupported("GetMonFlavorRelation is not ported")
    }

    /// `s8 GetFlavorRelationByPersonality(u32 personality, u8 flavor)` (pokemon.c:6536)
    #[allow(unused_variables)]
    pub fn get_flavor_relation_by_personality(&mut self, personality: u32, flavor: u8) -> i8 {
        self.unsupported("GetFlavorRelationByPersonality is not ported")
    }

    /// `bool8 IsTradedMon(struct Pokemon *mon)` (pokemon.c:6542)
    #[allow(unused_variables)]
    pub fn is_traded_mon(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> bool {
        self.unsupported("IsTradedMon is not ported")
    }

    /// `bool8 IsOtherTrainer(u32 otId, u8 *otName)` (pokemon.c:6551)
    #[allow(unused_variables)]
    pub fn is_other_trainer(&mut self, ot_id: u32, ot_name: u32 /* u8 *otName (an address) */) -> bool {
        self.unsupported("IsOtherTrainer is not ported")
    }

    /// `void MonRestorePP(struct Pokemon *mon)` (pokemon.c:6569)
    #[allow(unused_variables)]
    pub fn mon_restore_pp(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) {
        self.unsupported("MonRestorePP is not ported")
    }

    /// `void BoxMonRestorePP(struct BoxPokemon *boxMon)` (pokemon.c:6574)
    #[allow(unused_variables)]
    pub fn box_mon_restore_pp(&mut self, box_mon: u32 /* struct BoxPokemon *boxMon (an address) */) {
        self.unsupported("BoxMonRestorePP is not ported")
    }

    /// `void SetMonPreventsSwitchingString(void)` (pokemon.c:6590)
    #[allow(unused_variables)]
    pub fn set_mon_prevents_switching_string(&mut self) {
        self.unsupported("SetMonPreventsSwitchingString is not ported")
    }

    /// `static s32 GetWildMonTableIdInAlteringCave(u16 species)` (pokemon.c:6609)
    #[allow(unused_variables)]
    pub fn get_wild_mon_table_id_in_altering_cave(&mut self, species: u16) -> i32 {
        self.unsupported("GetWildMonTableIdInAlteringCave is not ported")
    }

    /// `void SetWildMonHeldItem(void)` (pokemon.c:6618)
    #[allow(unused_variables)]
    pub fn set_wild_mon_held_item(&mut self) {
        self.unsupported("SetWildMonHeldItem is not ported")
    }

    /// `bool8 IsMonShiny(struct Pokemon *mon)` (pokemon.c:6673)
    #[allow(unused_variables)]
    pub fn is_mon_shiny(&mut self, mon: u32 /* struct Pokemon *mon (an address) */) -> bool {
        self.unsupported("IsMonShiny is not ported")
    }

    /// `bool8 IsShinyOtIdPersonality(u32 otId, u32 personality)` (pokemon.c:6680)
    #[allow(unused_variables)]
    pub fn is_shiny_ot_id_personality(&mut self, ot_id: u32, personality: u32) -> bool {
        self.unsupported("IsShinyOtIdPersonality is not ported")
    }

    /// `static void Task_AnimateAfterDelay(u8 taskId)` (pokemon.c:6724)
    #[allow(unused_variables)]
    pub fn task_animate_after_delay(&mut self, task_id: u8) {
        self.unsupported("Task_AnimateAfterDelay is not ported")
    }

    /// `static void Task_PokemonSummaryAnimateAfterDelay(u8 taskId)` (pokemon.c:6733)
    #[allow(unused_variables)]
    pub fn task_pokemon_summary_animate_after_delay(&mut self, task_id: u8) {
        self.unsupported("Task_PokemonSummaryAnimateAfterDelay is not ported")
    }

    /// `void BattleAnimateFrontSprite(struct Sprite *sprite, u16 species, bool8 noCry, u8 panMode)` (pokemon.c:6743)
    #[allow(unused_variables)]
    pub fn battle_animate_front_sprite(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16, no_cry: bool, pan_mode: u8) {
        self.unsupported("BattleAnimateFrontSprite is not ported")
    }

    /// `void DoMonFrontSpriteAnimation(struct Sprite *sprite, u16 species, bool8 noCry, u8 panModeAnimFlag)` (pokemon.c:6751)
    #[allow(unused_variables)]
    pub fn do_mon_front_sprite_animation(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16, no_cry: bool, pan_mode_anim_flag: u8) {
        self.unsupported("DoMonFrontSpriteAnimation is not ported")
    }

    /// `void PokemonSummaryDoMonAnimation(struct Sprite *sprite, u16 species, bool8 oneFrame)` (pokemon.c:6798)
    #[allow(unused_variables)]
    pub fn pokemon_summary_do_mon_animation(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16, one_frame: bool) {
        self.unsupported("PokemonSummaryDoMonAnimation is not ported")
    }

    /// `void StopPokemonAnimationDelayTask(void)` (pokemon.c:6819)
    #[allow(unused_variables)]
    pub fn stop_pokemon_animation_delay_task(&mut self) {
        self.unsupported("StopPokemonAnimationDelayTask is not ported")
    }

    /// `void BattleAnimateBackSprite(struct Sprite *sprite, u16 species)` (pokemon.c:6826)
    #[allow(unused_variables)]
    pub fn battle_animate_back_sprite(&mut self, sprite: u32 /* struct Sprite *sprite (an address) */, species: u16) {
        self.unsupported("BattleAnimateBackSprite is not ported")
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
        self.unsupported("FacilityClassToPicIndex is not ported")
    }

    /// `u16 PlayerGenderToFrontTrainerPicId(u8 playerGender)` (pokemon.c:6893)
    #[allow(unused_variables)]
    pub fn player_gender_to_front_trainer_pic_id(&mut self, player_gender: u8) -> u16 {
        self.unsupported("PlayerGenderToFrontTrainerPicId is not ported")
    }

    /// `void HandleSetPokedexFlag(u16 nationalNum, u8 caseId, u32 personality)` (pokemon.c:6901)
    #[allow(unused_variables)]
    pub fn handle_set_pokedex_flag(&mut self, national_num: u16, case_id: u8, personality: u32) {
        self.unsupported("HandleSetPokedexFlag is not ported")
    }

    /// `bool8 HasTwoFramesAnimation(u16 species)` (pokemon.c:6928)
    #[allow(unused_variables)]
    pub fn has_two_frames_animation(&mut self, species: u16) -> bool {
        self.unsupported("HasTwoFramesAnimation is not ported")
    }

    /// `static bool8 ShouldSkipFriendshipChange(void)` (pokemon.c:6936)
    #[allow(unused_variables)]
    pub fn should_skip_friendship_change(&mut self) -> bool {
        self.unsupported("ShouldSkipFriendshipChange is not ported")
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
