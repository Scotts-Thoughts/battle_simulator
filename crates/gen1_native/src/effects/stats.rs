//! The stat routines the effects, the core and the faint code share (`core.asm`):
//! `CalculateModifiedStat(s)`, `ApplyBadgeStatBoosts`, `ApplyBurnAndParalysisPenalties*`,
//! `QuarterSpeedDueToParalysis`, `HalveAttackDueToBurn`.

use crate::Battle;

impl Battle<'_> {
    /// `CalculateModifiedStats`: every stat of the side `wCalculateWhoseStats` names.
    pub(crate) fn calculate_modified_stats(&mut self) {
        self.unsupported("CalculateModifiedStats");
    }

    /// `CalculateModifiedStat` for stat `c` (0 attack, 1 defense, 2 speed, 3 special).
    pub(crate) fn calculate_modified_stat(&mut self, _c: u8) {
        self.unsupported("CalculateModifiedStat");
    }

    /// `ApplyBadgeStatBoosts`.
    pub(crate) fn apply_badge_stat_boosts(&mut self) {
        self.unsupported("ApplyBadgeStatBoosts");
    }

    /// `ApplyBurnAndParalysisPenaltiesToPlayer` (sets `hWhoseTurn` to 1).
    pub(crate) fn apply_burn_and_paralysis_penalties_to_player(&mut self) {
        self.unsupported("ApplyBurnAndParalysisPenaltiesToPlayer");
    }

    /// `ApplyBurnAndParalysisPenaltiesToEnemy` (sets `hWhoseTurn` to 0).
    pub(crate) fn apply_burn_and_paralysis_penalties_to_enemy(&mut self) {
        self.unsupported("ApplyBurnAndParalysisPenaltiesToEnemy");
    }

    /// `QuarterSpeedDueToParalysis` (of the side whose turn it is not).
    pub(crate) fn quarter_speed_due_to_paralysis(&mut self) {
        self.unsupported("QuarterSpeedDueToParalysis");
    }

    /// `HalveAttackDueToBurn` (of the side whose turn it is not).
    pub(crate) fn halve_attack_due_to_burn(&mut self) {
        self.unsupported("HalveAttackDueToBurn");
    }
}
