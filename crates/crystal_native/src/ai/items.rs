//! `engine/battle/ai/items.asm`: the trainer using an item or switching instead of moving.
//!
//! `AI_SwitchOrTryItem` runs on the enemy's turn (`hBattleTurn` = 1) before it moves. A trainer
//! whose class switches (`TrainerClassAttributes`' switch flags) first asks `CheckAbleToSwitch`
//! (`switch.rs`) and rolls against its answer; otherwise, or when it does not switch, it looks
//! through `AI_Items` for an item it holds and whose conditions hold, and uses it.
//!
//! What the items do to the screen (the text, the HP bar, the HUD) is left out, except for the
//! bytes of work RAM those routines leave changed: the item's name in `wMonOrItemNameBuffer`, the
//! HP bar's pixel counts, and what `DrawEnemyHUD`'s `GetBaseData` leaves in `wCurBaseData`.

use crate::Battle;
use crate::consts::*;
use crate::home::percent;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.ai_items`. RAM symbols are used
    /// through their `.addr`.
    AiItemSyms: crystal::Sym, |s| s;
    // ROM
    TrainerClassAttributes, AI_Items, NamesPointers, DrawEnemyHUDBorderTiles = "DrawEnemyHUDBorder.tiles",
    // RAM
    wEnemyAISwitchScore, wEnemySwitchMonParam, wCurEnemyItem, wCurBaseData, wBaseDexNo, wBaseType,
    wMonOrItemNameBuffer, wStringBuffer1, wNamedObjectType, wUnusedNamesPointer, wMonType,
    wCurHPAnimMaxHP, wCurHPAnimOldHP, wCurHPAnimNewHP, wCurHPBarPixels, wNewHPBarPixels,
    wTempMonDVs, wEnemyBackupDVs, wTrainerHUDTiles, wTempMonLevel, wTextDecimalByte,
    wCurHPAnimDeltaHP, wCurHPAnimLowHP, wCurHPAnimHighHP,
}

/// `HP_BAR_LENGTH_PX`.
const HP_BAR_LENGTH_PX: u8 = 48;

/// The handlers of `AI_Items`, matched to the table's entries by their local label.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum AiItem {
    FullRestore,
    MaxPotion,
    HyperPotion,
    SuperPotion,
    Potion,
    XAccuracy,
    FullHeal,
    GuardSpec,
    DireHit,
    XAttack,
    XDefend,
    XSpeed,
    XSpecial,
}

impl AiItem {
    fn by_label(label: &str) -> Option<AiItem> {
        Some(match label {
            "AI_Items.FullRestore" => AiItem::FullRestore,
            "AI_Items.MaxPotion" => AiItem::MaxPotion,
            "AI_Items.HyperPotion" => AiItem::HyperPotion,
            "AI_Items.SuperPotion" => AiItem::SuperPotion,
            "AI_Items.Potion" => AiItem::Potion,
            "AI_Items.XAccuracy" => AiItem::XAccuracy,
            "AI_Items.FullHeal" => AiItem::FullHeal,
            "AI_Items.GuardSpec" => AiItem::GuardSpec,
            "AI_Items.DireHit" => AiItem::DireHit,
            "AI_Items.XAttack" => AiItem::XAttack,
            "AI_Items.XDefend" => AiItem::XDefend,
            "AI_Items.XSpeed" => AiItem::XSpeed,
            "AI_Items.XSpecial" => AiItem::XSpecial,
            _ => return None,
        })
    }
}

impl Battle<'_> {
    /// `AI_SwitchOrTryItem`: true (carry) when the enemy switched or used an item instead of
    /// moving.
    pub(crate) fn ai_switch_or_try_item(&mut self) -> bool {
        let r = &self.e.ram;
        if self.r(r.wBattleMode) == 1 {
            return false;
        }
        if self.r(r.wLinkMode) != 0 {
            return false;
        }
        if self.check_enemy_locked_in() {
            return false;
        }
        if self.bit(r.wPlayerSubStatus5, SUBSTATUS_CANT_RUN) || self.r(r.wEnemyWrapCount) != 0 {
            return self.ai_try_item();
        }
        if self.r(r.wInBattleTowerBattle) != 0 {
            // (Battle Tower trainers read the first class's flags.)
            self.unsupported("AI_SwitchOrTryItem in the Battle Tower");
            return false;
        }
        let flags = self.trainer_ai_item_switch();
        if flags & (1 << SWITCH_OFTEN_F) != 0 {
            self.switch_often()
        } else if flags & (1 << SWITCH_RARELY_F) != 0 {
            self.switch_rarely()
        } else if flags & (1 << SWITCH_SOMETIMES_F) != 0 {
            self.switch_sometimes()
        } else {
            self.ai_try_item()
        }
    }

    /// The low byte of the trainer class's `TRNATTR_AI_ITEM_SWITCH` (what `bc` points at in
    /// `AI_TryItem`'s handlers).
    fn trainer_ai_item_switch(&self) -> u8 {
        let t = self.e.ai_items.TrainerClassAttributes;
        let class = self.r(self.e.ram.wTrainerClass).wrapping_sub(1);
        let at = t.addr.wrapping_add(class as u16 * NUM_TRAINER_ATTRIBUTES as u16 + TRNATTR_AI_ITEM_SWITCH as u16);
        self.rom(t.bank, at)
    }

    /// `SwitchOften`.
    fn switch_often(&mut self) -> bool {
        self.switch_with_chances("SwitchOften", percent(50) + 1, percent(79) - 1, percent(4))
    }

    /// `SwitchRarely`.
    fn switch_rarely(&mut self) -> bool {
        self.switch_with_chances("SwitchRarely", percent(8), percent(12), percent(79) - 1)
    }

    /// `SwitchSometimes`.
    fn switch_sometimes(&mut self) -> bool {
        self.switch_with_chances("SwitchSometimes", percent(20) - 1, percent(50) + 1, percent(20) - 1)
    }

    /// The body the three `Switch*` routines share: `CheckAbleToSwitch`, then a roll by its
    /// answer's high nybble. Below `p10` (answer `$1x`) or `p20` (`$2x`) switches; for the rest
    /// (`$3x`), below `p30` does not.
    fn switch_with_chances(&mut self, from: &'static str, p10: u8, p20: u8, p30: u8) -> bool {
        self.check_able_to_switch();
        if self.halted() {
            return false;
        }
        let param = self.r(self.e.ai_items.wEnemySwitchMonParam.addr);
        let switch = match param & 0xf0 {
            0 => false,
            0x10 => self.random(from) < p10,
            0x20 => self.random(from) < p20,
            _ => self.random(from) >= p30,
        };
        if !switch {
            return self.ai_try_item();
        }
        // .switch: the party slot (1-6) to switch to.
        let a = self.e.ram.wEnemySwitchMonIndex;
        self.w(a, (param & 0xf) + 1);
        self.ai_try_switch()
    }

    // --- AI_TryItem -------------------------------------------------------------------------

    /// `AI_TryItem`: true (carry) when the enemy used an item.
    fn ai_try_item(&mut self) -> bool {
        let r = &self.e.ram;
        if self.r(r.wInBattleTowerBattle) != 0 {
            return false;
        }
        if self.r(r.wEnemyTrainerItem1) | self.r(r.wEnemyTrainerItem2) == 0 {
            return false;
        }
        if !self.ai_try_item_is_highest_level() {
            return false;
        }
        let attrs = self.trainer_ai_item_switch();
        let table = self.e.ai_items.AI_Items;
        let mut hl = table.addr;
        // de: the trainer's item slot being compared. (A handler that declines leaves de where
        // it matched, so after the second slot matched, the loop goes on comparing the second
        // slot and the byte after it, as the game does.)
        let mut de = r.wEnemyTrainerItem1;
        loop {
            let item = self.rom(table.bank, hl);
            if item == 0xff {
                return false;
            }
            let matched = if self.r(de) == item {
                true
            } else {
                de += 1;
                if self.r(de) == item {
                    true
                } else {
                    de -= 1;
                    false
                }
            };
            if !matched {
                hl += 3;
                continue;
            }
            // .has_item: call the handler; carry = do not use it.
            let ptr = self.e.rom_word(table.bank, hl + 1);
            let label = self.e.syms.name_at(table.bank, ptr).unwrap_or("?");
            let Some(handler) = AiItem::by_label(label) else {
                self.unsupported(format!("AI_TryItem handler {label}"));
                return false;
            };
            let dont_use = self.ai_item(handler, attrs);
            if self.halted() {
                return false;
            }
            hl += 3;
            if dont_use {
                continue;
            }
            // used item
            self.w(de, 0);
            self.w(r.wEnemyGoesFirst, 1);
            self.res(r.wEnemySubStatus3, SUBSTATUS_BIDE);
            self.w(r.wEnemyFuryCutterCount, 0);
            self.w(r.wEnemyProtectCount, 0);
            self.w(r.wEnemyRageCounter, 0);
            self.res(r.wEnemySubStatus4, SUBSTATUS_RAGE);
            self.w(r.wLastEnemyCounterMove, 0);
            return true;
        }
    }

    /// `AI_TryItem.IsHighestLevel`: true (carry) when the enemy out is at least as high a level
    /// as every other in the party.
    fn ai_try_item_is_highest_level(&self) -> bool {
        let r = &self.e.ram;
        let len = PARTYMON_STRUCT_LENGTH as u16;
        // (`ld d, [wOTPartyCount]` ... `dec d; jr nz`: a count of 0 would go round 256 times.)
        let count = match self.r(r.wOTPartyCount) {
            0 => 256,
            n => n as u16,
        };
        let mut e = 0u8;
        for i in 0..count {
            let a = self.r(r.wOTPartyMon1Level.wrapping_add(i * len));
            if a >= e {
                e = a;
            }
        }
        let cur = self.r(r.wOTPartyMon1Level + self.r(r.wCurOTMon) as u16 * len);
        cur >= e
    }

    /// One `AI_Items` handler, with `attrs` the trainer class's item flags (`[bc]`): true
    /// (carry) when it decided not to use the item; otherwise it used it.
    fn ai_item(&mut self, item: AiItem, attrs: u8) -> bool {
        match item {
            AiItem::FullHeal => {
                if self.ai_items_status(attrs) {
                    return true;
                }
                self.enemy_used_full_heal();
                false
            }
            AiItem::FullRestore => {
                if self.ai_items_heal_item(attrs) {
                    if self.halted() || attrs & (1 << CONTEXT_USE_F) == 0 {
                        return true;
                    }
                    if self.ai_items_status(attrs) {
                        return true;
                    }
                }
                if self.halted() {
                    return true;
                }
                // .UseFullRestore
                self.enemy_used_full_restore();
                false
            }
            AiItem::MaxPotion => {
                if self.ai_items_heal_item(attrs) || self.halted() {
                    return true;
                }
                self.enemy_used_max_potion();
                false
            }
            AiItem::HyperPotion | AiItem::SuperPotion | AiItem::Potion => {
                if self.ai_items_heal_item(attrs) || self.halted() {
                    return true;
                }
                let (id, amount) = match item {
                    AiItem::HyperPotion => (HYPER_POTION, 200),
                    AiItem::SuperPotion => (SUPER_POTION, 50),
                    _ => (POTION, 20),
                };
                self.enemy_potion_continue(id, amount);
                false
            }
            AiItem::XAccuracy | AiItem::GuardSpec | AiItem::DireHit => {
                if self.ai_items_x_item(attrs) {
                    return true;
                }
                let (id, bit) = match item {
                    AiItem::XAccuracy => (X_ACCURACY, SUBSTATUS_X_ACCURACY),
                    AiItem::GuardSpec => (GUARD_SPEC, SUBSTATUS_MIST),
                    _ => (DIRE_HIT, SUBSTATUS_FOCUS_ENERGY),
                };
                // EnemyUsedXAccuracy / EnemyUsedGuardSpec / EnemyUsedDireHit
                let s4 = self.e.ram.wEnemySubStatus4;
                self.set(s4, bit);
                self.emit(crate::Event::Changed);
                self.print_text_used_item_on_and_ai_update_hud(id);
                false
            }
            AiItem::XAttack | AiItem::XDefend | AiItem::XSpeed | AiItem::XSpecial => {
                if self.ai_items_x_item(attrs) {
                    return true;
                }
                let (id, stat) = match item {
                    AiItem::XAttack => (X_ATTACK, ATTACK),
                    AiItem::XDefend => (X_DEFEND, DEFENSE),
                    AiItem::XSpeed => (X_SPEED, SPEED),
                    _ => (X_SPECIAL, SP_ATTACK),
                };
                self.enemy_used_x_item(id, stat);
                false
            }
        }
    }

    /// `AI_Items.Status`: true (carry) = do not use. With `CONTEXT_USE`, only for a badly
    /// poisoned (Toxic count 4 or more, then a 50% roll), asleep or frozen mon.
    fn ai_items_status(&mut self, attrs: u8) -> bool {
        let r = &self.e.ram;
        if self.r(r.wEnemyMonStatus) == 0 {
            return true;
        }
        if attrs & (1 << CONTEXT_USE_F) == 0 {
            if attrs & (1 << ALWAYS_USE_F) != 0 {
                return false;
            }
            return self.random("AI_Items.Status") >= percent(20) - 1;
        }
        // .StatusCheckContext
        if self.bit(r.wEnemySubStatus5, SUBSTATUS_TOXIC)
            && self.r(r.wEnemyToxicCount) >= 4
            && self.random("AI_Items.StatusCheckContext") < percent(50) + 1
        {
            return false;
        }
        // .FailToxicCheck
        self.r(r.wEnemyMonStatus) & (1 << FRZ | SLP_MASK) == 0
    }

    /// `AI_Items.HealItem`: true (carry) = do not use. Never above half HP; with `CONTEXT_USE`,
    /// at or below a quarter, or 20% of the time between; otherwise below a quarter, or half
    /// the time between (`UNKNOWN_USE`: never at or below a quarter, 80% between).
    fn ai_items_heal_item(&mut self, attrs: u8) -> bool {
        if attrs & (1 << CONTEXT_USE_F) != 0 {
            // .CheckHalfOrQuarterHP
            if self.ai_check_enemy_half_hp() {
                return true;
            }
            if !self.ai_check_enemy_quarter_hp() {
                return false;
            }
            return self.random("AI_Items.CheckHalfOrQuarterHP") >= percent(20) - 1;
        }
        if self.ai_check_enemy_half_hp() {
            return true;
        }
        if attrs & (1 << UNKNOWN_USE_F) != 0 {
            // .CheckQuarterHP
            if self.ai_check_enemy_quarter_hp() {
                return true;
            }
            return self.random("AI_Items.CheckQuarterHP") < percent(20) - 1;
        }
        if !self.ai_check_enemy_quarter_hp() {
            return false;
        }
        self.random("AI_Items.HealItem") >= percent(50) + 1
    }

    /// `AI_Items.XItem`: true (carry) = do not use. On the mon's first turn out: always with
    /// `ALWAYS_USE`, else a 50% roll (and another without `CONTEXT_USE`); after that, only with
    /// `ALWAYS_USE`, 20% of the time.
    fn ai_items_x_item(&mut self, attrs: u8) -> bool {
        if self.r(self.e.ram.wEnemyTurnsTaken) == 0 {
            if attrs & (1 << ALWAYS_USE_F) != 0 {
                return false;
            }
            if self.random("AI_Items.XItem") < percent(50) + 1 {
                return true;
            }
            if attrs & (1 << CONTEXT_USE_F) != 0 {
                return false;
            }
            return self.random("AI_Items.XItem") < percent(50) + 1;
        }
        // .notfirstturnout
        if attrs & (1 << ALWAYS_USE_F) == 0 {
            return true;
        }
        self.random("AI_Items.notfirstturnout") >= percent(20) - 1
    }

    // --- the items --------------------------------------------------------------------------

    /// `EnemyUsedFullHeal`.
    fn enemy_used_full_heal(&mut self) {
        self.ai_heal_status();
        self.print_text_used_item_on_and_ai_update_hud(FULL_HEAL);
    }

    /// `EnemyUsedMaxPotion`.
    fn enemy_used_max_potion(&mut self) {
        let a = self.e.ai_items.wCurEnemyItem.addr;
        self.w(a, MAX_POTION);
        self.full_restore_continue();
    }

    /// `EnemyUsedFullRestore` (it cures confusion but, like Full Heal, not Nightmare).
    fn enemy_used_full_restore(&mut self) {
        self.ai_heal_status();
        let r = &self.e.ram;
        self.w(self.e.ai_items.wCurEnemyItem.addr, FULL_RESTORE);
        self.res(r.wEnemySubStatus3, SUBSTATUS_CONFUSED);
        self.w(r.wEnemyConfuseCount, 0);
        self.full_restore_continue();
    }

    /// `FullRestoreContinue`: HP to full.
    fn full_restore_continue(&mut self) {
        let r = &self.e.ram;
        let s = &self.e.ai_items;
        let (hp, max) = (self.r16(r.wEnemyMonHP), self.r16(r.wEnemyMonMaxHP));
        // (The animation's HP buffers are little endian.)
        self.w16_le(s.wCurHPAnimOldHP.addr, hp);
        self.w16_le(s.wCurHPAnimNewHP.addr, max);
        self.w16_le(s.wCurHPAnimMaxHP.addr, max);
        self.w16(r.wEnemyMonHP, max);
        self.enemy_potion_finish();
    }

    /// `EnemyUsedPotion` / `EnemyUsedSuperPotion` / `EnemyUsedHyperPotion` and
    /// `EnemyPotionContinue`: `amount` more HP, up to the maximum.
    fn enemy_potion_continue(&mut self, id: u8, amount: u8) {
        let r = &self.e.ram;
        let s = &self.e.ai_items;
        self.w(s.wCurEnemyItem.addr, id);
        let hp = self.r16(r.wEnemyMonHP);
        let max = self.r16(r.wEnemyMonMaxHP);
        self.w16_le(s.wCurHPAnimOldHP.addr, hp);
        let mut new = hp.wrapping_add(amount as u16);
        self.w16_le(s.wCurHPAnimMaxHP.addr, max);
        if max < new {
            new = max;
        }
        self.w16(r.wEnemyMonHP, new);
        self.w16_le(s.wCurHPAnimNewHP.addr, new);
        self.enemy_potion_finish();
    }

    /// `EnemyPotionFinish`: the text, the HP bar's animation and the HUD.
    fn enemy_potion_finish(&mut self) {
        self.print_text_used_item_on();
        let a = self.e.ram.wWhichHPBar;
        self.w(a, 0);
        self.animate_hp_bar_leftovers();
        let hp = self.r16(self.e.ram.wEnemyMonHP);
        self.emit(crate::Event::Heal { on_player: false, hp_after: hp });
        self.ai_update_hud();
    }

    /// `AI_HealStatus`: clear the enemy's status (in the party too) and Toxic.
    fn ai_heal_status(&mut self) {
        let r = &self.e.ram;
        let at = self.ot_party_attr(MON_STATUS);
        self.w(at, 0);
        self.w(r.wEnemyMonStatus, 0);
        self.res(r.wEnemySubStatus5, SUBSTATUS_TOXIC);
        self.emit(crate::Event::Changed);
    }

    /// `EnemyUsedXItem`: the text, then `RaiseStat` on `stat`.
    fn enemy_used_x_item(&mut self, id: u8, stat: u8) {
        self.w(self.e.ai_items.wCurEnemyItem.addr, id);
        self.print_text_used_item_on();
        self.raise_stat(stat);
        if self.halted() {
            return;
        }
        self.emit(crate::Event::Changed);
        self.ai_update_hud();
    }

    /// `PrintText_UsedItemOn_AND_AIUpdateHUD`.
    fn print_text_used_item_on_and_ai_update_hud(&mut self, id: u8) {
        self.w(self.e.ai_items.wCurEnemyItem.addr, id);
        self.print_text_used_item_on();
        self.ai_update_hud();
    }

    /// `PrintText_UsedItemOn`: the item's name into `wMonOrItemNameBuffer` (`GetItemName`); the
    /// text itself is not printed.
    fn print_text_used_item_on(&mut self) {
        let r = &self.e.ram;
        let s = &self.e.ai_items;
        let item = self.r(s.wCurEnemyItem.addr);
        self.w(r.wNamedObjectIndex, item);
        // GetItemName (the AI's items are not TMs).
        if item >= TM01 {
            self.unsupported("GetItemName of a TM or HM");
            return;
        }
        self.w(r.wCurSpecies, item);
        self.w(s.wNamedObjectType.addr, ITEM_NAME);
        self.get_name();
        self.copy(s.wStringBuffer1.addr, s.wMonOrItemNameBuffer.addr, ITEM_NAME_LENGTH as u16);
    }

    /// `GetName` for a list in ROM (`wNamedObjectType` other than `MON_NAME`): name
    /// `wCurSpecies` into `wStringBuffer1`.
    fn get_name(&mut self) {
        let s = &self.e.ai_items;
        let kind = self.r(s.wNamedObjectType.addr);
        let np = s.NamesPointers;
        let entry = np.addr + 3 * (kind as u16).wrapping_sub(1);
        let bank = self.rom(np.bank, entry);
        let mut p = self.e.rom_word(np.bank, entry + 1);
        if p >= 0x8000 {
            self.unsupported("GetName of a list in RAM");
            return;
        }
        // GetNthString
        let n = self.r(self.e.ram.wCurSpecies).wrapping_sub(1);
        for _ in 0..n {
            while self.rom(bank, p) != 0x50 {
                p = p.wrapping_add(1);
            }
            p = p.wrapping_add(1);
        }
        let to = s.wStringBuffer1.addr;
        for i in 0..ITEM_NAME_LENGTH as u16 {
            let v = self.rom(bank, p.wrapping_add(i));
            self.w(to + i, v);
        }
        self.w16_le(s.wUnusedNamesPointer.addr, to + ITEM_NAME_LENGTH as u16);
    }

    /// `AIUpdateHUD`: the enemy back into its party struct, the HUD redrawn, one item use
    /// counted in `wEnemyItemState`.
    fn ai_update_hud(&mut self) {
        self.update_enemy_mon_in_party();
        self.draw_enemy_hud_leftovers();
        let a = self.e.ram.wEnemyItemState;
        let v = self.r(a).wrapping_sub(1);
        self.w(a, v);
    }

    /// What `UpdateEnemyHUD` (`DrawEnemyHUD`) leaves in work RAM besides the screen: the border's
    /// tiles in `wTrainerHUDTiles` (`DrawEnemyHUDBorder`), the enemy's species in `wCurSpecies`
    /// and `wCurPartySpecies` and its base data (`GetBaseData`), its DVs in `wTempMonDVs` and
    /// `TEMPMON` in `wMonType` (for `GetGender`).
    fn draw_enemy_hud_leftovers(&mut self) {
        let r = &self.e.ram;
        let s = &self.e.ai_items;
        let tiles = s.DrawEnemyHUDBorderTiles;
        for i in 0..4u16 {
            let v = self.rom(tiles.bank, tiles.addr + i);
            self.w(s.wTrainerHUDTiles.addr + i, v);
        }
        let species = self.r(r.wTempEnemyMonSpecies);
        self.w(r.wCurSpecies, species);
        self.w(r.wCurPartySpecies, species);
        self.get_base_data();
        let dvs = if self.bit(r.wEnemySubStatus5, SUBSTATUS_TRANSFORMED) { s.wEnemyBackupDVs.addr } else { r.wEnemyMonDVs };
        self.copy(dvs, s.wTempMonDVs.addr, 2);
        self.w(s.wMonType.addr, TEMPMON);
        // PrintLevel, when PlaceNonFaintStatus has no status to show: Print8BitNumLeftAlign
        // leaves the level in wTextDecimalByte (which is also wTypeMatchup).
        let status = self.r(r.wEnemyMonStatus);
        if status & (1 << PSN | 1 << BRN | 1 << FRZ | 1 << PAR | SLP_MASK) == 0 {
            let level = self.r(r.wEnemyMonLevel);
            self.w(s.wTempMonLevel.addr, level);
            self.w(s.wTextDecimalByte.addr, level);
        }
    }

    /// What `AnimateHPBar` (`_AnimateHPBar`) leaves in work RAM besides the screen: its
    /// variables (`wCurHPAnim*`, `wCurHPBarPixels`, which shares its byte with
    /// `wCurEnemyItem`, `wNewHPBarPixels`) as they are when the animation ends, worked out by
    /// running its loops without the drawing.
    fn animate_hp_bar_leftovers(&mut self) {
        let s = &self.e.ai_items;
        let max = self.r16_le(s.wCurHPAnimMaxHP.addr);
        let old = self.r16_le(s.wCurHPAnimOldHP.addr);
        let new = self.r16_le(s.wCurHPAnimNewHP.addr);
        // .ComputePixels
        let mut cur = self.compute_hp_bar_pixels(old, max);
        let new_px = self.compute_hp_bar_pixels(new, max);
        let up = new >= old;
        let delta = if up { new - old } else { old - new };
        let (low, high) = if up { (old as u8, new as u8) } else { (new as u8, old as u8) };
        self.w(s.wCurHPAnimLowHP.addr, low);
        self.w(s.wCurHPAnimHighHP.addr, high);
        // (DeltaHP is stored high byte first.)
        self.w16(s.wCurHPAnimDeltaHP.addr, delta);
        let step: u16 = if up { 1 } else { 0xffff };
        if max >= HP_BAR_LENGTH_PX as u16 {
            // .LongAnimLoop / LongAnim_UpdateVariables: the HP steps by one; what it stores as
            // the "pixels" is the low byte of the HP before the step (ComputeHPBarPixels'
            // answer in e is lost to `pop de`).
            let mut hp = old;
            while hp != new {
                cur = hp as u8;
                hp = hp.wrapping_add(step);
                self.w16_le(s.wCurHPAnimOldHP.addr, hp);
            }
        } else {
            // .ShortAnimLoop / ShortAnim_UpdateVariables: the pixels step by one, and
            // ShortHPBar_CalcPixelFrame puts an HP for them in wCurHPAnimOldHP.
            while cur != new_px {
                cur = cur.wrapping_add(step as u8);
                let a = if cur >= HP_BAR_LENGTH_PX {
                    max as u8
                } else if cur == 0 {
                    0
                } else {
                    // b = cur * max / 48 + 1 (the routine's rounding always adds one), within
                    // [LowHP, HighHP].
                    let b = ((cur as u16 * (max as u8) as u16) / HP_BAR_LENGTH_PX as u16 + 1) as u8;
                    if low >= b {
                        low
                    } else if high < b {
                        high
                    } else {
                        b
                    }
                };
                self.w(s.wCurHPAnimOldHP.addr, a);
            }
        }
        self.w(s.wCurHPBarPixels.addr, cur);
        self.w(s.wNewHPBarPixels.addr, new_px);
    }

    /// `ComputeHPBarPixels`: `hp * 48 / max` pixels (at least 1 for HP above 0), through the
    /// game's multiply and divide.
    fn compute_hp_bar_pixels(&mut self, hp: u16, max: u16) -> u8 {
        if hp == 0 {
            return 0;
        }
        let r = &self.e.ram;
        let [b, c] = hp.to_be_bytes();
        let [d, mut e] = max.to_be_bytes();
        self.w(r.hMultiplicand, 0);
        self.w(r.hMultiplicand + 1, b);
        self.w(r.hMultiplicand + 2, c);
        self.w(r.hMultiplier, HP_BAR_LENGTH_PX);
        self.multiply();
        if d != 0 {
            // de and the product's low word divided by 4.
            e = (max >> 2) as u8;
            let lo = u16::from_be_bytes([self.r(r.hProduct + 2), self.r(r.hProduct + 3)]) >> 2;
            let [hi, lo] = lo.to_be_bytes();
            self.w(r.hDividend + 3, lo);
            self.w(r.hDividend + 2, hi);
        }
        self.w(r.hDivisor, e);
        self.divide(4);
        match self.r(r.hQuotient + 3) {
            0 => 1,
            px => px,
        }
    }

    #[inline]
    fn w16_le(&mut self, a: u16, v: u16) {
        let [lo, hi] = v.to_le_bytes();
        self.w(a, lo);
        self.w(a + 1, hi);
    }

    #[inline]
    fn r16_le(&self, a: u16) -> u16 {
        u16::from_le_bytes([self.r(a), self.r(a + 1)])
    }

    // --- switching --------------------------------------------------------------------------

    /// `AI_TrySwitch`: switch (to `wEnemySwitchMonIndex`) if two or more of the party have HP.
    /// True (carry) when it switched.
    fn ai_try_switch(&mut self) -> bool {
        let r = &self.e.ram;
        let count = match self.r(r.wOTPartyCount) {
            0 => 256,
            n => n as u16,
        };
        let mut alive = 0u8;
        for i in 0..count {
            if self.r16(r.wOTPartyMon1HP.wrapping_add(i * PARTYMON_STRUCT_LENGTH as u16)) != 0 {
                alive = alive.wrapping_add(1);
            }
        }
        if alive >= 2 {
            return self.ai_switch();
        }
        false
    }

    /// `AI_Switch`: the enemy withdraws its mon (Pursuit may hit it on the way) and sends out
    /// `wEnemySwitchMonIndex`.
    fn ai_switch(&mut self) -> bool {
        let r = &self.e.ram;
        self.w(r.wEnemyIsSwitching, 1);
        self.w(r.wEnemyGoesFirst, 1);
        self.res(r.wEnemySubStatus4, SUBSTATUS_RAGE);
        self.set_player_turn();
        let _fainted = self.pursuit_switch();
        if self.halted() {
            return false;
        }
        // The enemy's status and HP back into its party struct.
        let at = self.ot_party_attr(MON_STATUS);
        self.copy(r.wEnemyMonStatus, at, (MON_MAXHP - MON_STATUS) as u16);
        // (EnemyWithdrewText unless Pursuit made it faint.)
        self.w(r.wBattleHasJustStarted, 1);
        self.new_enemy_mon_status();
        if self.halted() {
            return false;
        }
        self.reset_enemy_stat_levels();
        if self.halted() {
            return false;
        }
        self.res(r.wPlayerSubStatus1, SUBSTATUS_IN_LOVE);
        self.enemy_switch();
        if self.halted() {
            return false;
        }
        self.reset_battle_participants();
        if self.halted() {
            return false;
        }
        self.w(r.wBattleHasJustStarted, 0);
        // (Link battles return without carry; they never get here.)
        self.r(r.wLinkMode) == 0
    }

    /// `GetBaseData`: the base data of `wCurSpecies` into `wCurBaseData`, with the species in
    /// `wBaseDexNo`.
    pub(crate) fn get_base_data(&mut self) {
        let s = &self.e.ai_items;
        let species = self.r(self.e.ram.wCurSpecies);
        if species == EGG {
            self.unsupported("GetBaseData of an Egg");
            return;
        }
        let t = self.e.romsym.BaseData;
        let from = t.addr.wrapping_add(species.wrapping_sub(1) as u16 * BASE_DATA_SIZE as u16);
        let to = s.wCurBaseData.addr;
        for i in 0..BASE_DATA_SIZE as u16 {
            let v = self.rom(t.bank, from.wrapping_add(i));
            self.w(to + i, v);
        }
        self.w(s.wBaseDexNo.addr, species);
    }

    // --- stubs of routines owned by other modules (removed at merge) ---

    /// `AICheckEnemyHalfHP` (`ai/scoring.asm`): true (carry) when the enemy has more than half
    /// its HP.
    pub(crate) fn ai_check_enemy_half_hp(&mut self) -> bool {
        self.unsupported("AICheckEnemyHalfHP");
        false
    }

    /// `AICheckEnemyQuarterHP` (`ai/scoring.asm`): true (carry) when the enemy has more than a
    /// quarter of its HP.
    pub(crate) fn ai_check_enemy_quarter_hp(&mut self) -> bool {
        self.unsupported("AICheckEnemyQuarterHP");
        false
    }

    /// `RaiseStat` (`effect_commands.asm`): raise the user's stat `b`.
    pub(crate) fn raise_stat(&mut self, _b: u8) {
        self.unsupported("RaiseStat");
    }

    /// `PursuitSwitch` (`core.asm`): true (carry) when Pursuit made the enemy faint.
    pub(crate) fn pursuit_switch(&mut self) -> bool {
        self.unsupported("PursuitSwitch");
        false
    }

    /// `NewEnemyMonStatus` (`core.asm`).
    pub(crate) fn new_enemy_mon_status(&mut self) {
        self.unsupported("NewEnemyMonStatus");
    }

    /// `ResetEnemyStatLevels` (`core.asm`).
    pub(crate) fn reset_enemy_stat_levels(&mut self) {
        self.unsupported("ResetEnemyStatLevels");
    }

    /// `EnemySwitch` (`core.asm`).
    pub(crate) fn enemy_switch(&mut self) {
        self.unsupported("EnemySwitch");
    }

    /// `ResetBattleParticipants` (`core.asm`).
    pub(crate) fn reset_battle_participants(&mut self) {
        self.unsupported("ResetBattleParticipants");
    }
}
