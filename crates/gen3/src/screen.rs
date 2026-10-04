//! What the player's side of the battle is waiting for. Generation 3 runs one controller function
//! per battler every frame; the player's is `HandleInputChooseAction` at the battle menu and
//! `HandleInputChooseMove` at the move list, and those read the buttons themselves, so the
//! controller and its cursor variable are exact. Learn-move questions are battle script commands
//! that wait on a yes/no box.

use crate::addrs::*;
use emu::gba::GbaMem;

/// `struct BattleScripting::learnMoveState`: 1 while the yes/no box takes input.
pub const SCRIPTING_LEARN_MOVE_STATE: u32 = 0x1F;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// FIGHT 0, BAG 1, POKéMON 2, RUN 3 (two by two).
    BattleMenu { cursor: u8 },
    /// Move slots 0-3 (two by two).
    MoveMenu { cursor: u8 },
    /// "Delete a move to make room for X?" (want no) or "Stop learning X?" (want yes).
    YesNo { want_yes: bool, yes_selected: bool, text: &'static str },
    /// Text, animations, transitions.
    Other,
}

pub fn read(mem: &impl GbaMem, a: &Addrs) -> Screen {
    let controller = mem.read_u32(a.gBattlerControllerFuncs);
    if controller == a.HandleInputChooseAction {
        return Screen::BattleMenu { cursor: mem.read_u8(a.gActionSelectionCursor) & 3 };
    }
    if controller == a.HandleInputChooseMove {
        return Screen::MoveMenu { cursor: mem.read_u8(a.gMoveSelectionCursor) & 3 };
    }
    let instr = mem.read_u32(a.gBattlescriptCurrInstr);
    if (0x0800_0000..0x0A00_0000).contains(&instr) && mem.read_u8(a.gBattleScripting + SCRIPTING_LEARN_MOVE_STATE) == 1 {
        let op = mem.read_u8(instr);
        let yes_selected = mem.read_u8(a.gBattleCommunication + COMM_CURSOR_POSITION) == 0;
        if op == a.cmd_yesnoboxlearnmove {
            return Screen::YesNo { want_yes: false, yes_selected, text: "Delete a move to make room for it?" };
        }
        if op == a.cmd_yesnoboxstoplearningmove {
            return Screen::YesNo { want_yes: true, yes_selected, text: "Stop learning the move?" };
        }
    }
    Screen::Other
}

/// The press that moves the battle menu's cursor toward FIGHT, or selects it.
pub fn battle_menu_press(cursor: u8) -> emu::Buttons {
    if cursor & 1 != 0 {
        emu::Buttons::LEFT
    } else if cursor & 2 != 0 {
        emu::Buttons::UP
    } else {
        emu::Buttons::A
    }
}

/// The press that moves the move list's cursor toward `slot`, or selects it. The list is two by
/// two; going sideways first never crosses an empty slot.
pub fn move_menu_press(cursor: u8, slot: u8) -> emu::Buttons {
    let diff = cursor ^ slot;
    if diff & 1 != 0 {
        if cursor & 1 != 0 { emu::Buttons::LEFT } else { emu::Buttons::RIGHT }
    } else if diff & 2 != 0 {
        if cursor & 2 != 0 { emu::Buttons::UP } else { emu::Buttons::DOWN }
    } else {
        emu::Buttons::A
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emu::Buttons;

    #[test]
    fn menu_paths() {
        assert_eq!(battle_menu_press(0), Buttons::A);
        assert_eq!(battle_menu_press(3), Buttons::LEFT);
        assert_eq!(battle_menu_press(2), Buttons::UP);
        assert_eq!(move_menu_press(0, 3), Buttons::RIGHT);
        assert_eq!(move_menu_press(1, 3), Buttons::DOWN);
        assert_eq!(move_menu_press(3, 0), Buttons::LEFT);
        assert_eq!(move_menu_press(2, 0), Buttons::UP);
        assert_eq!(move_menu_press(2, 2), Buttons::A);
    }
}
