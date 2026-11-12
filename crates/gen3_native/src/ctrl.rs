//! The controllers, natively: what `BattleMainCB1` does after `gBattleMainFunc()`, and what each
//! battler's controller does with the command the battle sent it (`gBattleBufferA[battler][0]`).
//!
//! In the game a controller works through its command over frames (animations, text, the player's
//! menus) and then clears its bit of `gBattleControllerExecFlags`. Here it does at once only what
//! the battle logic sees: party data in and out (`GETMONDATA`, `SETMONDATA`...), the replies in
//! `gBattleBufferB` (the player's choices from the strategy, the AI's), experience and level-ups,
//! and the bit cleared.
//!
//! What is not modelled (display state; no battle logic reads it): `gSprites`, `gTasks`,
//! `gBattleSpritesDataPtr` (health boxes, `behindSubstitute`, shiny and status animations), sound,
//! text windows, `gBattle_BG0_X/Y`, `gBattleControllerData` (a sprite or task id), the animation
//! globals (`gAnimMoveTurn`, `gAnimDisableStructPtr`...), and the intermediate values of
//! `gBattlerControllerFuncs` (each command ends with `*BufferExecCompleted`, which sets it back to
//! `*BufferRunCommand`). Battle animations' writes to `gBattleMonForms` (Castform's form change,
//! Transform) are not modelled either; `ClearTemporarySpeciesSpriteData`'s are.

use crate::prelude::*;

/// The party a controller works on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Party {
    Player,
    Enemy,
}

impl<'e> Battle<'e> {
    /// The controllers' turn of the frame: `for (gActiveBattler = 0; gActiveBattler <
    /// gBattlersCount; gActiveBattler++) gBattlerControllerFuncs[gActiveBattler]();` for the
    /// battlers whose command is waiting.
    pub fn run_controllers(&mut self) {
        let count = self.get(self.battlers_count());
        for b in 0..count {
            self.set(self.active_battler(), b);
            let flags = self.get(self.battle_controller_exec_flags());
            if flags & (1 << b) != 0 {
                // The player answers the action menu frames later in the game, after the AI has
                // chosen its action and move (which leaves memory such as
                // gPotentialItemEffectBattler as the AI's last check wrote it): wait until no other
                // controller is busy and the battle has had a few steps to ask the AI for its move.
                if self.get_battler_side(b) == B_SIDE_PLAYER as u8 && self.get(self.battle_buffer_a(b as usize, 0)) as u32 == CONTROLLER_CHOOSEACTION {
                    if flags & !(1u32 << b) != 0 {
                        self.player_wait = 0;
                        continue;
                    }
                    if self.player_wait < 3 {
                        self.player_wait += 1;
                        continue;
                    }
                    self.player_wait = 0;
                }
                self.controller_exec(b);
                if self.stop.is_some() {
                    // The strategy stopped the battle at the player's menu: leave the rest of
                    // the frame as it is.
                    return;
                }
            }
        }
        self.set(self.active_battler(), count);
    }

    /// Battler `battler`'s controller runs the command in `gBattleBufferA[battler]` to the end.
    pub fn controller_exec(&mut self, battler: u8) {
        let flags = self.get(self.battle_type_flags());
        // The battle types whose battlers have other controllers (InitBattleControllers:
        // link, recorded, safari, Wally, the in-game partner, multi battles) and the Frontier.
        // FireRed (InitBattleControllers, InitSinglePlayerBtlControllers): link and multi
        // battles; Safari; the Old Man's tutorial and the first (rival) battle (battler 0 runs
        // SetControllerToOakOrOldMan); the Pokédude's battles (every battler runs
        // SetControllerToPokedude). Those controllers are not ported.
        let other = if self.firered() {
            BATTLE_TYPE_LINK | BATTLE_TYPE_MULTI | BATTLE_TYPE_SAFARI | BATTLE_TYPE_FIRST_BATTLE | firered::BATTLE_TYPE_OLD_MAN_TUTORIAL | firered::BATTLE_TYPE_POKEDUDE
        } else {
            BATTLE_TYPE_LINK
                | BATTLE_TYPE_MULTI
                | BATTLE_TYPE_SAFARI
                | emerald::BATTLE_TYPE_WALLY_TUTORIAL
                | emerald::BATTLE_TYPE_INGAME_PARTNER
                | emerald::BATTLE_TYPE_TOWER_LINK_MULTI
                | emerald::BATTLE_TYPE_RECORDED
                | emerald::BATTLE_TYPE_RECORDED_LINK
                | emerald::BATTLE_TYPE_FRONTIER
        };
        if flags & other != 0 {
            self.unsupported(format!("the controllers of battle type {flags:#x}"));
        }
        // InitSinglePlayerBtlControllers: the player's side has the player's controller, the
        // opponent's side the opponent's (GetBattlerSide); in both games.
        let side = self.get(self.battler_positions(battler as usize)) as u32 & BIT_SIDE;
        if side == B_SIDE_PLAYER {
            self.player_buffer_run_command();
        } else {
            self.opponent_buffer_run_command();
        }
    }

