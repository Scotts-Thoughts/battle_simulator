//! The clients (`battle_display.c`'s `Task_*` for the player and the trainer AI): what each side
//! answers when the server asks it for a command, a move, a target, an item or a party slot. The
//! server's `BattleController_Emit*` calls that ask something become the `client_*` calls here;
//! the answer lands in `ctx.ioBuffer[battler]` as the game's message would.
//!
//! The AI answers at once (it runs in the same frame in the game). The player's side answers at
//! the next [`Battle::client_poll`], the main loop's next step (a frame later, as in the game), so
//! the AI has chosen its move before the strategy is asked for the player's.

use crate::battle::Battle;
use crate::consts::*;

/// Something the server asked the player's side and it has not answered yet.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Command,
    Move,
}

impl<'e> Battle<'e> {
    fn io_answer(&mut self, battler: i32, value: i32) {
        // `SendMessage(COMM_RECIPIENT_SERVER, ...)` copies only into an empty buffer.
        let b = battler as usize & 3;
        if self.ctx.io_buffer[b][0] == 0 {
            self.ctx.io_buffer[b][..4].copy_from_slice(&value.to_le_bytes());
        }
    }

    fn is_ai(&self, battler: i32) -> bool {
        self.battle_system_get_battler_side(battler) != 0
    }

    /// `BattleController_EmitSetCommandSelection`: FIGHT, ITEM or PARTY.
    pub fn client_set_command_selection(&mut self, battler: i32, _party_slot: i32) {
        self.battle_io_clear_buffer(battler);
        if self.is_ai(battler) {
            // Task_TrainerSetCommandSelection
            let command = self.trainer_ai_pick_command(battler);
            self.io_answer(battler, command);
        } else {
            self.pending[battler as usize & 3] = Some(Request::Command);
        }
    }

    /// `BattleController_EmitShowMoveSelectMenu`.
    pub fn client_show_move_select_menu(&mut self, battler: i32) {
        self.battle_io_clear_buffer(battler);
        if self.is_ai(battler) {
            // Task_TrainerShowMoveSelectMenu (a trainer battle: the AI picks)
            let action = self.trainer_ai_main(battler as u8);
            if action == 0xFF {
                self.unsupported("the trainer AI gave no move (0xFF)");
            }
            self.io_answer(battler, action as i32 + 1);
        } else {
            self.pending[battler as usize & 3] = Some(Request::Move);
        }
    }

    /// `BattleCommand_EmitShowTargetSelectMenu`.
    pub fn client_show_target_select_menu(&mut self, battler: i32, _range: i32) {
        self.battle_io_clear_buffer(battler);
        if self.is_ai(battler) {
            // Task_TrainerShowTargetSelectMenu
            let target = self.ctx.ai_context.selected_target[battler as usize & 3] as i32 + 1;
            self.io_answer(battler, target);
        } else {
            self.unsupported("the player's target selection (double battle)");
        }
    }

    /// `BattleController_EmitShowBagMenu`.
    pub fn client_show_bag_menu(&mut self, battler: i32) {
        self.battle_io_clear_buffer(battler);
        if self.is_ai(battler) {
            // Task_TrainerShowBagMenu: `BattleItemUse used; used.item = 1;` (the other three bytes
            // are whatever was on the stack; the server copies all four into battlerActions[3]).
            self.io_answer(battler, 1);
        } else {
            self.unsupported("the player's bag");
        }
    }

    /// `BattleController_EmitShowPartyMenu`.
    pub fn client_show_party_menu(&mut self, battler: i32, _list_mode: i32, _can_switch: i32, _doubles_selection: i32) {
        self.battle_io_clear_buffer(battler);
        if !self.is_ai(battler) {
            self.unsupported("the player's party menu");
        }
        // Task_TrainerShowPartyMenu
        let t = self.bs.battle_type;
        let partner = if t & u::BATTLE_TYPE_TAG != 0 || t & u::BATTLE_TYPE_2vs2 != 0 { battler } else { self.battle_system_get_partner(battler) };
        let mut slot = self.battle_ai_switched_slot(battler);
        if slot == 6 {
            slot = self.battle_ai_post_ko_switch_in(battler);
            if slot == 6 {
                let count = self.battle_system_get_party_count(battler);
                let slots = self.ctx.selected_party_slot;
                slot = 0;
                while slot < count {
                    if self.party_mon_get(battler, slot, MON_DATA_HP) != 0
                        && slots[battler as usize & 3] as i32 != slot
                        && slots[partner as usize & 3] as i32 != slot
                    {
                        break;
                    }
                    slot += 1;
                }
            }
        }
        self.io_answer(battler, 1 + slot);
    }

    /// `BattleController_EmitShowYesNoMenu`. The player answers no to "Will you switch?" (the
    /// Shift style's question after a knockout); other questions are not covered.
    pub fn client_show_yes_no_menu(&mut self, battler: i32, prompt_msg: i32, _yes_no_type: i32, _move: i32, _nickname: i32) {
        self.battle_io_clear_buffer(battler);
        if self.is_ai(battler) {
            // Task_TrainerShowYesNoMenu answers nothing.
            return;
        }
        // `BtlCmd_YesNoMenu` (no prompt of its own): the Shift style's "Will you switch your
        // Pokémon?" after a knockout. The simulator's player keeps its Pokémon in, as the
        // emulator's driver answers: no.
        if prompt_msg == 0 {
            self.io_answer(battler, PLAYER_INPUT_CANCEL);
            return;
        }
        self.unsupported(format!("the player's yes/no question {prompt_msg}"));
    }

    /// Ask the controller for a level-up move: the slot to forget for `new_move`, or `None`.
    pub fn controller_learn_move(&mut self, new_move: u16) -> Option<u8> {
        self.with_controller(|c, b| c.learn_move(b, new_move))
    }

    /// Answer what the player's side was asked (a frame after it was asked).
    pub fn client_poll(&mut self) {
        for battler in 0..4 {
            let Some(req) = self.pending[battler] else { continue };
            self.pending[battler] = None;
            match req {
                Request::Command => {
                    // The strategy decides at the battle menu, as the emulator's driver does (a
                    // move it then cannot pick, under Encore, is logged but not used).
                    let c = self.choose_move();
                    if std::env::var_os("GEN4_NATIVE_TRACE").is_some() {
                        eprintln!("[native] turn {}: the player chooses {c:?}", self.turns);
                    }
                    match c {
                        Some(c) => {
                            self.player_choice = Some(c);
                            self.io_answer(battler as i32, PLAYER_INPUT_FIGHT);
                        }
                        None => {
                            if self.stop.is_none() {
                                self.stop = Some(native_core::Stop::Controller);
                            }
                        }
                    }
                }
                Request::Move => {
                    let c = match self.player_choice.take() {
                        Some(c) => Some(c),
                        None => self.choose_move(),
                    };
                    match c {
                        Some(c) => {
                            self.io_answer(battler as i32, c.slot as i32 + 1);
                            // Task_PlayerShowMoveSelectMenu's last step.
                            self.bs.tail.catching_tutorial_low_hp = 1;
                        }
                        None => {
                            if self.stop.is_none() {
                                self.stop = Some(native_core::Stop::Controller);
                            }
                        }
                    }
                }
            }
        }
    }
}
