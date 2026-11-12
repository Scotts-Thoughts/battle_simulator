//! `engine/battle/core.asm`: the turn loop (`MainInBattleLoop`), the battle menu's effect on
//! memory, the enemy's move choice, turn order, and poison, burn and Leech Seed.
//!
//! The parts in other files: `exec.rs` (`ExecutePlayerMove`/`ExecuteEnemyMove` and the status
//! checks before a move), `damage.rs` (damage, critical hits, accuracy, applying an attack, and the
//! helpers the effects share). Fainting and the next enemy are in `crate::faint`, the AI in
//! `crate::ai`, the move effects in `crate::effects`.

mod damage;
mod exec;

use crate::consts::*;
use crate::{Battle, Event, Stop};

/// Where a fainting routine leaves the battle.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    /// `jp MainInBattleLoop`: the next turn.
    NextTurn,
    /// The battle is over (or stopped).
    End,
}

impl Battle<'_> {
    /// `MainInBattleLoop`, from the top of turn 1 until the battle ends or stops.
    pub(crate) fn main_loop(&mut self) {
        loop {
            if self.halted() {
                return;
            }
            if self.turns >= self.max_turns {
                self.stop = Some(Stop::TurnCap);
                return;
            }
            self.turns += 1;
            if let Some(mut f) = self.on_turn.take() {
                f(self);
                self.on_turn = Some(f);
            }
            self.emit(Event::TurnStart);
            if self.turn() == Flow::End {
                return;
            }
        }
    }

    /// One pass of `MainInBattleLoop`.
    fn turn(&mut self) -> Flow {
        let r = &self.e.ram;
        self.read_player_mon_cur_hp_and_status();
        if self.r16(r.wBattleMonHP) == 0 {
            return self.handle_player_mon_fainted();
        }
        if self.r16(r.wEnemyMonHP) == 0 {
            return self.handle_enemy_mon_fainted();
        }
        self.w(r.wFirstMonsNotOutYet, 0);
        if self.r(r.wPlayerBattleStatus2) & (1 << NEEDS_TO_RECHARGE | 1 << USING_RAGE) == 0 {
            self.res(r.wEnemyBattleStatus1, FLINCHED);
            self.res(r.wPlayerBattleStatus1, FLINCHED);
            if self.r(r.wPlayerBattleStatus1) & (1 << THRASHING_ABOUT | 1 << CHARGING_UP) == 0 {
                // DisplayBattleMenu: the controller picks FIGHT and a move.
                self.draw_huds();
                let Some(choice) = self.ask_move() else {
                    if self.stop.is_none() {
                        self.stop = Some(Stop::Controller);
                    }
                    return Flow::End;
                };
                if self.halted() {
                    return Flow::End;
                }
                if self.r(r.wEscapedFromBattle) != 0 {
                    self.unsupported("escaped from the battle");
                    return Flow::End;
                }
                let skip = self.r(r.wBattleMonStatus) & (1 << FRZ | SLP_MASK) != 0
                    || self.r(r.wPlayerBattleStatus1) & (1 << STORING_ENERGY | 1 << USING_TRAPPING_MOVE) != 0;
                if !skip {
                    if self.bit(r.wEnemyBattleStatus1, USING_TRAPPING_MOVE) {
                        self.w(r.wPlayerSelectedMove, CANNOT_MOVE);
                    } else if self.r(r.wActionResultOrTookBattleTurn) == 0 {
                        self.w(r.wMoveMenuType, 0);
                        self.w(r.wAnimationID, 1);
                        self.w(r.wMenuItemToSwap, 0);
                        self.move_selection_menu(choice.slot);
                        if self.halted() {
                            return Flow::End;
                        }
                        // LoadScreenTilesFromBuffer1, DrawHUDsAndHPBars.
                        self.draw_huds();
                    }
                }
            }
        }
        // .selectEnemyMove
        self.select_enemy_move();
        if self.halted() {
            return Flow::End;
        }
        let foe = self.r(r.wEnemySelectedMove);
        self.emit(Event::FoeChose { move_id: foe as u16 });
        // .noLinkBattle (the stp builds count the turn here).
        let ids = &self.e.ids;
        let (ps, es) = (self.r(r.wPlayerSelectedMove), self.r(r.wEnemySelectedMove));
        let player_first = if ps == ids.QUICK_ATTACK && es != ids.QUICK_ATTACK {
            Some(true)
        } else if ps != ids.QUICK_ATTACK && es == ids.QUICK_ATTACK {
            Some(false)
        } else if ps == ids.QUICK_ATTACK {
            None
        } else if ps == ids.COUNTER && es != ids.COUNTER {
            Some(false)
        } else if ps != ids.COUNTER && es == ids.COUNTER {
            Some(true)
        } else {
            None
        };
        let player_first = match player_first {
            Some(p) => p,
            None => {
                let (mine, theirs) = (self.r16(r.wBattleMonSpeed), self.r16(r.wEnemyMonSpeed));
                if mine != theirs {
                    mine > theirs
                } else if self.r(r.hSerialConnectionStatus) == USING_INTERNAL_CLOCK {
                    self.battle_random("MainInBattleLoop.invertOutcome") >= percent(50) + 1
                } else {
                    self.battle_random("MainInBattleLoop.speedEqual") < percent(50) + 1
                }
            }
        };
        if self.halted() {
            return Flow::End;
        }
        if player_first { self.player_moves_first() } else { self.enemy_moves_first() }
    }

    /// `.enemyMovesFirst`.
    fn enemy_moves_first(&mut self) -> Flow {
        let r = &self.e.ram;
        self.set_turn(1);
        if !self.trainer_ai() {
            if self.halted() {
                return Flow::End;
            }
            let b = self.execute_enemy_move();
            if self.halted() {
                return Flow::End;
            }
            if self.r(r.wEscapedFromBattle) != 0 {
                self.unsupported("escaped from the battle");
                return Flow::End;
            }
            if b == 0 {
                return self.handle_player_mon_fainted();
            }
        }
        if self.halted() {
            return Flow::End;
        }
        // .AIActionUsedEnemyFirst
        if !self.handle_poison_burn_leech_seed() {
            return self.handle_enemy_mon_fainted();
        }
        self.draw_huds();
        let b = self.execute_player_move();
        if self.halted() {
            return Flow::End;
        }
        if self.r(r.wEscapedFromBattle) != 0 {
            self.unsupported("escaped from the battle");
            return Flow::End;
        }
        if b == 0 {
            return self.handle_enemy_mon_fainted();
        }
        if !self.handle_poison_burn_leech_seed() {
            return self.handle_player_mon_fainted();
        }
        self.draw_huds();
        self.check_num_attacks_left();
        Flow::NextTurn
    }

    /// `.playerMovesFirst`.
    fn player_moves_first(&mut self) -> Flow {
        let r = &self.e.ram;
        let b = self.execute_player_move();
        if self.halted() {
            return Flow::End;
        }
        if self.r(r.wEscapedFromBattle) != 0 {
            self.unsupported("escaped from the battle");
            return Flow::End;
        }
        if b == 0 {
            return self.handle_enemy_mon_fainted();
        }
        if !self.handle_poison_burn_leech_seed() {
            return self.handle_player_mon_fainted();
        }
        self.draw_huds();
        self.set_turn(1);
        if !self.trainer_ai() {
            if self.halted() {
                return Flow::End;
            }
            let b = self.execute_enemy_move();
            if self.halted() {
                return Flow::End;
            }
            if self.r(r.wEscapedFromBattle) != 0 {
                self.unsupported("escaped from the battle");
                return Flow::End;
            }
            if b == 0 {
                return self.handle_player_mon_fainted();
            }
        }
        if self.halted() {
            return Flow::End;
        }
        // .AIActionUsedPlayerFirst
        if !self.handle_poison_burn_leech_seed() {
            return self.handle_enemy_mon_fainted();
        }
        self.draw_huds();
        self.check_num_attacks_left();
        Flow::NextTurn
    }

    /// `ReadPlayerMonCurHPAndStatus`: HP, party position and status back into the party struct.
    pub(crate) fn read_player_mon_cur_hp_and_status(&mut self) {
        let r = &self.e.ram;
        let n = self.r(r.wPlayerMonNumber) as u16;
        // wPartyMon1HP is wPartyMon1 + 1.
        let to = r.wPartyMon1 + 1 + n * PARTYMON_STRUCT_LENGTH;
        self.copy(r.wBattleMonHP, to, 4);
    }

    /// `DrawHUDsAndHPBars`: what the HUD leaves outside the screen (`wLoadedMon`, the species
    /// the HP bar was drawn for).
    pub(crate) fn draw_huds(&mut self) {
        self.draw_player_hud();
        self.draw_enemy_hud();
    }

    pub(crate) fn draw_player_hud(&mut self) {
        let f = &self.e.faint_syms;
        let r = &self.e.ram;
        // wBattleMonSpecies .. wBattleMonDVs, and wBattleMonLevel .. wBattleMonPP, into wLoadedMon.
        self.copy(r.wBattleMonSpecies, f.wLoadedMon.addr, r.wBattleMonDVs - r.wBattleMonSpecies);
        self.copy(r.wBattleMonLevel, f.wLoadedMonLevel.addr, r.wBattleMonPP - r.wBattleMonLevel);
        let sp = self.r(f.wLoadedMon.addr);
        self.w(f.wCurPartySpecies.addr, sp);
        // PrintStatusConditionNotFainted / PrintLevel: the level is printed (through
        // wTempByteValue, the byte of wNamedObjectIndex) when no status is shown.
        if self.r(r.wBattleMonStatus) & 0x7f == 0 {
            let lv = self.r(f.wLoadedMonLevel.addr);
            self.w(r.wNamedObjectIndex, lv);
        }
    }

    pub(crate) fn draw_enemy_hud(&mut self) {
        let f = &self.e.faint_syms;
        let r = &self.e.ram;
        // PrintStatusConditionNotFainted: the level is printed only without a status (and
        // with HP left).
        let status = self.r(r.wEnemyMonStatus);
        let hp = self.r16(r.wEnemyMonHP);
        if status == 0 || hp == 0 {
            let lv = self.r(r.wEnemyMonLevel);
            self.w(f.wLoadedMonLevel.addr, lv);
            // PrintLevel goes through wTempByteValue (the byte of wNamedObjectIndex).
            self.w(r.wNamedObjectIndex, lv);
        }
    }

    /// `MoveSelectionMenu` (regular) once the cursor is on `slot` and A is pressed, with
    /// `AnyMoveToSelect` first.
    fn move_selection_menu(&mut self, slot: u8) {
        let r = &self.e.ram;
        let struggle = self.e.ids.STRUGGLE;
        // AnyMoveToSelect
        self.w(r.wPlayerSelectedMove, struggle);
        let disabled = self.r(r.wPlayerDisabledMove);
        let pp = |b: &Self, i: u16| b.r(r.wBattleMonPP + i);
        let any = if disabled == 0 {
            (pp(self, 0) | pp(self, 1) | pp(self, 2) | pp(self, 3)) & PP_MASK != 0
        } else {
            let d = (disabled >> 4) & 0xf;
            let mut a = 0u8;
            for i in 0..4u8 {
                if i + 1 != d {
                    a |= pp(self, i as u16);
                }
            }
            // Red/Blue test the bytes as they are (PP Ups count as PP); Yellow masks them.
            if self.e.variant.yellow { a & 0x3f != 0 } else { a != 0 }
        };
        if !any {
            // "No moves left!": Struggle, with the menu never shown.
            return;
        }
        // The menu: wCurrentMenuItem / wPlayerMoveListIndex end up as the slot.
        if slot > 3 {
            self.unsupported("a move menu without a choice");
            return;
        }
        self.w(r.wCurrentMenuItem, slot);
        self.w(r.wPlayerMoveListIndex, slot);
        let ok_pp = pp(self, slot as u16) & PP_MASK != 0;
        let dis = ((disabled >> 4) & 0xf).wrapping_sub(1) == slot;
        if !ok_pp || dis || self.r(r.wBattleMonMoves + slot as u16) == 0 {
            self.unsupported("the strategy chose a move the menu refuses");
            return;
        }
        let mv = self.r(r.wBattleMonMoves + slot as u16);
        self.w(r.wPlayerSelectedMove, mv);
        // PrintMenuItem for the move under the cursor: GetMaxPP (the max PP into wMaxPP, which
        // shares its byte with wNamedObjectIndex and others) and GetCurrentMove (the move's data
        // into the player's move struct, read later if the player does not move this turn).
        self.set_turn(0);
        let n = self.r(r.wPlayerMonNumber);
        self.w(self.e.faint_syms.wWhichPokemon.addr, n);
        let base = self.e.rom_at(self.e.romsym.Moves, (mv.wrapping_sub(1) as u16) * MOVE_LENGTH + 5);
        let pp = self.r(r.wBattleMonPP + slot as u16);
        let ups = pp >> 6;
        let bonus = (base / 5).min(7);
        let max = ((pp & 0xc0) | base).wrapping_add(bonus.wrapping_mul(ups)) & PP_MASK;
        self.w(r.wNamedObjectIndex, max);
        self.get_current_move();
    }

    /// `SelectEnemyMove` (not a link battle).
    pub(crate) fn select_enemy_move(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            self.unsupported("a link battle");
            return;
        }
        if self.r(r.wEnemyBattleStatus2) & (1 << NEEDS_TO_RECHARGE | 1 << USING_RAGE) != 0 {
            return;
        }
        if self.r(r.wEnemyBattleStatus1) & (1 << CHARGING_UP | 1 << THRASHING_ABOUT) != 0 {
            return;
        }
        if self.r(r.wEnemyMonStatus) & (1 << FRZ | SLP_MASK) != 0 {
            return;
        }
        if self.r(r.wEnemyBattleStatus1) & (1 << USING_TRAPPING_MOVE | 1 << STORING_ENERGY) != 0 {
            return;
        }
        let chosen;
        if self.bit(r.wPlayerBattleStatus1, USING_TRAPPING_MOVE) {
            chosen = CANNOT_MOVE;
        } else {
            let mut hl = r.wEnemyMonMoves;
            if self.r(r.wEnemyMonMoves + 1) == 0 && self.r(r.wEnemyDisabledMove) != 0 {
                chosen = self.e.ids.STRUGGLE;
            } else {
                // .atLeastTwoMovesAvailable (also reached with one move, not disabled).
                if self.r(r.wIsInBattle) != 1 {
                    hl = self.ai_enemy_trainer_choose_moves();
                    if self.halted() {
                        return;
                    }
                }
                // .chooseRandomMove
                loop {
                    let a = self.battle_random("SelectEnemyMove.chooseRandomMove");
                    let b: u8 = if a < percent(25) {
                        1
                    } else if a < percent(50) {
                        2
                    } else if a < percent(75) - 1 {
                        3
                    } else {
                        4
                    };
                    self.w(r.wEnemyMoveListIndex, b - 1);
                    let disabled = (self.r(r.wEnemyDisabledMove) >> 4) & 0xf;
                    let mv = self.r(hl + (b - 1) as u16);
                    if disabled == b || mv == 0 {
                        continue;
                    }
                    chosen = mv;
                    break;
                }
            }
        }
        self.w(r.wEnemySelectedMove, chosen);
    }

    /// `HandlePoisonBurnLeechSeed` for the side whose turn it is: false when that side fainted.
    pub(crate) fn handle_poison_burn_leech_seed(&mut self) -> bool {
        let r = &self.e.ram;
        let (hp, status) = (self.user(r.wBattleMonHP, r.wEnemyMonHP), self.user(r.wBattleMonStatus, r.wEnemyMonStatus));
        if self.r(status) & (1 << BRN | 1 << PSN) != 0 {
            self.poison_burn_leech_seed_decrease_own_hp(hp);
        }
        let s2 = self.user(r.wPlayerBattleStatus2, r.wEnemyBattleStatus2);
        if self.r(s2) & 0x80 != 0 {
            let dmg = self.poison_burn_leech_seed_decrease_own_hp(hp);
            self.poison_burn_leech_seed_increase_enemy_hp(dmg);
        }
        if self.r16(hp) != 0 {
            return true;
        }
        self.draw_huds();
        false
    }

    /// `HandlePoisonBurnLeechSeed_DecreaseOwnHP`: 1/16 of max HP (times the Toxic counter, which
    /// it also advances); returns the damage (`bc`).
    fn poison_burn_leech_seed_decrease_own_hp(&mut self, hp: u16) -> u16 {
        let r = &self.e.ram;
        let max = self.r16(hp + 0xe);
        self.w16(r.wHPBarMaxHP, max.swap_bytes());
        // c = max HP / 16, from the low byte only after two shifts of the word.
        let mut c = ((max >> 2) as u8) >> 2;
        if c == 0 {
            c = 1;
        }
        let mut bc = c as u16;
        let (s3, tc) = (self.user(r.wPlayerBattleStatus3, r.wEnemyBattleStatus3), self.user(r.wPlayerToxicCounter, r.wEnemyToxicCounter));
        if self.bit(s3, BADLY_POISONED) {
            let n = self.r(tc).wrapping_add(1);
            self.w(tc, n);
            // hl += bc, a times (a = 0 means 256 times).
            let times = if n == 0 { 256u32 } else { n as u32 };
            bc = ((c as u32 * times) & 0xffff) as u16;
        }
        let old = self.r16(hp);
        self.w16(r.wHPBarOldHP, old.swap_bytes());
        let new = old.wrapping_sub(bc);
        if old < bc {
            self.w16(hp, 0);
            self.w16(r.wHPBarNewHP, 0);
        } else {
            self.w16(hp, new);
            self.w16(r.wHPBarNewHP, new.swap_bytes());
        }
        self.note_hp(self.player_turn(), old);
        bc
    }

    /// `HandlePoisonBurnLeechSeed_IncreaseEnemyHP`: the other side gains `bc`.
    fn poison_burn_leech_seed_increase_enemy_hp(&mut self, bc: u16) {
        let r = &self.e.ram;
        let max_at = self.opp(r.wBattleMonMaxHP, r.wEnemyMonMaxHP);
        let hp_at = self.opp(r.wBattleMonHP, r.wEnemyMonHP);
        let max = self.r16(max_at);
        self.w16(r.wHPBarMaxHP, max.swap_bytes());
        let old = self.r16(hp_at);
        self.w16(r.wHPBarOldHP, old.swap_bytes());
        let mut new = old.wrapping_add(bc);
        // The comparison is (new - max) without the high byte's borrow from the low byte's...
        // as the game does: sub c (low), then sbc b (high).
        if new >= max {
            new = max;
        }
        self.w16(hp_at, new);
        self.w16(r.wHPBarNewHP, new.swap_bytes());
        self.note_hp(!self.player_turn(), old);
    }

    /// `CheckNumAttacksLeft`: a trapping move with no attacks left ends.
    fn check_num_attacks_left(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wPlayerNumAttacksLeft) == 0 {
            self.res(r.wPlayerBattleStatus1, USING_TRAPPING_MOVE);
        }
        if self.r(r.wEnemyNumAttacksLeft) == 0 {
            self.res(r.wEnemyBattleStatus1, USING_TRAPPING_MOVE);
        }
    }
}
