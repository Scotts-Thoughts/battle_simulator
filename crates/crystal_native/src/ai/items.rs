//! `engine/battle/ai/items.asm`: the trainer using an item or switching.
//!
//! Not ported yet.

use crate::Battle;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.ai_items`. RAM symbols are used
    /// through their `.addr`.
    AiItemSyms: crystal::Sym, |s| s;
}


impl Battle<'_> {
    /// `AI_SwitchOrTryItem`: true (carry) when the enemy switched or used an item instead of
    /// moving.
    pub(crate) fn ai_switch_or_try_item(&mut self) -> bool {
        self.unsupported("AI_SwitchOrTryItem");
        false
    }
}
