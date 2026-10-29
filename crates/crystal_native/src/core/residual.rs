//! `core.asm`: residual damage and what happens between turns (`ResidualDamage` through
//! `RestoreHP`: poison, burn, Leech Seed, Nightmare, Curse, Perish Song, trapping moves,
//! Leftovers, Mystery Berry, Future Sight, thawing, Safeguard, the screens, the weather, and the
//! HP helpers), Spikes, Pursuit on a switch, and the held items that act on their own
//! (`HandleHealingItems` through `GetOTPartymonItem`, and `consume_held_item.asm`). The item
//! tables (`ConsumableEffects`, `HeldStatusHealingEffects`, `HeldStatUpItems`) are read from the
//! ROM.
//!
//! Left out, as display only: text boxes (and the names fetched for them: `GetItemName`,
//! `GetMoveName`, `CopyName2` into `wStringBuffer1`), the HP bar animation and the HUDs
//! (`UpdateHPBar`'s `AnimateHPBar`, `UpdateBattleHuds`, `RefreshBattleHuds`), palettes, sound,
//! delays and the `GameStats*` counters. Animations keep the ids the game leaves in
//! `wFXAnimID` and `wNumHits` (`PlayBattleAnim` draws no random numbers).
//!
//! Most routines here do the player's side, then the enemy's; when `hSerialConnectionStatus` is
//! `USING_EXTERNAL_CLOCK` (the other side of a link battle) the enemy's goes first. Both orders
//! are ported, and `hBattleTurn` is left as the game leaves it.

use crate::consts::*;
use crate::home::percent;
use crate::{Battle, Event};

