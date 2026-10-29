//! `engine/battle/ai/items.asm`: the trainer using an item or switching.
//!
//! Not ported yet.

use crate::Battle;

impl Battle<'_> {
    /// `AI_SwitchOrTryItem`: true (carry) when the enemy switched or used an item instead of
    /// moving.
    pub(crate) fn ai_switch_or_try_item(&mut self) -> bool {
        self.unsupported("AI_SwitchOrTryItem");
        false
    }
}
