//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `static bool8 ShouldSwitchIfPerishSong(void)` (battle_ai_switch_items.c:20)
    #[allow(unused_variables)]
    pub fn should_switch_if_perish_song(&mut self) -> bool {
        self.unsupported("ShouldSwitchIfPerishSong is not ported")
    }

    /// `static bool8 ShouldSwitchIfWonderGuard(void)` (battle_ai_switch_items.c:35)
    #[allow(unused_variables)]
    pub fn should_switch_if_wonder_guard(&mut self) -> bool {
        self.unsupported("ShouldSwitchIfWonderGuard is not ported")
    }

    /// `static bool8 FindMonThatAbsorbsOpponentsMove(void)` (battle_ai_switch_items.c:119)
    #[allow(unused_variables)]
    pub fn find_mon_that_absorbs_opponents_move(&mut self) -> bool {
        self.unsupported("FindMonThatAbsorbsOpponentsMove is not ported")
    }

    /// `static bool8 ShouldSwitchIfNaturalCure(void)` (battle_ai_switch_items.c:218)
    #[allow(unused_variables)]
    pub fn should_switch_if_natural_cure(&mut self) -> bool {
        self.unsupported("ShouldSwitchIfNaturalCure is not ported")
    }

    /// `static bool8 HasSuperEffectiveMoveAgainstOpponents(bool8 noRng)` (battle_ai_switch_items.c:258)
    #[allow(unused_variables)]
    pub fn has_super_effective_move_against_opponents(&mut self, no_rng: bool) -> bool {
        self.unsupported("HasSuperEffectiveMoveAgainstOpponents is not ported")
    }

    /// `static bool8 AreStatsRaised(void)` (battle_ai_switch_items.c:314)
    #[allow(unused_variables)]
    pub fn are_stats_raised(&mut self) -> bool {
        self.unsupported("AreStatsRaised is not ported")
    }

    /// `static bool8 FindMonWithFlagsAndSuperEffective(u8 flags, u8 moduloPercent)` (battle_ai_switch_items.c:328)
    #[allow(unused_variables)]
    pub fn find_mon_with_flags_and_super_effective(&mut self, flags: u8, modulo_percent: u8) -> bool {
        self.unsupported("FindMonWithFlagsAndSuperEffective is not ported")
    }

    /// `static bool8 ShouldSwitch(void)` (battle_ai_switch_items.c:429)
    #[allow(unused_variables)]
    pub fn should_switch(&mut self) -> bool {
        self.unsupported("ShouldSwitch is not ported")
    }

    /// `void AI_TrySwitchOrUseItem(void)` (battle_ai_switch_items.c:528)
    #[allow(unused_variables)]
    pub fn ai_try_switch_or_use_item(&mut self) {
        self.unsupported("AI_TrySwitchOrUseItem is not ported")
    }

    /// `static void ModulateByTypeEffectiveness(u8 atkType, u8 defType1, u8 defType2, u8 *var)` (battle_ai_switch_items.c:605)
    #[allow(unused_variables)]
    pub fn modulate_by_type_effectiveness(&mut self, atk_type: u8, def_type1: u8, def_type2: u8, var: u32 /* u8 *var (an address) */) {
        self.unsupported("ModulateByTypeEffectiveness is not ported")
    }

    /// `u8 GetMostSuitableMonToSwitchInto(void)` (battle_ai_switch_items.c:629)
    #[allow(unused_variables)]
    pub fn get_most_suitable_mon_to_switch_into(&mut self) -> u8 {
        self.unsupported("GetMostSuitableMonToSwitchInto is not ported")
    }

    /// `static bool8 ShouldUseItem(void)` (battle_ai_switch_items.c:808)
    #[allow(unused_variables)]
    pub fn should_use_item(&mut self) -> bool {
        self.unsupported("ShouldUseItem is not ported")
    }

}