    // --- Helpers the two controllers share --------------------------------------------------------


    /// `gActiveBattler`.
    pub(crate) fn ab(&self) -> usize {
        self.get(self.active_battler()) as usize
    }

    /// `gBattleBufferA[gActiveBattler][i]`.
    pub(crate) fn buf_a(&self, i: usize) -> u8 {
        self.get(self.battle_buffer_a(self.ab(), i))
    }

    /// `&gPlayerParty[i]` / `&gEnemyParty[i]`.
    pub(crate) fn party_mon(&self, p: Party, i: u32) -> u32 {
        match p {
            Party::Player => self.player_party(i as usize).addr,
            Party::Enemy => self.enemy_party(i as usize).addr,
        }
    }

    /// `gUnusedControllerStruct` (`u8 unk:7; u8 flag:1;`).
    pub(crate) fn unused_controller_struct(&self) -> u32 {
        self.sym_addr("gUnusedControllerStruct")
    }

    /// `gUnusedControllerStruct.unk = v`.
    pub(crate) fn set_unused_controller_unk(&mut self, v: u8) {
        let a = self.unused_controller_struct();
        let c = self.r8(a);
        self.w8(a, (c & 0x80) | (v & 0x7F));
    }

    /// `gUnusedControllerStruct.flag = v`.
    pub(crate) fn set_unused_controller_flag(&mut self, v: u8) {
        let a = self.unused_controller_struct();
        let c = self.r8(a);
        self.w8(a, (c & 0x7F) | ((v & 1) << 7));
    }

    /// `gUnusedControllerStruct.flag`.
    pub(crate) fn unused_controller_flag(&self) -> u8 {
        self.r8(self.unused_controller_struct()) >> 7
    }