/// `USING_EXTERNAL_CLOCK` (`constants/serial_constants.asm`).
const USING_EXTERNAL_CLOCK: u8 = 0x01;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.residual`. RAM symbols are used
    /// through their `.addr`.
    ResidualSyms: crystal::Sym, |s| s;
    // RAM
    wPlayerTrappingMove, wEnemyTrappingMove, wWildMonMoves, wWildMonPP, wTextDecimalByte,
    wTempByteValue, wFailedMessage, wOTPartyMon1Status,
    // ROM: the held item tables, and the routines `HeldStatUpItems` points to.
    ConsumableEffects, HeldStatusHealingEffects, HeldStatUpItems,
    BattleCommand_AttackUp, BattleCommand_DefenseUp, BattleCommand_SpeedUp, BattleCommand_SpecialAttackUp,
    BattleCommand_SpecialDefenseUp, BattleCommand_AccuracyUp, BattleCommand_EvasionUp,
}

/// `hSerialConnectionStatus` is `USING_EXTERNAL_CLOCK`: the enemy's side is done first.
fn enemy_first(b: &Battle) -> bool {
    b.r(b.e.ram.hSerialConnectionStatus) == USING_EXTERNAL_CLOCK
}

/// `GetPartyLocation`: party struct `index` of the array at `base`.
fn party_location(base: u16, index: u8) -> u16 {
    base + index as u16 * PARTYMON_STRUCT_LENGTH as u16
}

/// `Call_PlayBattleAnim` (and `Call_PlayBattleAnim_OnlyIfVisible` when `only_if_visible`: not
/// while the user is in the air or underground): the animation id left in `wFXAnimID`.
fn play_anim(b: &mut Battle, de: u16, only_if_visible: bool) {
    if only_if_visible && b.var(BATTLE_VARS_SUBSTATUS3) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) != 0 {
        return;
    }
    b.play_fx_anim_id(de);
}

/// `UpdateHPBar`: which HP bar (`wWhichHPBar`: 1 for the player's, 0 for the enemy's) by
/// `hBattleTurn`; the animation itself is display.
fn update_hp_bar(b: &mut Battle) {
    let which = if b.player_turn() { 1 } else { 0 };
    let a = b.e.ram.wWhichHPBar;
    b.w(a, which);
}

impl Battle<'_> {
    // --- residual damage ------------------------------------------------------------------------

    /// `ResidualDamage`: poison, burn, Leech Seed, Nightmare, Curse on the user. True (z) when
    /// the user fainted, before or from it. (Sandstorm is in [`Battle::handle_weather`].)
    pub(crate) fn residual_damage(&mut self) -> bool {
        let r = &self.e.ram;
        if self.user_fainted() {
            return true;
        }

        let status = self.var(BATTLE_VARS_STATUS) & (1 << PSN | 1 << BRN);
        if status != 0 {
            let anim = if status & (1 << BRN) != 0 { ANIM_BRN } else { ANIM_PSN };
            self.w(r.wNumHits, 0);
            play_anim(self, anim, true);
            let mut bc = self.get_eighth_max_hp();
            let de = self.user(r.wPlayerToxicCount, r.wEnemyToxicCount);
            if self.var(BATTLE_VARS_SUBSTATUS5) & (1 << SUBSTATUS_TOXIC) != 0 {
                // A sixteenth times the toxic count, the count going up first (`add hl, bc`
                // count times: 256 times when it wraps to 0, and 16 bits).
                let sixteenth = self.get_sixteenth_max_hp();
                let n = self.r(de).wrapping_add(1);
                self.w(de, n);
                let times = if n == 0 { 256 } else { n as u32 };
                bc = (sixteenth as u32 * times) as u16;
            }
            self.subtract_hp_from_user(bc);
        }

        if self.user_fainted() {
            return true;
        }
        if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_LEECH_SEED) != 0 {
            self.switch_turn();
            self.w(r.wNumHits, 0);
            // (The seeder's animation: not when the seeded one is in the air or underground,
            // nor when the seeder is.)
            if self.var(BATTLE_VARS_SUBSTATUS3_OPP) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) == 0 {
                play_anim(self, ANIM_SAP, true);
            }
            self.switch_turn();
            let bc = self.get_eighth_max_hp();
            // The seeder gets what was taken (no more than the HP there was).
            let bc = self.subtract_hp_from_user(bc);
            self.restore_hp(bc);
        }

        if self.user_fainted() {
            return true;
        }
        if self.var(BATTLE_VARS_SUBSTATUS1) & (1 << SUBSTATUS_NIGHTMARE) != 0 {
            self.w(r.wNumHits, 0);
            play_anim(self, ANIM_IN_NIGHTMARE, true);
            let bc = self.get_quarter_max_hp();
            self.subtract_hp_from_user(bc);
        }

        if self.user_fainted() {
            return true;
        }
        if self.var(BATTLE_VARS_SUBSTATUS1) & (1 << SUBSTATUS_CURSE) != 0 {
            self.w(r.wNumHits, 0);
            play_anim(self, ANIM_IN_NIGHTMARE, true);
            let bc = self.get_quarter_max_hp();
            self.subtract_hp_from_user(bc);
        }

        self.user_fainted()
    }

    // --- Perish Song, trapping moves ------------------------------------------------------------

    /// `HandlePerishSong`: each side's count goes down; at 0 the Pokémon faints (HP 0 in the
    /// battle struct and the party struct).
    pub(crate) fn handle_perish_song(&mut self) {
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_perish_song_do_it();
            self.set_player_turn();
            self.handle_perish_song_do_it();
        } else {
            self.set_player_turn();
            self.handle_perish_song_do_it();
            self.set_enemy_turn();
            self.handle_perish_song_do_it();
        }
    }

    /// `HandlePerishSong.do_it`.
    fn handle_perish_song_do_it(&mut self) {
        let r = &self.e.ram;
        let count_at = self.user(r.wPlayerPerishCount, r.wEnemyPerishCount);
        if self.var(BATTLE_VARS_SUBSTATUS1) & (1 << SUBSTATUS_PERISH) == 0 {
            return;
        }
        let c = self.r(count_at).wrapping_sub(1);
        self.w(count_at, c);
        self.w(self.e.residual.wTextDecimalByte.addr, c);
        if c != 0 {
            return;
        }
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1);
        self.res(s1, SUBSTATUS_PERISH);
        self.emit(Event::Changed);
        if self.player_turn() {
            let old = self.r16(r.wBattleMonHP);
            self.w16(r.wBattleMonHP, 0);
            let party = party_location(r.wPartyMon1HP, self.r(r.wCurBattleMon));
            self.w16(party, 0);
            self.damage_event(true, old);
        } else {
            let old = self.r16(r.wEnemyMonHP);
            self.w16(r.wEnemyMonHP, 0);
            self.damage_event(false, old);
            if self.r(r.wBattleMode) == 1 {
                return;
            }
            let party = party_location(r.wOTPartyMon1HP, self.r(r.wCurOTMon));
            self.w16(party, 0);
        }
    }

    /// `HandleWrap`: a sixteenth of max HP from each side caught in a trapping move, until the
    /// count runs out (not through a substitute).
    pub(crate) fn handle_wrap(&mut self) {
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_wrap_do_it();
            self.set_player_turn();
            self.handle_wrap_do_it();
        } else {
            self.set_player_turn();
            self.handle_wrap_do_it();
            self.set_enemy_turn();
            self.handle_wrap_do_it();
        }
    }

    /// `HandleWrap.do_it`.
    fn handle_wrap_do_it(&mut self) {
        let r = &self.e.ram;
        let rs = &self.e.residual;
        let (count_at, move_at) = if self.player_turn() {
            (r.wPlayerWrapCount, rs.wPlayerTrappingMove.addr)
        } else {
            (r.wEnemyWrapCount, rs.wEnemyTrappingMove.addr)
        };
        if self.r(count_at) == 0 {
            return;
        }
        if self.var(BATTLE_VARS_SUBSTATUS4) & (1 << SUBSTATUS_SUBSTITUTE) != 0 {
            return;
        }
        let mv = self.r(move_at);
        self.w(r.wNamedObjectIndex, mv);
        self.w(r.wFXAnimID, mv);
        let c = self.r(count_at).wrapping_sub(1);
        self.w(count_at, c);
        if c == 0 {
            // .release_from_bounds
            self.emit(Event::Changed);
            return;
        }
        if self.var(BATTLE_VARS_SUBSTATUS3) & (1 << SUBSTATUS_FLYING | 1 << SUBSTATUS_UNDERGROUND) == 0 {
            self.switch_turn();
            self.w(r.wNumHits, 0);
            self.w(r.wFXAnimID + 1, 0);
            self.switch_turn();
        }
        let bc = self.get_sixteenth_max_hp();
        self.subtract_hp_from_user(bc);
    }

    // --- Leftovers, Mystery Berry ---------------------------------------------------------------

    /// `HandleLeftovers`: a sixteenth of max HP back for a side holding Leftovers. (A side that
    /// healed leaves `hBattleTurn` switched, as the game does.)
    pub(crate) fn handle_leftovers(&mut self) {
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_leftovers_do_it();
            self.set_player_turn();
            self.handle_leftovers_do_it();
        } else {
            self.set_player_turn();
            self.handle_leftovers_do_it();
            self.set_enemy_turn();
            self.handle_leftovers_do_it();
        }
    }

    /// `HandleLeftovers.do_it`.
    fn handle_leftovers_do_it(&mut self) {
        let r = &self.e.ram;
        let item = self.get_user_item();
        let id = self.r(item.at);
        self.w(r.wNamedObjectIndex, id);
        if item.effect != HELD_LEFTOVERS {
            return;
        }
        let hp_at = self.user(r.wBattleMonHP, r.wEnemyMonHP);
        if self.r16(hp_at) == self.r16(hp_at + 2) {
            return;
        }
        let bc = self.get_sixteenth_max_hp();
        self.switch_turn();
        self.restore_hp(bc);
    }

    /// `HandleMysteryberry`: a held Mystery Berry gives 5 PP (1 to Sketch) to the first move
    /// with none left, in the party struct and (unless transformed, or the move is not the
    /// same) the battle struct, and is used up.
    pub(crate) fn handle_mysteryberry(&mut self) {
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_mysteryberry_do_it();
            self.set_player_turn();
            self.handle_mysteryberry_do_it();
        } else {
            self.set_player_turn();
            self.handle_mysteryberry_do_it();
            self.set_enemy_turn();
            self.handle_mysteryberry_do_it();
        }
    }

    /// `HandleMysteryberry.do_it`.
    fn handle_mysteryberry_do_it(&mut self) {
        let r = &self.e.ram;
        let rs = &self.e.residual;
        if self.get_user_item().effect != HELD_RESTORE_PP {
            return;
        }
        let cur = self.r(r.wCurBattleMon);
        let mut de = party_location(r.wPartyMon1PP, cur);
        let mut hl = party_location(r.wPartyMon1Moves, cur);
        if !self.player_turn() {
            de = rs.wWildMonPP.addr;
            hl = rs.wWildMonMoves.addr;
            if self.r(r.wBattleMode) != 1 {
                let ot = self.r(r.wCurOTMon);
                de = party_location(r.wOTPartyMon1PP, ot);
                hl = party_location(r.wOTPartyMon1Moves, ot);
            }
        }
        // .loop: the first move with no PP.
        let mut c = 0u8;
        loop {
            if self.r(hl) == 0 {
                return;
            }
            if self.r(de) & PP_MASK == 0 {
                break;
            }
            hl += 1;
            de += 1;
            c += 1;
            if c == NUM_MOVES {
                return;
            }
        }
        // .restore ("lousy hack": Sketch gets 1).
        let mv = self.r(hl);
        let b = if mv == SKETCH { 1 } else { 5 };
        let v = self.r(de).wrapping_add(b);
        self.w(de, v);
        self.w(rs.wTempByteValue.addr, mv);
        let (moves, pp, s5) = if self.player_turn() {
            (r.wBattleMonMoves, r.wBattleMonPP, r.wPlayerSubStatus5)
        } else {
            (r.wEnemyMonMoves, r.wEnemyMonPP, r.wEnemySubStatus5)
        };
        let pp_at = pp + c as u16;
        if self.r(rs.wTempByteValue.addr) == self.r(moves + c as u16) && !self.bit(s5, SUBSTATUS_TRANSFORMED) {
            let v = self.r(pp_at).wrapping_add(b);
            self.w(pp_at, v);
        }
        // .skip_checks: the berry is used up (the party struct's too, but a wild Pokémon's).
        let item = self.get_user_item();
        let id = self.r(item.at);
        self.w(r.wNamedObjectIndex, id);
        self.w(item.at, 0);
        let (mut party, _) = self.get_partymon_item();
        let consume = if self.player_turn() {
            true
        } else if self.r(r.wBattleMode) == 1 {
            false
        } else {
            party = self.get_ot_partymon_item().0;
            true
        };
        if consume {
            self.w(party, 0);
        }
        self.switch_turn();
        self.item_recovery_anim();
        self.switch_turn();
        self.emit(Event::Changed);
    }

    // --- Future Sight ---------------------------------------------------------------------------

    /// `HandleFutureSight`: when a side's count gets to 1, its Future Sight hits (the move's
    /// script runs as `FUTURE_SIGHT`, then the side's move is put back).
    pub(crate) fn handle_future_sight(&mut self) {
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_future_sight_do_it();
            if self.halted() {
                return;
            }
            self.set_player_turn();
            self.handle_future_sight_do_it();
        } else {
            self.set_player_turn();
            self.handle_future_sight_do_it();
            if self.halted() {
                return;
            }
            self.set_enemy_turn();
            self.handle_future_sight_do_it();
        }
    }

    /// `HandleFutureSight.do_it`.
    fn handle_future_sight_do_it(&mut self) {
        let r = &self.e.ram;
        let at = self.user(r.wPlayerFutureSightCount, r.wEnemyFutureSightCount);
        let a = self.r(at);
        if a == 0 {
            return;
        }
        let a = a - 1;
        self.w(at, a);
        if a != 1 {
            return;
        }
        let mv_at = self.var_addr(BATTLE_VARS_MOVE);
        let saved = self.r(mv_at);
        self.w(mv_at, FUTURE_SIGHT);
        self.update_move_data();
        self.w(r.wAttackMissed, 0);
        self.w(r.wAlreadyDisobeyed, 0);
        self.w(r.wTypeModifier, EFFECTIVE);
        self.do_move();
        if self.halted() {
            return;
        }
        self.w16(r.wCurDamage, 0);
        let mv_at = self.var_addr(BATTLE_VARS_MOVE);
        self.w(mv_at, saved);
        self.update_battle_mon_in_party();
        self.update_enemy_mon_in_party();
    }

    // --- thawing, Safeguard, screens, weather -----------------------------------------------------

    /// `HandleDefrost`: a frozen Pokémon (not frozen this turn) thaws with a 10% chance.
    pub(crate) fn handle_defrost(&mut self) {
        if enemy_first(self) {
            self.handle_defrost_do_enemy_turn();
            self.handle_defrost_do_player_turn();
        } else {
            self.handle_defrost_do_player_turn();
            self.handle_defrost_do_enemy_turn();
        }
    }

    /// `HandleDefrost.do_player_turn`.
    fn handle_defrost_do_player_turn(&mut self) {
        let r = &self.e.ram;
        if !self.bit(r.wBattleMonStatus, FRZ) || self.r(r.wPlayerJustGotFrozen) != 0 {
            return;
        }
        if self.battle_random("HandleDefrost.do_player_turn") >= percent(10) {
            return;
        }
        self.w(r.wBattleMonStatus, 0);
        let party = party_location(r.wPartyMon1Status, self.r(r.wCurBattleMon));
        self.w(party, 0);
        self.set_enemy_turn();
        self.emit(Event::Changed);
    }

    /// `HandleDefrost.do_enemy_turn`.
    fn handle_defrost_do_enemy_turn(&mut self) {
        let r = &self.e.ram;
        if !self.bit(r.wEnemyMonStatus, FRZ) || self.r(r.wEnemyJustGotFrozen) != 0 {
            return;
        }
        if self.battle_random("HandleDefrost.do_enemy_turn") >= percent(10) {
            return;
        }
        self.w(r.wEnemyMonStatus, 0);
        if self.r(r.wBattleMode) != 1 {
            let party = party_location(self.e.residual.wOTPartyMon1Status.addr, self.r(r.wCurOTMon));
            self.w(party, 0);
        }
        self.set_player_turn();
        self.emit(Event::Changed);
    }

    /// `HandleSafeguard`: each side's Safeguard count goes down; at 0 it fades.
    pub(crate) fn handle_safeguard(&mut self) {
        if enemy_first(self) {
            self.handle_safeguard_check(false);
            self.handle_safeguard_check(true);
        } else {
            self.handle_safeguard_check(true);
            self.handle_safeguard_check(false);
        }
    }

    /// `HandleSafeguard.CheckPlayer` / `.CheckEnemy` (`.print` sets `hBattleTurn` to the side).
    fn handle_safeguard_check(&mut self, player: bool) {
        let r = &self.e.ram;
        let (screens_at, count_at) =
            if player { (r.wPlayerScreens, r.wPlayerSafeguardCount) } else { (r.wEnemyScreens, r.wEnemySafeguardCount) };
        let screens = self.r(screens_at);
        if screens & (1 << SCREENS_SAFEGUARD) == 0 {
            return;
        }
        let c = self.r(count_at).wrapping_sub(1);
        self.w(count_at, c);
        if c != 0 {
            return;
        }
        self.w(screens_at, screens & !(1 << SCREENS_SAFEGUARD));
        if player { self.set_player_turn() } else { self.set_enemy_turn() }
        self.emit(Event::Changed);
    }

    /// `HandleScreens`: each side's Light Screen and Reflect counts go down; at 0 they end.
    pub(crate) fn handle_screens(&mut self) {
        if enemy_first(self) {
            self.handle_screens_check(false);
            self.handle_screens_check(true);
        } else {
            self.handle_screens_check(true);
            self.handle_screens_check(false);
        }
    }

    /// `HandleScreens.CheckPlayer` / `.CheckEnemy` and `.TickScreens` (the Reflect count is the
    /// byte after the Light Screen count, as the game assumes).
    fn handle_screens_check(&mut self, player: bool) {
        let r = &self.e.ram;
        let (hl, de) = if player {
            self.set_player_turn();
            (r.wPlayerScreens, r.wPlayerLightScreenCount)
        } else {
            self.set_enemy_turn();
            (r.wEnemyScreens, r.wEnemyLightScreenCount)
        };
        if self.bit(hl, SCREENS_LIGHT_SCREEN) {
            // .LightScreenTick
            let c = self.r(de).wrapping_sub(1);
            self.w(de, c);
            if c == 0 {
                self.res(hl, SCREENS_LIGHT_SCREEN);
                self.emit(Event::Changed);
            }
        }
        if self.bit(hl, SCREENS_REFLECT) {
            // .ReflectTick
            let c = self.r(de + 1).wrapping_sub(1);
            self.w(de + 1, c);
            if c == 0 {
                self.res(hl, SCREENS_REFLECT);
                self.emit(Event::Changed);
            }
        }
    }

    /// `HandleWeather`: the weather's count goes down (at 0 it ends); a sandstorm hurts each
    /// side that is not Rock, Ground or Steel, nor underground, by an eighth of its max HP.
    pub(crate) fn handle_weather(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wBattleWeather) == WEATHER_NONE {
            return;
        }
        let c = self.r(r.wWeatherCount).wrapping_sub(1);
        self.w(r.wWeatherCount, c);
        if c == 0 {
            // .ended
            self.w(r.wBattleWeather, WEATHER_NONE);
            self.emit(Event::Changed);
            return;
        }
        if self.r(r.wBattleWeather) != WEATHER_SANDSTORM {
            return;
        }
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_weather_sandstorm_damage();
            self.set_player_turn();
            self.handle_weather_sandstorm_damage();
        } else {
            self.set_player_turn();
            self.handle_weather_sandstorm_damage();
            self.set_enemy_turn();
            self.handle_weather_sandstorm_damage();
        }
    }

    /// `HandleWeather.SandstormDamage`.
    fn handle_weather_sandstorm_damage(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_SUBSTATUS3) & (1 << SUBSTATUS_UNDERGROUND) != 0 {
            return;
        }
        let types = self.user(r.wBattleMonType1, r.wEnemyMonType1);
        for t in [self.r(types), self.r(types + 1)] {
            if t == ROCK || t == GROUND || t == STEEL {
                return;
            }
        }
        self.switch_turn();
        self.w(r.wNumHits, 0);
        play_anim(self, ANIM_IN_SANDSTORM, false);
        self.switch_turn();
        let bc = self.get_eighth_max_hp();
        self.subtract_hp_from_user(bc);
    }

    // --- HP -------------------------------------------------------------------------------------

    /// `SubtractHPFromTarget`: [`Battle::subtract_hp`], then the HP bar. Returns bc as
    /// `SubtractHP` leaves it.
    pub(crate) fn subtract_hp_from_target(&mut self, bc: u16) -> u16 {
        let bc = self.subtract_hp(bc);
        update_hp_bar(self);
        bc
    }

    /// `SubtractHPFromUser`: [`Battle::subtract_hp`], then the HP bar and the HUDs. Returns bc
    /// as `SubtractHP` leaves it.
    pub(crate) fn subtract_hp_from_user(&mut self, bc: u16) -> u16 {
        let bc = self.subtract_hp(bc);
        update_hp_bar(self);
        bc
    }

    /// `SubtractHP`: `bc` off the HP of the side whose turn it is (`hBattleTurn`), down to 0.
    /// Returns bc: the amount taken (the HP there was, when that was less). The HP buffers are
    /// left as the game leaves them (`wHPBuffer2` the old HP, `wHPBuffer3` the new, low byte
    /// first).
    pub(crate) fn subtract_hp(&mut self, bc: u16) -> u16 {
        let r = &self.e.ram;
        let on_player = self.player_turn();
        let hp_at = if on_player { r.wBattleMonHP } else { r.wEnemyMonHP };
        let hp = self.r16(hp_at);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        let (new, borrow) = hp.overflowing_sub(bc);
        let (new, bc) = if borrow { (0, hp) } else { (new, bc) };
        self.w16(hp_at, new);
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        self.damage_event(on_player, hp - new);
        bc
    }

    /// `GetSixteenthMaxHP`: a quarter, then its low byte divided by 4; at least 1.
    pub(crate) fn get_sixteenth_max_hp(&mut self) -> u16 {
        let q = self.get_quarter_max_hp();
        let c = (q as u8) >> 2;
        (q & 0xff00) | if c == 0 { 1 } else { c } as u16
    }

    /// `GetEighthMaxHP`: a quarter, then its low byte halved; at least 1.
    pub(crate) fn get_eighth_max_hp(&mut self) -> u16 {
        let q = self.get_quarter_max_hp();
        let c = (q as u8) >> 1;
        (q & 0xff00) | if c == 0 { 1 } else { c } as u16
    }

    /// `GetQuarterMaxHP`: max HP / 4, at least 1 (by the low byte: `inc c`).
    pub(crate) fn get_quarter_max_hp(&mut self) -> u16 {
        let bc = self.get_max_hp() >> 2;
        if bc & 0xff == 0 { bc | 1 } else { bc }
    }

    /// `GetHalfMaxHP`: max HP / 2, at least 1.
    pub(crate) fn get_half_max_hp(&mut self) -> u16 {
        let bc = self.get_max_hp() >> 1;
        if bc == 0 { 1 } else { bc }
    }

    /// `GetMaxHP`: the user's max HP, also into `wHPBuffer1` (low byte first).
    pub(crate) fn get_max_hp(&mut self) -> u16 {
        let r = &self.e.ram;
        let max = self.r16(self.user(r.wBattleMonMaxHP, r.wEnemyMonMaxHP));
        self.w(r.wHPBuffer1 + 1, (max >> 8) as u8);
        self.w(r.wHPBuffer1, max as u8);
        max
    }

    /// `CheckUserHasEnoughHP`: true (carry) when `bc` is less than the user's HP.
    pub(crate) fn check_user_has_enough_hp(&self, bc: u16) -> bool {
        let r = &self.e.ram;
        bc < self.r16(self.user(r.wBattleMonHP, r.wEnemyMonHP))
    }

    /// `RestoreHP`: `bc` onto the HP of the side whose turn it is not, up to its max HP (the
    /// sum is 16 bits, as in the game). The HP buffers as the game leaves them.
    pub(crate) fn restore_hp(&mut self, bc: u16) {
        let r = &self.e.ram;
        let on_player = !self.player_turn();
        let max_at = if on_player { r.wBattleMonMaxHP } else { r.wEnemyMonMaxHP };
        let hp_at = max_at - 2;
        let max = self.r16(max_at);
        self.w(r.wHPBuffer1 + 1, (max >> 8) as u8);
        self.w(r.wHPBuffer1, max as u8);
        let hp = self.r16(hp_at);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        let mut new = hp.wrapping_add(bc);
        if new >= max {
            new = max;
        }
        self.w16(hp_at, new);
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        if new > hp {
            self.emit(Event::Heal { on_player, hp_after: new });
        }
        self.switch_turn();
        update_hp_bar(self);
        self.switch_turn();
    }

    // --- Spikes, Pursuit, recalling ---------------------------------------------------------------

    /// `SpikesDamage`: the side whose turn it is takes an eighth of its max HP from Spikes on
    /// its side, unless it is Flying.
    pub(crate) fn spikes_damage(&mut self) {
        let r = &self.e.ram;
        let (screens, types) =
            if self.player_turn() { (r.wPlayerScreens, r.wBattleMonType1) } else { (r.wEnemyScreens, r.wEnemyMonType1) };
        if !self.bit(screens, SCREENS_SPIKES) {
            return;
        }
        if self.r(types) == FLYING || self.r(types + 1) == FLYING {
            return;
        }
        let bc = self.get_eighth_max_hp();
        self.subtract_hp_from_target(bc);
    }

    /// `PursuitSwitch`: when the side whose turn it is chose Pursuit, it hits the Pokémon being
    /// switched out now (the enemy's Pursuit hits the player's last Pokémon, `wLastPlayerMon`).
    /// True (carry) when that Pokémon fainted.
    pub(crate) fn pursuit_switch(&mut self) -> bool {
        let r = &self.e.ram;
        let mv = self.var(BATTLE_VARS_MOVE);
        if self.move_attr(mv, MOVE_EFFECT) != EFFECT_PURSUIT {
            return false;
        }
        let saved = self.r(r.wCurBattleMon);
        if self.player_turn() {
            self.do_player_turn();
        } else {
            let last = self.r(r.wLastPlayerMon);
            self.w(r.wCurBattleMon, last);
            self.do_enemy_turn();
        }
        if self.halted() {
            return false;
        }
        self.set_var(BATTLE_VARS_MOVE, 0xff);
        self.w(r.wCurBattleMon, saved);
        if !self.player_turn() {
            let last = self.r(r.wLastPlayerMon);
            self.update_battle_mon(last);
            if self.halted() || !self.player_fainted() {
                return false;
            }
            // (The fainted Pokémon keeps its old status in the party: the game's bug.)
            // SmallFarFlagAction RESET_FLAG: it no longer counts as a participant.
            let c = self.r(r.wLastPlayerMon);
            let at = r.wBattleParticipantsNotFainted + (c >> 3) as u16;
            self.res(at, c & 7);
            true
        } else {
            self.enemy_fainted()
        }
    }

    /// `RecallPlayerMon`: the player's Pokémon comes back (the animation).
    pub(crate) fn recall_player_mon(&mut self) {
        let r = &self.e.ram;
        let t = self.turn();
        self.set_player_turn();
        self.w(r.wNumHits, 0);
        play_anim(self, ANIM_RETURN_MON, false);
        self.w(r.hBattleTurn, t);
    }

    // --- held items -----------------------------------------------------------------------------

    /// `HandleHealingItems`: each side's Berry (HP), status-healing and confusion-healing items.
    pub(crate) fn handle_healing_items(&mut self) {
        if enemy_first(self) {
            self.set_enemy_turn();
            self.handle_healing_items_side();
            self.set_player_turn();
            self.handle_healing_items_side();
        } else {
            self.set_player_turn();
            self.handle_healing_items_side();
            self.set_enemy_turn();
            self.handle_healing_items_side();
        }
    }

    /// The three item checks `HandleHealingItems` makes for the opponent of the side whose turn
    /// it is.
    fn handle_healing_items_side(&mut self) {
        self.handle_hp_healing_item();
        self.use_held_status_healing_item();
        self.use_confusion_healing_item();
    }

    /// `HandleHPHealingItem`: the opponent's Berry restores its parameter in HP when the HP is
    /// below half (twice the HP, in 16 bits, below max), then is used up (`UseOpponentItem`).
    /// The party struct's HP is not updated here.
    pub(crate) fn handle_hp_healing_item(&mut self) {
        let r = &self.e.ram;
        let item = self.get_opponent_item();
        if item.effect != HELD_BERRY {
            return;
        }
        let on_player = !self.player_turn();
        let (hp_at, max_at) = if on_player { (r.wBattleMonHP, r.wBattleMonMaxHP) } else { (r.wEnemyMonHP, r.wEnemyMonMaxHP) };
        let hp = self.r16(hp_at);
        self.w(r.wHPBuffer2, hp as u8);
        self.w(r.wHPBuffer2 + 1, (hp >> 8) as u8);
        let max = self.r16(max_at);
        if hp.wrapping_mul(2) >= max {
            return;
        }
        // .less
        self.item_recovery_anim();
        self.w(r.wHPBuffer1 + 1, (max >> 8) as u8);
        self.w(r.wHPBuffer1, max as u8);
        let mut new = hp.wrapping_add(item.param as u16);
        if max < new {
            new = max;
        }
        self.w(r.wHPBuffer3, new as u8);
        self.w(r.wHPBuffer3 + 1, (new >> 8) as u8);
        // .okay
        self.w16(hp_at, new);
        let t = self.turn();
        self.w(r.wWhichHPBar, t);
        if new > hp {
            self.emit(Event::Heal { on_player, hp_after: new });
        }
        self.use_opponent_item();
    }

    /// `UseOpponentItem`: the opponent's item is used up (`ConsumeHeldItem`).
    pub(crate) fn use_opponent_item(&mut self) {
        let r = &self.e.ram;
        let item = self.get_opponent_item();
        let id = self.r(item.at);
        self.w(r.wNamedObjectIndex, id);
        self.consume_held_item();
        self.emit(Event::Changed);
    }

    /// `ItemRecoveryAnim`: Recover's animation, on the opponent's side.
    pub(crate) fn item_recovery_anim(&mut self) {
        let r = &self.e.ram;
        self.w(r.wFXAnimID, RECOVER);
        self.switch_turn();
        self.w(r.wNumHits, 0);
        self.w(r.wFXAnimID + 1, 0);
        self.switch_turn();
    }

    /// `UseHeldStatusHealingItem`: the opponent's item for its status (`HeldStatusHealingEffects`)
    /// clears the whole status byte (with Toxic and Nightmare; a cure-all also confusion),
    /// recalculates its stats and is used up. True (nz) when it did.
    pub(crate) fn use_held_status_healing_item(&mut self) -> bool {
        let item = self.get_opponent_item();
        let t = self.e.residual.HeldStatusHealingEffects;
        let mut p = t.addr;
        let mask = loop {
            let a = self.rom(t.bank, p);
            if a == 0xff {
                return false;
            }
            if a == item.effect {
                break self.rom(t.bank, p + 1);
            }
            p += 2;
        };
        let st = self.var_addr(BATTLE_VARS_STATUS_OPP);
        if self.r(st) & mask == 0 {
            return false;
        }
        self.w(st, 0);
        self.update_opponent_in_party();
        let s5 = self.var_addr(BATTLE_VARS_SUBSTATUS5_OPP);
        self.res(s5, SUBSTATUS_TOXIC);
        let s1 = self.var_addr(BATTLE_VARS_SUBSTATUS1_OPP);
        self.res(s1, SUBSTATUS_NIGHTMARE);
        if mask == ALL_STATUS {
            let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
            self.res(s3, SUBSTATUS_CONFUSED);
        }
        // The opponent's stats again (paralysis and burn no longer cut them).
        let player = self.player_turn();
        self.switch_turn();
        if player { self.calc_enemy_stats() } else { self.calc_player_stats() }
        self.switch_turn();
        self.item_recovery_anim();
        self.use_opponent_item();
        true
    }

    /// `UseConfusionHealingItem`: a confused opponent holding a Bitter Berry or a cure-all is
    /// cured, and the item is gone from the battle struct and the party struct (a wild
    /// Pokémon's party struct keeps it).
    pub(crate) fn use_confusion_healing_item(&mut self) {
        let r = &self.e.ram;
        if self.var(BATTLE_VARS_SUBSTATUS3_OPP) & (1 << SUBSTATUS_CONFUSED) == 0 {
            return;
        }
        let item = self.get_opponent_item();
        if item.effect != HELD_HEAL_CONFUSION && item.effect != HELD_HEAL_STATUS {
            return;
        }
        let id = self.r(item.at);
        self.w(r.wNamedObjectIndex, id);
        let s3 = self.var_addr(BATTLE_VARS_SUBSTATUS3_OPP);
        self.res(s3, SUBSTATUS_CONFUSED);
        self.item_recovery_anim();
        self.emit(Event::Changed);
        if self.player_turn() {
            let (hl, bc) = self.get_ot_partymon_item();
            self.w(bc, 0);
            if self.r(r.wBattleMode) == 1 {
                return;
            }
            self.w(hl, 0);
        } else {
            let (hl, bc) = self.get_partymon_item();
            self.w(bc, 0);
            self.w(hl, 0);
        }
    }

    /// `HandleStatBoostingHeldItems`: a held item with a stat-up effect (`HeldStatUpItems`; no
    /// item in the game has one) raises the stat and is used up.
    pub(crate) fn handle_stat_boosting_held_items(&mut self) {
        if enemy_first(self) {
            self.handle_stat_boosting_held_items_handle_item(false);
            self.handle_stat_boosting_held_items_handle_item(true);
        } else {
            self.handle_stat_boosting_held_items_handle_item(true);
            self.handle_stat_boosting_held_items_handle_item(false);
        }
    }

    /// `HandleStatBoostingHeldItems.DoPlayer` / `.DoEnemy` and `.HandleItem` (which sets
    /// `hBattleTurn` to the side).
    fn handle_stat_boosting_held_items_handle_item(&mut self, player: bool) {
        if self.halted() {
            return;
        }
        let r = &self.e.ram;
        let rs = &self.e.residual;
        let (de, bc) = if player { self.get_partymon_item() } else { self.get_ot_partymon_item() };
        if player { self.set_player_turn() } else { self.set_enemy_turn() }
        let (effect, _) = self.item_held_effect(self.r(bc));
        let t = rs.HeldStatUpItems;
        let mut p = t.addr;
        let ptr = loop {
            let a = self.rom(t.bank, p);
            if a == 0xff {
                return;
            }
            p += 3;
            if a == effect {
                break self.e.rom_word(t.bank, p - 2);
            }
        };
        let id = self.r(bc);
        self.w(r.wNamedObjectIndex, id);
        match ptr {
            _ if ptr == rs.BattleCommand_AttackUp.addr => self.battle_command_attack_up(),
            _ if ptr == rs.BattleCommand_DefenseUp.addr => self.battle_command_defense_up(),
            _ if ptr == rs.BattleCommand_SpeedUp.addr => self.battle_command_speed_up(),
            _ if ptr == rs.BattleCommand_SpecialAttackUp.addr => self.battle_command_special_attack_up(),
            _ if ptr == rs.BattleCommand_SpecialDefenseUp.addr => self.battle_command_special_defense_up(),
            _ if ptr == rs.BattleCommand_AccuracyUp.addr => self.battle_command_accuracy_up(),
            _ if ptr == rs.BattleCommand_EvasionUp.addr => self.battle_command_evasion_up(),
            _ => {
                self.unsupported(format!("HandleStatBoostingHeldItems: a stat-up routine at {ptr:04x}"));
                return;
            }
        }
        if self.halted() || self.r(rs.wFailedMessage.addr) != 0 {
            return;
        }
        self.w(bc, 0);
        self.w(de, 0);
        self.battle_command_stat_up_message();
        self.emit(Event::Changed);
    }

    /// `GetPartymonItem`: (hl, bc) = the player's Pokémon's item in its party struct, and
    /// `wBattleMonItem`.
    pub(crate) fn get_partymon_item(&self) -> (u16, u16) {
        let r = &self.e.ram;
        (party_location(r.wPartyMon1Item, self.r(r.wCurBattleMon)), r.wBattleMonItem)
    }

    /// `GetOTPartymonItem`: (hl, bc) = the enemy's item in its party struct, and
    /// `wEnemyMonItem`.
    pub(crate) fn get_ot_partymon_item(&self) -> (u16, u16) {
        let r = &self.e.ram;
        (party_location(r.wOTPartyMon1Item, self.r(r.wCurOTMon)), r.wEnemyMonItem)
    }

    /// `ConsumeHeldItem` (`consume_held_item.asm`): the opponent's item, if its effect is one
    /// that is used up (`ConsumableEffects`), is gone from its battle struct and its party
    /// struct (a wild Pokémon's party struct keeps it).
    pub(crate) fn consume_held_item(&mut self) {
        let r = &self.e.ram;
        let (party, de, index) = if self.player_turn() {
            (r.wOTPartyMon1Item, r.wEnemyMonItem, self.r(r.wCurOTMon))
        } else {
            (r.wPartyMon1Item, r.wBattleMonItem, self.r(r.wCurBattleMon))
        };
        let (effect, _) = self.item_held_effect(self.r(de));
        let t = self.e.residual.ConsumableEffects;
        let mut p = t.addr;
        loop {
            let a = self.rom(t.bank, p);
            p += 1;
            if a == effect {
                break;
            }
            if a == 0xff {
                return;
            }
        }
        self.w(de, 0);
        if self.player_turn() && self.r(r.wBattleMode) == 1 {
            return;
        }
        self.w(party_location(party, index), NO_ITEM);
    }
}

// --- stubs of routines owned by other modules (removed at merge) ---
impl Battle<'_> {
    /// `UpdateBattleMon` (`home/battle.asm`): level, status and HP of the battle struct into
    /// party struct `a`.
    pub(crate) fn update_battle_mon(&mut self, _a: u8) {
        self.unsupported("UpdateBattleMon");
    }

    pub(crate) fn calc_player_stats(&mut self) {
        self.unsupported("CalcPlayerStats");
    }

    pub(crate) fn calc_enemy_stats(&mut self) {
        self.unsupported("CalcEnemyStats");
    }

    pub(crate) fn battle_command_attack_up(&mut self) {
        self.unsupported("BattleCommand_AttackUp");
    }

    pub(crate) fn battle_command_defense_up(&mut self) {
        self.unsupported("BattleCommand_DefenseUp");
    }

    pub(crate) fn battle_command_speed_up(&mut self) {
        self.unsupported("BattleCommand_SpeedUp");
    }

    pub(crate) fn battle_command_special_attack_up(&mut self) {
        self.unsupported("BattleCommand_SpecialAttackUp");
    }

    pub(crate) fn battle_command_special_defense_up(&mut self) {
        self.unsupported("BattleCommand_SpecialDefenseUp");
    }

    pub(crate) fn battle_command_accuracy_up(&mut self) {
        self.unsupported("BattleCommand_AccuracyUp");
    }

    pub(crate) fn battle_command_evasion_up(&mut self) {
        self.unsupported("BattleCommand_EvasionUp");
    }

    pub(crate) fn battle_command_stat_up_message(&mut self) {
        self.unsupported("BattleCommand_StatUpMessage");
    }
}

#[cfg(test)]
mod tests {
    use crate::consts::*;
    use crate::{Battle, Engine};

    const ROM: &str = "A:/Dropbox/stp-projects/programs/roms/2-Crystal v2.2.1.gbc";

    /// The engine for Crystal v2.2.1, or None when the ROM is not on this machine.
    fn engine() -> Option<Engine> {
        let rom = std::fs::read(ROM).ok()?;
        let sym = concat!(env!("CARGO_MANIFEST_DIR"), "/../../syms/crystal-v2.2.1.sym");
        let syms = crystal::Symbols::load(sym).expect("the .sym file");
        Some(Engine::new(&rom, &syms).expect("the engine"))
    }

    /// A trainer battle in an otherwise empty RAM: both Pokémon at `hp` of `max`, Normal type.
    fn battle(e: &Engine, hp: u16, max: u16) -> Battle<'_> {
        let mut b = Battle::new(e, &[0u8; 0x8000], &[0u8; 0x7f], 1);
        let r = &e.ram;
        b.w(r.wBattleMode, 2);
        b.w(r.hSerialConnectionStatus, 0xff);
        for (h, m) in [(r.wBattleMonHP, r.wBattleMonMaxHP), (r.wEnemyMonHP, r.wEnemyMonMaxHP)] {
            b.w16(h, hp);
            b.w16(m, max);
        }
        b
    }

    #[test]
    fn fractions_of_max_hp() {
        let Some(e) = engine() else { return };
        let mut b = battle(&e, 1, 1);
        assert_eq!((b.get_quarter_max_hp(), b.get_eighth_max_hp(), b.get_sixteenth_max_hp(), b.get_half_max_hp()), (1, 1, 1, 1));
        b.w16(e.ram.wBattleMonMaxHP, 100);
        assert_eq!((b.get_quarter_max_hp(), b.get_eighth_max_hp(), b.get_sixteenth_max_hp(), b.get_half_max_hp()), (25, 12, 6, 50));
        // 1024 HP: the quarter's low byte is 0, so `inc c` makes it 257 (the game assumes less).
        b.w16(e.ram.wBattleMonMaxHP, 1024);
        assert_eq!(b.get_quarter_max_hp(), 257);
        assert_eq!(b.get_eighth_max_hp(), 0x101);
    }

    #[test]
    fn poison_toxic_and_leech_seed() {
        let Some(e) = engine() else { return };
        let r = &e.ram;
        let mut b = battle(&e, 50, 100);
        b.set_player_turn();
        b.w(r.wBattleMonStatus, 1 << PSN);
        assert!(!b.residual_damage());
        assert_eq!(b.r16(r.wBattleMonHP), 38);
        // Toxic: a sixteenth times the count (now 2).
        b.w(r.wPlayerToxicCount, 1);
        b.set(r.wPlayerSubStatus5, SUBSTATUS_TOXIC);
        assert!(!b.residual_damage());
        assert_eq!(b.r16(r.wBattleMonHP), 38 - 12);
        assert_eq!(b.r(r.wPlayerToxicCount), 2);
        // Leech Seed takes no more than there is and gives it to the enemy, up to its max.
        let mut b = battle(&e, 5, 100);
        b.w16(r.wEnemyMonHP, 90);
        b.set_player_turn();
        b.set(r.wPlayerSubStatus4, SUBSTATUS_LEECH_SEED);
        assert!(b.residual_damage());
        assert_eq!(b.r16(r.wBattleMonHP), 0);
        assert_eq!(b.r16(r.wEnemyMonHP), 95);
        assert!(b.player_turn());
    }

    #[test]
    fn leftovers_and_berry() {
        let Some(e) = engine() else { return };
        let r = &e.ram;
        let mut b = battle(&e, 40, 100);
        b.w(r.wBattleMonItem, LEFTOVERS);
        b.handle_leftovers();
        assert_eq!(b.r16(r.wBattleMonHP), 46);
        assert_eq!(b.r16(r.wEnemyMonHP), 40);
        // The player's heal leaves the turn switched; the enemy's pass sets it again.
        assert_eq!(b.turn(), 1);

        // The enemy's Berry: 10 HP at under half, gone from both its structs.
        let mut b = battle(&e, 49, 100);
        b.w(r.wCurOTMon, 1);
        b.w(r.wEnemyMonItem, BERRY);
        let party = r.wOTPartyMon1Item + PARTYMON_STRUCT_LENGTH as u16;
        b.w(party, BERRY);
        b.handle_healing_items();
        assert_eq!(b.r16(r.wEnemyMonHP), 59);
        assert_eq!((b.r(r.wEnemyMonItem), b.r(party)), (0, 0));
        // Exactly half: no.
        let mut b = battle(&e, 50, 100);
        b.w(r.wEnemyMonItem, BERRY);
        b.handle_healing_items();
        assert_eq!(b.r16(r.wEnemyMonHP), 50);
        assert_eq!(b.r(r.wEnemyMonItem), BERRY);
    }

    #[test]
    fn status_and_confusion_berries() {
        let Some(e) = engine() else { return };
        let r = &e.ram;
        // Bitter Berry on the player.
        let mut b = battle(&e, 50, 100);
        b.w(r.wBattleMonItem, BITTER_BERRY);
        b.w(r.wPartyMon1Item, BITTER_BERRY);
        b.set(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED);
        b.handle_healing_items();
        assert!(!b.bit(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED));
        assert_eq!((b.r(r.wBattleMonItem), b.r(r.wPartyMon1Item)), (0, 0));
        assert!(!b.halted());
        // A status berry needs the stat recalculation (another module's): unsupported here.
        let mut b = battle(&e, 50, 100);
        b.w(r.wEnemyMonItem, PRZCUREBERRY);
        b.w(r.wEnemyMonStatus, 1 << PAR);
        b.set_player_turn();
        assert!(b.use_held_status_healing_item());
        assert_eq!(b.r(r.wEnemyMonStatus), 0);
        assert_eq!(b.r(r.wOTPartyMon1Level + 1), 0);
    }

    #[test]
    fn mystery_berry() {
        let Some(e) = engine() else { return };
        let r = &e.ram;
        let mut b = battle(&e, 50, 100);
        for (i, mv) in [TACKLE, EMBER].into_iter().enumerate() {
            b.w(r.wPartyMon1Moves + i as u16, mv);
            b.w(r.wBattleMonMoves + i as u16, mv);
        }
        b.w(r.wPartyMon1PP, 3);
        b.w(r.wBattleMonPP, 3);
        b.w(r.wPartyMon1PP + 1, 0xc0);
        b.w(r.wBattleMonPP + 1, 0xc0);
        b.w(r.wBattleMonItem, MYSTERYBERRY);
        b.w(r.wPartyMon1Item, MYSTERYBERRY);
        b.handle_mysteryberry();
        assert_eq!((b.r(r.wPartyMon1PP + 1), b.r(r.wBattleMonPP + 1)), (0xc5, 0xc5));
        assert_eq!((b.r(r.wBattleMonItem), b.r(r.wPartyMon1Item)), (0, 0));
    }

    #[test]
    fn sandstorm_screens_perish_defrost() {
        let Some(e) = engine() else { return };
        let r = &e.ram;
        let mut b = battle(&e, 50, 100);
        b.w(r.wBattleWeather, WEATHER_SANDSTORM);
        b.w(r.wWeatherCount, 3);
        b.w(r.wEnemyMonType1, GROUND);
        b.handle_weather();
        assert_eq!((b.r16(r.wBattleMonHP), b.r16(r.wEnemyMonHP), b.r(r.wWeatherCount)), (38, 50, 2));
        b.w(r.wWeatherCount, 1);
        b.handle_weather();
        assert_eq!(b.r(r.wBattleWeather), WEATHER_NONE);

        b.w(r.wPlayerScreens, 1 << SCREENS_REFLECT | 1 << SCREENS_LIGHT_SCREEN);
        b.w(r.wPlayerLightScreenCount, 1);
        b.w(r.wPlayerReflectCount, 2);
        b.handle_screens();
        assert_eq!(b.r(r.wPlayerScreens), 1 << SCREENS_REFLECT);
        assert_eq!(b.r(r.wPlayerReflectCount), 1);

        b.set(r.wEnemySubStatus1, SUBSTATUS_PERISH);
        b.w(r.wEnemyPerishCount, 1);
        b.handle_perish_song();
        assert_eq!(b.r16(r.wEnemyMonHP), 0);
        assert_eq!(b.r16(r.wOTPartyMon1HP), 0);

        // Thawing draws one number per frozen side.
        b.w(r.wBattleMonStatus, 1 << FRZ);
        let calls = b.random_calls;
        b.handle_defrost();
        assert_eq!(b.random_calls, calls + 1);
    }
}
