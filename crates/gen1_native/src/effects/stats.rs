//! The stat routines the effects, the core and the faint code share (`core.asm`):
//! `CalculateModifiedStat(s)`, `ApplyBadgeStatBoosts`, `ApplyBurnAndParalysisPenalties*`,
//! `QuarterSpeedDueToParalysis`, `HalveAttackDueToBurn`.

use crate::Battle;
use crate::consts::*;

impl Battle<'_> {
    /// `CalculateModifiedStats`: every stat of the side `wCalculateWhoseStats` names.
    pub(crate) fn calculate_modified_stats(&mut self) {
        for c in 0..4 {
            self.calculate_modified_stat(c);
        }
    }

    /// `CalculateModifiedStat` for stat `c` (0 attack, 1 defense, 2 speed, 3 special): the
    /// unmodified stat times the stage's ratio, capped at 999, at least 1.
    pub(crate) fn calculate_modified_stat(&mut self, c: u8) {
        let r = &self.e.ram;
        let (stat, unmod, mods) = if self.r(r.wCalculateWhoseStats) == 0 {
            (r.wBattleMonAttack, r.wPlayerMonUnmodifiedAttack, r.wPlayerMonStatMods)
        } else {
            (r.wEnemyMonAttack, r.wEnemyMonUnmodifiedAttack, r.wEnemyMonStatMods)
        };
        let b = self.r(mods + c as u16);
        let stat = stat + 2 * c as u16;
        let mut v = self.scale_by_stage(unmod + 2 * c as u16, b);
        if self.halted() {
            return;
        }
        // Only the quotient's low word is compared and kept.
        if v & 0xffff >= MAX_STAT_VALUE as u32 {
            v = MAX_STAT_VALUE as u32;
            let p = self.product() & 0xffff_0000 | v;
            self.set_product(p);
        }
        let mut v = v as u16;
        if v == 0 {
            v = 1;
        }
        self.w16(stat, v);
    }

    /// `ApplyBadgeStatBoosts`: each stat of the player's mon whose badge is owned (Boulder,
    /// Thunder, Soul, Volcano: bits 0, 2, 4, 6) times 1.125, capped at 999. Not in link battles.
    pub(crate) fn apply_badge_stat_boosts(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wLinkState) == LINK_STATE_BATTLING {
            return;
        }
        let badges = self.r(r.wObtainedBadges);
        for i in 0..4u16 {
            if badges & (1 << (2 * i)) == 0 {
                continue;
            }
            let at = r.wBattleMonAttack + 2 * i;
            let v = self.r16(at);
            let mut new = v.wrapping_add(v >> 3);
            if new >= MAX_STAT_VALUE {
                new = MAX_STAT_VALUE;
            }
            self.w16(at, new);
        }
    }

    /// `ApplyBurnAndParalysisPenaltiesToPlayer` (sets `hWhoseTurn` to 1).
    pub(crate) fn apply_burn_and_paralysis_penalties_to_player(&mut self) {
        self.set_turn(1);
        self.quarter_speed_due_to_paralysis();
        self.halve_attack_due_to_burn();
    }

    /// `ApplyBurnAndParalysisPenaltiesToEnemy` (sets `hWhoseTurn` to 0).
    pub(crate) fn apply_burn_and_paralysis_penalties_to_enemy(&mut self) {
        self.set_turn(0);
        self.quarter_speed_due_to_paralysis();
        self.halve_attack_due_to_burn();
    }

    /// `QuarterSpeedDueToParalysis` (of the side whose turn it is not), at least 1.
    pub(crate) fn quarter_speed_due_to_paralysis(&mut self) {
        let r = &self.e.ram;
        let (status, speed) = if self.player_turn() { (r.wEnemyMonStatus, r.wEnemyMonSpeed) } else { (r.wBattleMonStatus, r.wBattleMonSpeed) };
        if self.r(status) & (1 << PAR) == 0 {
            return;
        }
        let v = self.r16(speed) >> 2;
        self.w16(speed, if v == 0 { 1 } else { v });
    }

    /// `HalveAttackDueToBurn` (of the side whose turn it is not), at least 1.
    pub(crate) fn halve_attack_due_to_burn(&mut self) {
        let r = &self.e.ram;
        let (status, attack) = if self.player_turn() { (r.wEnemyMonStatus, r.wEnemyMonAttack) } else { (r.wBattleMonStatus, r.wBattleMonAttack) };
        if self.r(status) & (1 << BRN) == 0 {
            return;
        }
        let v = self.r16(attack) >> 1;
        self.w16(attack, if v == 0 { 1 } else { v });
    }
}