    /// `CopyPlayerMonData` / `GetOpponentMonData` (battle_controller_player.c:1610,
    /// battle_controller_opponent.c:560: the same code on the two parties): the data
    /// `gBattleBufferA[gActiveBattler][1]` asks for, of party slot `mon_id`, to `dst`; its size.
    ///
    /// `REQUEST_ALL_BATTLE` builds a `struct BattlePokemon` local the code fills only in part:
    /// `statStages`, `ability`, `type1`, `type2`, `unknown`, `status2` and the nickname's bytes
    /// after its terminator keep whatever the stack held, and go to `gBattleBufferB`. Here they are
    /// 0. The battle overwrites the stat stages, types, ability and `status2` on a switch-in
    /// (`Cmd_switchindataupdate`, `SwitchInClearSetData`), but `unknown` and the nickname's tail
    /// stay in `gBattleMons`: the checker must mask them (and `gBattleBufferB` past the bytes
    /// the code wrote).
    pub(crate) fn ctrl_copy_mon_data(&mut self, p: Party, mon_id: u8, dst: u32) -> u32 {
        let mon = self.party_mon(p, mon_id as u32);
        let req = self.buf_a(1) as u32;
        // A request of a single field: the field and its byte count.
        let single: Option<(u32, u32)> = match req {
            REQUEST_SPECIES_BATTLE => Some((MON_DATA_SPECIES, 2)),
            REQUEST_HELDITEM_BATTLE => Some((MON_DATA_HELD_ITEM, 2)),
            REQUEST_MOVE1_BATTLE | REQUEST_MOVE2_BATTLE | REQUEST_MOVE3_BATTLE | REQUEST_MOVE4_BATTLE => Some((MON_DATA_MOVE1 + req - REQUEST_MOVE1_BATTLE, 2)),
            REQUEST_PPMOVE1_BATTLE | REQUEST_PPMOVE2_BATTLE | REQUEST_PPMOVE3_BATTLE | REQUEST_PPMOVE4_BATTLE => Some((MON_DATA_PP1 + req - REQUEST_PPMOVE1_BATTLE, 1)),
            REQUEST_OTID_BATTLE => Some((MON_DATA_OT_ID, 3)),
            REQUEST_EXP_BATTLE => Some((MON_DATA_EXP, 3)),
            REQUEST_HP_EV_BATTLE => Some((MON_DATA_HP_EV, 1)),
            REQUEST_ATK_EV_BATTLE => Some((MON_DATA_ATK_EV, 1)),
            REQUEST_DEF_EV_BATTLE => Some((MON_DATA_DEF_EV, 1)),
            REQUEST_SPEED_EV_BATTLE => Some((MON_DATA_SPEED_EV, 1)),
            REQUEST_SPATK_EV_BATTLE => Some((MON_DATA_SPATK_EV, 1)),
            REQUEST_SPDEF_EV_BATTLE => Some((MON_DATA_SPDEF_EV, 1)),
            REQUEST_FRIENDSHIP_BATTLE => Some((MON_DATA_FRIENDSHIP, 1)),
            REQUEST_POKERUS_BATTLE => Some((MON_DATA_POKERUS, 1)),
            REQUEST_MET_LOCATION_BATTLE => Some((MON_DATA_MET_LOCATION, 1)),
            REQUEST_MET_LEVEL_BATTLE => Some((MON_DATA_MET_LEVEL, 1)),
            REQUEST_MET_GAME_BATTLE => Some((MON_DATA_MET_GAME, 1)),
            REQUEST_POKEBALL_BATTLE => Some((MON_DATA_POKEBALL, 1)),
            REQUEST_HP_IV_BATTLE => Some((MON_DATA_HP_IV, 1)),
            REQUEST_ATK_IV_BATTLE => Some((MON_DATA_ATK_IV, 1)),
            REQUEST_DEF_IV_BATTLE => Some((MON_DATA_DEF_IV, 1)),
            REQUEST_SPEED_IV_BATTLE => Some((MON_DATA_SPEED_IV, 1)),
            REQUEST_SPATK_IV_BATTLE => Some((MON_DATA_SPATK_IV, 1)),
            REQUEST_SPDEF_IV_BATTLE => Some((MON_DATA_SPDEF_IV, 1)),
            REQUEST_PERSONALITY_BATTLE => Some((MON_DATA_PERSONALITY, 4)),
            REQUEST_CHECKSUM_BATTLE => Some((MON_DATA_CHECKSUM, 2)),
            REQUEST_STATUS_BATTLE => Some((MON_DATA_STATUS, 4)),
            REQUEST_LEVEL_BATTLE => Some((MON_DATA_LEVEL, 1)),
            REQUEST_HP_BATTLE => Some((MON_DATA_HP, 2)),
            REQUEST_MAX_HP_BATTLE => Some((MON_DATA_MAX_HP, 2)),
            REQUEST_ATK_BATTLE => Some((MON_DATA_ATK, 2)),
            REQUEST_DEF_BATTLE => Some((MON_DATA_DEF, 2)),
            REQUEST_SPEED_BATTLE => Some((MON_DATA_SPEED, 2)),
            REQUEST_SPATK_BATTLE => Some((MON_DATA_SPATK, 2)),
            REQUEST_SPDEF_BATTLE => Some((MON_DATA_SPDEF, 2)),
            REQUEST_COOL_BATTLE => Some((MON_DATA_COOL, 1)),
            REQUEST_BEAUTY_BATTLE => Some((MON_DATA_BEAUTY, 1)),
            REQUEST_CUTE_BATTLE => Some((MON_DATA_CUTE, 1)),
            REQUEST_SMART_BATTLE => Some((MON_DATA_SMART, 1)),
            REQUEST_TOUGH_BATTLE => Some((MON_DATA_TOUGH, 1)),
            REQUEST_SHEEN_BATTLE => Some((MON_DATA_SHEEN, 1)),
            REQUEST_COOL_RIBBON_BATTLE => Some((MON_DATA_COOL_RIBBON, 1)),
            REQUEST_BEAUTY_RIBBON_BATTLE => Some((MON_DATA_BEAUTY_RIBBON, 1)),
            REQUEST_CUTE_RIBBON_BATTLE => Some((MON_DATA_CUTE_RIBBON, 1)),
            REQUEST_SMART_RIBBON_BATTLE => Some((MON_DATA_SMART_RIBBON, 1)),
            REQUEST_TOUGH_RIBBON_BATTLE => Some((MON_DATA_TOUGH_RIBBON, 1)),
            _ => None,
        };
        if let Some((field, n)) = single {
            // data16 / data32 / dst[0] = GetMonData(...): the low `n` bytes, little-endian.
            let v = self.get_mon_data(mon, field);
            for i in 0..n {
                self.w8(dst + i, (v >> (8 * i)) as u8);
            }
            return n;
        }
        match req {
            REQUEST_ALL_BATTLE => {
                let size = BattlePokemon::sizeof(self.l);
                let at = self.tmp(size as usize); // struct BattlePokemon battleMon (see above)
                let bm = BattlePokemon::at(at, self.l);
                let v = self.get_mon_data(mon, MON_DATA_SPECIES);
                self.set(bm.species(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_HELD_ITEM);
                self.set(bm.item(), v as u16);
                for i in 0..MAX_MON_MOVES {
                    let v = self.get_mon_data(mon, MON_DATA_MOVE1 + i);
                    self.set(bm.moves(i as usize), v as u16);
                    let v = self.get_mon_data(mon, MON_DATA_PP1 + i);
                    self.set(bm.pp(i as usize), v as u8);
                }
                let v = self.get_mon_data(mon, MON_DATA_PP_BONUSES);
                self.set(bm.pp_bonuses(), v as u8);
                let v = self.get_mon_data(mon, MON_DATA_FRIENDSHIP);
                self.set(bm.friendship(), v as u8);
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
                let v = self.get_mon_data(mon, MON_DATA_LEVEL);
                self.set(bm.level(), v as u8);
                let v = self.get_mon_data(mon, MON_DATA_HP);
                self.set(bm.hp(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_MAX_HP);
                self.set(bm.max_hp(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_ATK);
                self.set(bm.attack(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_DEF);
                self.set(bm.defense(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_SPEED);
                self.set(bm.speed(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_SPATK);
                self.set(bm.sp_attack(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_SPDEF);
                self.set(bm.sp_defense(), v as u16);
                let v = self.get_mon_data(mon, MON_DATA_IS_EGG);
                self.set(bm.is_egg(), v);
                let v = self.get_mon_data(mon, MON_DATA_ABILITY_NUM);
                self.set(bm.ability_num(), v);
                let v = self.get_mon_data(mon, MON_DATA_OT_ID);
                self.set(bm.ot_id(), v);
                let nickname = self.tmp(POKEMON_NAME_LENGTH as usize + 1); // u8 nickname[POKEMON_NAME_BUFFER_SIZE]
                self.get_mon_data3(mon, MON_DATA_NICKNAME as i32, nickname);
                let nick_dst = bm.nickname(0).addr;
                self.ctrl_string_copy_nickname(nick_dst, nickname);
                let ot_dst = bm.ot_name(0).addr;
                self.get_mon_data3(mon, MON_DATA_OT_NAME as i32, ot_dst);
                for i in 0..size {
                    let v = self.r8(at + i);
                    self.w8(dst + i, v);
                }
                size
            }
            REQUEST_MOVES_PP_BATTLE => {
                // struct MovePpInfo { u16 moves[4]; u8 pp[4]; u8 ppBonuses; } (10 bytes with padding)
                let at = self.tmp(MOVE_PP_INFO_SIZE as usize);
                for i in 0..MAX_MON_MOVES {
                    let v = self.get_mon_data(mon, MON_DATA_MOVE1 + i);
                    self.w16(at + 2 * i, v as u16);
                    let v = self.get_mon_data(mon, MON_DATA_PP1 + i);
                    self.w8(at + 8 + i, v as u8);
                }
                let v = self.get_mon_data(mon, MON_DATA_PP_BONUSES);
                self.w8(at + 12, v as u8);
                for i in 0..MOVE_PP_INFO_SIZE {
                    let v = self.r8(at + i);
                    self.w8(dst + i, v);
                }
                MOVE_PP_INFO_SIZE
            }
            REQUEST_PP_DATA_BATTLE => {
                let mut size = 0;
                while size < MAX_MON_MOVES {
                    let v = self.get_mon_data(mon, MON_DATA_PP1 + size);
                    self.w8(dst + size, v as u8);
                    size += 1;
                }
                let v = self.get_mon_data(mon, MON_DATA_PP_BONUSES);
                self.w8(dst + size, v as u8);
                size + 1
            }
            REQUEST_ALL_IVS_BATTLE => {
                let fields = [MON_DATA_HP_IV, MON_DATA_ATK_IV, MON_DATA_DEF_IV, MON_DATA_SPEED_IV, MON_DATA_SPATK_IV, MON_DATA_SPDEF_IV];
                for (i, f) in fields.into_iter().enumerate() {
                    let v = self.get_mon_data(mon, f);
                    self.w8(dst + i as u32, v as u8);
                }
                6
            }
            // REQUEST_UNUSED_13..16 and anything else: no case, size 0.
            _ => 0,
        }
    }

    /// `SetPlayerMonData` / `SetOpponentMonData` (battle_controller_player.c:1952,
    /// battle_controller_opponent.c:902; the player's also calls `HandleLowHpMusicChange`, which
    /// is sound): party slot `mon_id` takes the data in `gBattleBufferA[gActiveBattler][3..]`.
    pub(crate) fn ctrl_set_mon_data(&mut self, p: Party, mon_id: u8) {
        let mon = self.party_mon(p, mon_id as u32);
        let ab = self.ab();
        let base = self.battle_buffer_a(ab, 3).addr; // battlePokemon / moveData / &gBattleBufferA[gActiveBattler][3]
        let req = self.buf_a(1) as u32;
        let single: Option<u32> = match req {
            REQUEST_SPECIES_BATTLE => Some(MON_DATA_SPECIES),
            REQUEST_HELDITEM_BATTLE => Some(MON_DATA_HELD_ITEM),
            REQUEST_MOVE1_BATTLE | REQUEST_MOVE2_BATTLE | REQUEST_MOVE3_BATTLE | REQUEST_MOVE4_BATTLE => Some(MON_DATA_MOVE1 + req - REQUEST_MOVE1_BATTLE),
            REQUEST_PPMOVE1_BATTLE | REQUEST_PPMOVE2_BATTLE | REQUEST_PPMOVE3_BATTLE | REQUEST_PPMOVE4_BATTLE => Some(MON_DATA_PP1 + req - REQUEST_PPMOVE1_BATTLE),
            REQUEST_OTID_BATTLE => Some(MON_DATA_OT_ID),
            REQUEST_EXP_BATTLE => Some(MON_DATA_EXP),
            REQUEST_HP_EV_BATTLE => Some(MON_DATA_HP_EV),
            REQUEST_ATK_EV_BATTLE => Some(MON_DATA_ATK_EV),
            REQUEST_DEF_EV_BATTLE => Some(MON_DATA_DEF_EV),
            REQUEST_SPEED_EV_BATTLE => Some(MON_DATA_SPEED_EV),
            REQUEST_SPATK_EV_BATTLE => Some(MON_DATA_SPATK_EV),
            REQUEST_SPDEF_EV_BATTLE => Some(MON_DATA_SPDEF_EV),
            REQUEST_FRIENDSHIP_BATTLE => Some(MON_DATA_FRIENDSHIP),
            REQUEST_POKERUS_BATTLE => Some(MON_DATA_POKERUS),
            REQUEST_MET_LOCATION_BATTLE => Some(MON_DATA_MET_LOCATION),
            REQUEST_MET_LEVEL_BATTLE => Some(MON_DATA_MET_LEVEL),
            REQUEST_MET_GAME_BATTLE => Some(MON_DATA_MET_GAME),
            REQUEST_POKEBALL_BATTLE => Some(MON_DATA_POKEBALL),
            REQUEST_HP_IV_BATTLE => Some(MON_DATA_HP_IV),
            REQUEST_ATK_IV_BATTLE => Some(MON_DATA_ATK_IV),
            REQUEST_DEF_IV_BATTLE => Some(MON_DATA_DEF_IV),
            REQUEST_SPEED_IV_BATTLE => Some(MON_DATA_SPEED_IV),
            REQUEST_SPATK_IV_BATTLE => Some(MON_DATA_SPATK_IV),
            REQUEST_SPDEF_IV_BATTLE => Some(MON_DATA_SPDEF_IV),
            REQUEST_PERSONALITY_BATTLE => Some(MON_DATA_PERSONALITY),
            REQUEST_CHECKSUM_BATTLE => Some(MON_DATA_CHECKSUM),
            REQUEST_STATUS_BATTLE => Some(MON_DATA_STATUS),
            REQUEST_LEVEL_BATTLE => Some(MON_DATA_LEVEL),
            REQUEST_HP_BATTLE => Some(MON_DATA_HP),
            REQUEST_MAX_HP_BATTLE => Some(MON_DATA_MAX_HP),
            REQUEST_ATK_BATTLE => Some(MON_DATA_ATK),
            REQUEST_DEF_BATTLE => Some(MON_DATA_DEF),
            REQUEST_SPEED_BATTLE => Some(MON_DATA_SPEED),
            REQUEST_SPATK_BATTLE => Some(MON_DATA_SPATK),
            REQUEST_SPDEF_BATTLE => Some(MON_DATA_SPDEF),
            REQUEST_COOL_BATTLE => Some(MON_DATA_COOL),
            REQUEST_BEAUTY_BATTLE => Some(MON_DATA_BEAUTY),
            REQUEST_CUTE_BATTLE => Some(MON_DATA_CUTE),
            REQUEST_SMART_BATTLE => Some(MON_DATA_SMART),
            REQUEST_TOUGH_BATTLE => Some(MON_DATA_TOUGH),
            REQUEST_SHEEN_BATTLE => Some(MON_DATA_SHEEN),
            REQUEST_COOL_RIBBON_BATTLE => Some(MON_DATA_COOL_RIBBON),
            REQUEST_BEAUTY_RIBBON_BATTLE => Some(MON_DATA_BEAUTY_RIBBON),
            REQUEST_CUTE_RIBBON_BATTLE => Some(MON_DATA_CUTE_RIBBON),
            REQUEST_SMART_RIBBON_BATTLE => Some(MON_DATA_SMART_RIBBON),
            REQUEST_TOUGH_RIBBON_BATTLE => Some(MON_DATA_TOUGH_RIBBON),
            _ => None,
        };
        if let Some(field) = single {
            self.set_mon_data(mon, field as i32, base);
            return;
        }
        match req {
            REQUEST_ALL_BATTLE => {
                let bp = BattlePokemon::at(base, self.l);
                self.set_mon_data(mon, MON_DATA_SPECIES as i32, bp.species().addr);
                self.set_mon_data(mon, MON_DATA_HELD_ITEM as i32, bp.item().addr);
                for i in 0..MAX_MON_MOVES {
                    self.set_mon_data(mon, (MON_DATA_MOVE1 + i) as i32, bp.moves(i as usize).addr);
                    self.set_mon_data(mon, (MON_DATA_PP1 + i) as i32, bp.pp(i as usize).addr);
                }
                self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, bp.pp_bonuses().addr);
                self.set_mon_data(mon, MON_DATA_FRIENDSHIP as i32, bp.friendship().addr);
                self.set_mon_data(mon, MON_DATA_EXP as i32, bp.experience().addr);
                // u8 iv; iv = battlePokemon->xIV; SetMonData(..., &iv)
                let ivs = [
                    (bp.hp_iv(), MON_DATA_HP_IV),
                    (bp.attack_iv(), MON_DATA_ATK_IV),
                    (bp.defense_iv(), MON_DATA_DEF_IV),
                    (bp.speed_iv(), MON_DATA_SPEED_IV),
                    (bp.sp_attack_iv(), MON_DATA_SPATK_IV),
                    (bp.sp_defense_iv(), MON_DATA_SPDEF_IV),
                ];
                for (bf, field) in ivs {
                    let iv = self.get(bf) as u8;
                    let p = self.tmp_u8(iv);
                    self.set_mon_data(mon, field as i32, p);
                }
                self.set_mon_data(mon, MON_DATA_PERSONALITY as i32, bp.personality().addr);
                self.set_mon_data(mon, MON_DATA_STATUS as i32, bp.status1().addr);
                self.set_mon_data(mon, MON_DATA_LEVEL as i32, bp.level().addr);
                self.set_mon_data(mon, MON_DATA_HP as i32, bp.hp().addr);
                self.set_mon_data(mon, MON_DATA_MAX_HP as i32, bp.max_hp().addr);
                self.set_mon_data(mon, MON_DATA_ATK as i32, bp.attack().addr);
                self.set_mon_data(mon, MON_DATA_DEF as i32, bp.defense().addr);
                self.set_mon_data(mon, MON_DATA_SPEED as i32, bp.speed().addr);
                self.set_mon_data(mon, MON_DATA_SPATK as i32, bp.sp_attack().addr);
                self.set_mon_data(mon, MON_DATA_SPDEF as i32, bp.sp_defense().addr);
            }
            REQUEST_MOVES_PP_BATTLE => {
                for i in 0..MAX_MON_MOVES {
                    self.set_mon_data(mon, (MON_DATA_MOVE1 + i) as i32, base + 2 * i);
                    self.set_mon_data(mon, (MON_DATA_PP1 + i) as i32, base + 8 + i);
                }
                self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, base + 12);
            }
            REQUEST_PP_DATA_BATTLE => {
                self.set_mon_data(mon, MON_DATA_PP1 as i32, base);
                self.set_mon_data(mon, MON_DATA_PP2 as i32, base + 1);
                self.set_mon_data(mon, MON_DATA_PP3 as i32, base + 2);
                self.set_mon_data(mon, MON_DATA_PP4 as i32, base + 3);
                self.set_mon_data(mon, MON_DATA_PP_BONUSES as i32, base + 4);
            }
            REQUEST_ALL_IVS_BATTLE => {
                self.set_mon_data(mon, MON_DATA_HP_IV as i32, base);
                self.set_mon_data(mon, MON_DATA_ATK_IV as i32, base + 1);
                self.set_mon_data(mon, MON_DATA_DEF_IV as i32, base + 2);
                self.set_mon_data(mon, MON_DATA_SPEED_IV as i32, base + 3);
                self.set_mon_data(mon, MON_DATA_SPATK_IV as i32, base + 4);
                self.set_mon_data(mon, MON_DATA_SPDEF_IV as i32, base + 5);
            }
            _ => {}
        }
    }

    /// `PlayerHandleGetMonData` / `OpponentHandleGetMonData` up to the emit: the data for one
    /// mon (`gBattleBufferA[..][2] == 0`: the battler's own) or for each bit of the mask.
    pub(crate) fn ctrl_handle_get_mon_data(&mut self, p: Party) {
        // u8 monData[sizeof(struct Pokemon) * 2 + 56]
        let mon_data = self.tmp(Pokemon::sizeof(self.l) as usize * 2 + 56);
        let mut size: u32 = 0;
        let ab = self.ab();
        if self.buf_a(2) == 0 {
            let idx = self.get(self.battler_party_indexes(ab)) as u8;
            size += self.ctrl_copy_mon(p, idx, mon_data);
        } else {
            let mut mon_to_check = self.buf_a(2);
            for i in 0..PARTY_SIZE as u8 {
                if mon_to_check & 1 != 0 {
                    size += self.ctrl_copy_mon(p, i, mon_data + size);
                }
                mon_to_check >>= 1;
            }
        }
        self.btl_controller_emit_data_transfer(BUFFER_B as u8, size as u16, mon_data);
    }

    fn ctrl_copy_mon(&mut self, p: Party, mon_id: u8, dst: u32) -> u32 {
        match p {
            Party::Player => self.copy_player_mon_data(mon_id, dst),
            Party::Enemy => self.get_opponent_mon_data(mon_id, dst),
        }
    }

    /// `PlayerHandleGetRawMonData` / `OpponentHandleGetRawMonData` up to the emit.
    pub(crate) fn ctrl_handle_get_raw_mon_data(&mut self, p: Party) {
        let ab = self.ab();
        let at = self.tmp(BattlePokemon::sizeof(self.l) as usize + 256); // struct BattlePokemon battleMon
        let idx = self.get(self.battler_party_indexes(ab)) as u32;
        let src = self.party_mon(p, idx) + self.buf_a(1) as u32;
        let dst = at + self.buf_a(1) as u32;
        let mut i: u8 = 0;
        while i < self.buf_a(2) {
            let v = self.r8(src + i as u32);
            self.w8(dst + i as u32, v);
            i = i.wrapping_add(1);
        }
        let n = self.buf_a(2);
        self.btl_controller_emit_data_transfer(BUFFER_B as u8, n as u16, dst);
    }

    /// `PlayerHandleSetMonData` / `OpponentHandleSetMonData` up to the completion.
    pub(crate) fn ctrl_handle_set_mon_data(&mut self, p: Party) {
        let ab = self.ab();
        if self.buf_a(2) == 0 {
            let idx = self.get(self.battler_party_indexes(ab)) as u8;
            self.ctrl_set_mon(p, idx);
        } else {
            let mut mon_to_check = self.buf_a(2);
            for i in 0..PARTY_SIZE as u8 {
                if mon_to_check & 1 != 0 {
                    self.ctrl_set_mon(p, i);
                }
                mon_to_check >>= 1;
            }
        }
    }

    fn ctrl_set_mon(&mut self, p: Party, mon_id: u8) {
        match p {
            Party::Player => self.set_player_mon_data(mon_id),
            Party::Enemy => self.set_opponent_mon_data(mon_id),
        }
    }

    /// `PlayerHandleSetRawMonData` / `OpponentHandleSetRawMonData` up to the completion.
    pub(crate) fn ctrl_handle_set_raw_mon_data(&mut self, p: Party) {
        let ab = self.ab();
        let idx = self.get(self.battler_party_indexes(ab)) as u32;
        let dst = self.party_mon(p, idx) + self.buf_a(1) as u32;
        let mut i: u8 = 0;
        while i < self.buf_a(2) {
            let v = self.buf_a(3 + i as usize);
            self.w8(dst + i as u32, v);
            i = i.wrapping_add(1);
        }
    }

    /// `MOVEANIMATION`'s write the battle can see (both controllers): `gTransformedPersonalities
    /// [gActiveBattler] = gAnimDisableStructPtr->transformedMonPersonality`, with
    /// `gAnimDisableStructPtr = &gBattleBufferA[gActiveBattler][16]`. The other `gAnim*`
    /// globals and the animation itself are display.
    pub(crate) fn ctrl_move_animation_personality(&mut self) {
        let ab = self.ab();
        let ds = DisableStruct::at(self.battle_buffer_a(ab, 16).addr, self.l);
        let v = self.get(ds.transformed_mon_personality());
        self.set(self.transformed_personalities(ab), v);
    }

    /// `StringCopy_Nickname(dest, src)` (string_util.c:28).
    pub(crate) fn ctrl_string_copy_nickname(&mut self, dest: u32, src: u32) -> u32 {
        let limit = POKEMON_NAME_LENGTH;
        let mut i: u32 = 0;
        while i < limit {
            let c = self.r8(src + i);
            self.w8(dest + i, c);
            if c == EOS {
                return dest + i;
            }
            i += 1;
        }
        self.w8(dest + i, EOS);
        dest + i
    }
}

/// `sizeof(struct MovePpInfo)`: `u16 moves[4]; u8 pp[4]; u8 ppBonuses;` padded to 14.
const MOVE_PP_INFO_SIZE: u32 = 14;
/// `EOS`.
const EOS: u8 = 0xFF;
