//! What is on screen, read from the tilemap in WRAM (`wTileMap`, 20x18 tiles): the battle menu,
//! the move list, a yes/no box, or anything else (text, animations), plus the cursor position.
//! Generation 1 draws its menus with the same characters as Crystal, in slightly different places.

use crate::addrs::Addrs;
use crystal::charmap::{decode_screen_row, encode};
use emu::Mem;

pub const WIDTH: usize = 20;
pub const HEIGHT: usize = 18;
const CURSOR: u8 = 0xed; // ▶

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// FIGHT / PkMn / ITEM / RUN. Cursor: 0 FIGHT, 1 PkMn, 2 ITEM, 3 RUN (row-major, like Crystal).
    BattleMenu { cursor: Option<u8> },
    /// The move list. Cursor: slot 0-3.
    MoveMenu { cursor: Option<u8> },
    /// The player's Mimic: "WHICH TECHNIQUE?" over the enemy's moves. Cursor: slot 0-3.
    MimicMenu { cursor: Option<u8> },
    /// A YES/NO box, with the text above it. `yes_selected` is where the cursor is.
    YesNo { text: String, yes_selected: bool },
    /// "Which move should be forgotten?" over a list of the learning Pokémon's moves. Cursor:
    /// slot 0-3.
    ForgetMenu { cursor: Option<u8> },
    Other,
}

pub struct Tilemap(pub Vec<u8>);

impl Tilemap {
    pub fn read(mem: &impl Mem, a: &Addrs) -> Tilemap {
        let t = a.wTileMap;
        Tilemap(mem.read_bytes(t.bank, t.addr, WIDTH * HEIGHT))
    }

    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.0[y * WIDTH + x]
    }

    pub fn row(&self, y: usize) -> &[u8] {
        &self.0[y * WIDTH..(y + 1) * WIDTH]
    }

    fn has(&self, x: usize, y: usize, text: &str) -> bool {
        let e = encode(text);
        self.row(y).get(x..x + e.len()) == Some(&e[..])
    }

    /// The text box (rows 13-16) as plain text.
    pub fn textbox(&self) -> String {
        (13..17).map(|y| decode_screen_row(&self.row(y)[1..19]).trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    }

    pub fn to_text(&self) -> String {
        (0..HEIGHT).map(|y| decode_screen_row(self.row(y))).collect::<Vec<_>>().join("\n")
    }

    /// Whether any of the enemy's picture (7x7 tiles from 12,0) is drawn: blank once it has slid
    /// off the screen after fainting.
    pub fn foe_pic_shown(&self) -> bool {
        (0..7).any(|y| self.row(y)[12..19].iter().any(|&t| t != 0x7f))
    }

    /// Whether any of the player's picture (within 7x7 tiles from 1,5) is drawn: blank once it has
    /// slid off the screen after fainting.
    pub fn my_pic_shown(&self) -> bool {
        (5..12).any(|y| self.row(y)[1..8].iter().any(|&t| t != 0x7f))
    }

    /// Whether a text box border is drawn anywhere on screen.
    pub fn has_box(&self) -> bool {
        self.0.iter().any(|&t| (0x79..=0x7e).contains(&t))
    }

    pub fn screen(&self) -> Screen {
        // Battle menu box: 8,12 - 19,17. Items at (10,14) FIGHT, (16,14) PkMn, (10,16) ITEM,
        // (16,16) RUN; the cursor is one column to the left of an item.
        if self.has(10, 14, "FIGHT") && self.has(10, 16, "ITEM") && self.has(16, 16, "RUN") {
            let cursor = [(9, 14), (15, 14), (9, 16), (15, 16)].iter().position(|&(x, y)| self.at(x, y) == CURSOR);
            return Screen::BattleMenu { cursor: cursor.map(|c| c as u8) };
        }
        // Move list: TYPE/ box at (1,9), or "disabled!" at (1,10) when the cursor is on a
        // disabled move; moves at (6, 13..16), cursor in column 5.
        if self.has(1, 9, "TYPE/") || self.has(1, 10, "disabled!") || self.has(1, 10, "Disabled!") {
            let cursor = (0..4).find(|&i| self.at(5, 13 + i) == CURSOR);
            return Screen::MoveMenu { cursor: cursor.map(|c| c as u8) };
        }
        // Mimic's list of the enemy's moves: a box from (0,7), moves at (2, 8..11), cursor in
        // column 1, "WHICH TECHNIQUE?" in the text box.
        if self.at(0, 7) == 0x79 && self.textbox().contains("WHICH TECHNIQUE?") {
            let cursor = (0..4).find(|&i| self.at(1, 8 + i) == CURSOR);
            return Screen::MimicMenu { cursor: cursor.map(|c| c as u8) };
        }
        // The move to forget for a new one (`LearnMove`'s `TryingToLearn`): a box from (4,7),
        // moves at (6, 8..11), cursor in column 5, "Which move should be forgotten?" below.
        if self.at(4, 7) == 0x79 && self.textbox().to_ascii_lowercase().contains("forgotten") {
            let cursor = (0..4).find(|&i| self.at(5, 8 + i) == CURSOR);
            return Screen::ForgetMenu { cursor: cursor.map(|c| c as u8) };
        }
        // Yes/no box: YES and NO one above the other with a cursor beside one of them.
        for y in 0..HEIGHT - 2 {
            for x in 1..WIDTH - 3 {
                if self.has(x, y, "YES") && self.has(x, y + 2, "NO") {
                    let yes_selected = self.at(x - 1, y) == CURSOR;
                    if yes_selected || self.at(x - 1, y + 2) == CURSOR {
                        return Screen::YesNo { text: self.textbox(), yes_selected };
                    }
                }
            }
        }
        Screen::Other
    }
}
