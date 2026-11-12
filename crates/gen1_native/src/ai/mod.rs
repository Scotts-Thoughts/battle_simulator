//! `engine/battle/trainer_ai.asm`: the trainer AI's move choice (`AIEnemyTrainerChooseMoves`
//! with its layers) and its item use and switching (`TrainerAI` and the class routines).
//!
//! The class routines (`BrockAI`, `KogaAI`, ...) are a few instructions each: compare the roll,
//! check the HP, use an item or switch. They differ between Red/Blue and Yellow (Koga's odds,
//! Blaine's HP check, Sabrina's item), so instead of a copy of each they are read from the ROM and
//! interpreted ([`Battle::run_class_ai`]); an instruction outside that small set hands over. The
//! item routines' items and amounts are read from their code too.

use crate::Battle;
use crate::consts::*;
use crate::faint::{MON_HP, MON_STATUS};
use crystal::Sym;

syms! {
    /// The symbols the AI uses.
    AiSyms: crystal::Sym, |s| s;
    TrainerAI, TrainerClassMoveChoiceModifications, TrainerAIPointers, AICheckIfHPBelowFraction,
    AIIncreaseStat, AIUsePotion, AIUseSuperPotion, AIUseHyperPotion, AIUseFullRestore, AIUseFullHeal,
    AIUseXAttack, AIUseXDefend, AIUseXSpeed, AIUseXSpecial, AIUseGuardSpec, AISwitchIfEnoughMons,
    wAIItem, wEnemyMon1HP, wEnemyMon1Status,
}

/// What a class routine jumps to.
#[derive(Copy, Clone, Debug)]
enum Action {
    Switch,
    /// A Potion-like item: (item, HP).
    Heal(u8, u8),
    FullRestore,
    FullHeal,
    /// An X item: (item, the stat-up effect).
    XStat(u8, u8),
    GuardSpec,
}

impl Battle<'_> {
    /// `AIEnemyTrainerChooseMoves`: the address of the list of moves the enemy picks among
    /// (`hl`): `wBuffer` with every move but the best-scored ones zeroed, or `wEnemyMonMoves`
    /// for a class with no layers.
    pub(crate) fn ai_enemy_trainer_choose_moves(&mut self) -> u16 {
        let r = &self.e.ram;
        let buf = r.wBuffer;
        for k in 0..4 {
            self.w(buf + k, 0x0a);
        }
        let d = (self.r(r.wEnemyDisabledMove) >> 4) & 0xf;
        if d != 0 {
            self.w(buf + d as u16 - 1, 0x50);
        }
        // .loopTrainerClasses: each class's list of layers ends in 0.
        let t = self.e.ai_syms.TrainerClassMoveChoiceModifications;
        let mut class = self.r(r.wTrainerClass);
        let mut i = 0u16;
        loop {
            class = class.wrapping_sub(1);
            if class == 0 {
                break;
            }
            while self.e.rom_at(t, i) != 0 {
                i += 1;
            }
            i += 1;
        }
        if self.e.rom_at(t, i) == 0 {
            return r.wEnemyMonMoves;
        }
        loop {
            let layer = self.e.rom_at(t, i);
            i += 1;
            match layer {
                0 => break,
                1 => self.ai_layer1(),
                2 => self.ai_layer2(),
                3 => self.ai_layer3(),
                4 => {}
                n => {
                    self.unsupported(format!("AI move choice layer {n}"));
                    return r.wEnemyMonMoves;
                }
            }
            if self.halted() {
                return r.wEnemyMonMoves;
            }
        }
        // .loopFindMinimumEntries: decrement every move's score in turn until one reaches 0.
        let mm = r.wEnemyMonMoves;
        let mut guard = 0u32;
        let zero = 'outer: loop {
            guard += 1;
            if guard > 100_000 {
                self.unsupported("AIEnemyTrainerChooseMoves never finds a minimum (the game hangs)");
                return mm;
            }
            for k in 0..4u16 {
                if self.r(mm + k) == 0 {
                    continue 'outer;
                }
                let v = self.r(buf + k).wrapping_sub(1);
                self.w(buf + k, v);
                if v == 0 {
                    break 'outer k;
                }
            }
        };
        // .loopUndoPartialIteration: the slots of the last pass, from the one that hit 0 back.
        for k in (0..=zero).rev() {
            let v = self.r(buf + k).wrapping_add(1);
            self.w(buf + k, v);
        }
        // .filterMinimalEntries
        for k in 0..4u16 {
            let mv = self.r(mm + k);
            if mv == 0 {
                self.w(buf + k, 0);
            }
            let v = if self.r(buf + k).wrapping_sub(1) == 0 { mv } else { 0 };
            self.w(buf + k, v);
        }
        buf
    }

    /// `ReadMove`: a move's data into the enemy's move struct.
    fn ai_read_move(&mut self, mv: u8) {
        let to = self.e.ram.wEnemyMoveNum;
        self.load_move(mv, to);
    }

    /// `AIMoveChoiceModification1`: with the player statused, discourage status-only moves.
    fn ai_layer1(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wBattleMonStatus) == 0 {
            return;
        }
        for k in 0..4u16 {
            let mv = self.r(r.wEnemyMonMoves + k);
            if mv == 0 {
                return;
            }
            self.ai_read_move(mv);
            if self.r(r.wEnemyMovePower) != 0 {
                continue;
            }
            let e = self.r(r.wEnemyMoveEffect);
            if [EFFECT_01, SLEEP_EFFECT, POISON_EFFECT, PARALYZE_EFFECT].contains(&e) {
                let v = self.r(r.wBuffer + k).wrapping_add(5);
                self.w(r.wBuffer + k, v);
            }
        }
    }

    /// `AIMoveChoiceModification2`: on the enemy's first turn out, encourage stat moves (and
    /// the effects between them).
    fn ai_layer2(&mut self) {
        let r = &self.e.ram;
        if self.r(r.wAILayer2Encouragement) != 1 {
            return;
        }
        for k in 0..4u16 {
            let mv = self.r(r.wEnemyMonMoves + k);
            if mv == 0 {
                return;
            }
            self.ai_read_move(mv);
            let e = self.r(r.wEnemyMoveEffect);
            if (ATTACK_UP1_EFFECT..BIDE_EFFECT).contains(&e) || (ATTACK_UP2_EFFECT..POISON_EFFECT).contains(&e) {
                let v = self.r(r.wBuffer + k).wrapping_sub(1);
                self.w(r.wBuffer + k, v);
            }
        }
    }

    /// `AIMoveChoiceModification3`: encourage super effective moves; discourage not very
    /// effective ones when the enemy has something better.
    fn ai_layer3(&mut self) {
        let r = &self.e.ram;
        for k in 0..4u16 {
            let mv = self.r(r.wEnemyMonMoves + k);
            if mv == 0 {
                return;
            }
            self.ai_read_move(mv);
            self.ai_get_type_effectiveness();
            if self.halted() {
                return;
            }
            let te = self.r(r.wTypeEffectiveness);
            if te == 0x10 {
                continue;
            }
            if te > 0x10 {
                let v = self.r(r.wBuffer + k).wrapping_sub(1);
                self.w(r.wBuffer + k, v);
                continue;
            }
            // .notEffectiveMove
            let d = self.r(r.wEnemyMoveType);
            let mut better = false;
            for j in 0..4u16 {
                let m = self.r(r.wEnemyMonMoves + j);
                if m == 0 {
                    break;
                }
                self.ai_read_move(m);
                let e = self.r(r.wEnemyMoveEffect);
                if e == SUPER_FANG_EFFECT || e == SPECIAL_DAMAGE_EFFECT || e == FLY_EFFECT {
                    better = true;
                    break;
                }
                if self.r(r.wEnemyMoveType) == d {
                    continue;
                }
                if self.r(r.wEnemyMovePower) != 0 {
                    better = true;
                    break;
                }
            }
            if better {
                let v = self.r(r.wBuffer + k).wrapping_add(1);
                self.w(r.wBuffer + k, v);
            }
        }
    }

    /// `TrainerAI`: true (carry) when the AI used the enemy's turn on an item or a switch.
    pub(crate) fn trainer_ai(&mut self) -> bool {
        let r = &self.e.ram;
        if self.r(r.wIsInBattle) == 1 || self.r(r.wLinkState) == LINK_STATE_BATTLING {
            return false;
        }
        if self.yellow_locked_check()
            && (self.r(r.wEnemyBattleStatus1) & (1 << CHARGING_UP | 1 << THRASHING_ABOUT | 1 << STORING_ENERGY) != 0
                || self.bit(r.wEnemyBattleStatus2, USING_RAGE))
        {
            return false;
        }
        let p = self.e.ai_syms.TrainerAIPointers;
        let at = (self.r(r.wTrainerClass).wrapping_sub(1) as u16) * 3;
        let count = self.r(r.wAICount);
        if count == 0 {
            return false;
        }
        if count == 0xff {
            let c = self.e.rom_at(p, at);
            self.w(r.wAICount, c);
        }
        let routine = Sym { bank: p.bank, addr: self.e.rom_at(p, at + 1) as u16 | (self.e.rom_at(p, at + 2) as u16) << 8 };
        let a = self.random("TrainerAI.getpointer");
        self.run_class_ai(routine, a)
    }

    /// Yellow's `TrainerAI` returns before the roll while the enemy is locked into a move: the
    /// routine reads `wEnemyBattleStatus1` (Red/Blue's does not).
    fn yellow_locked_check(&self) -> bool {
        let s = self.e.ai_syms.TrainerAI;
        let [lo, hi] = self.e.ram.wEnemyBattleStatus1.to_le_bytes();
        (0..0x30u16).any(|i| self.e.rom_at(s, i) == 0xfa && self.e.rom_at(s, i + 1) == lo && self.e.rom_at(s, i + 2) == hi)
    }

    /// Interpret a class routine (`BrockAI`, ...) from the ROM with the roll in `a`.
    fn run_class_ai(&mut self, routine: Sym, mut a: u8) -> bool {
        let name = self.e.syms.name_at(routine.bank, routine.addr).unwrap_or("?").to_string();
        let (mut carry, mut zero) = (false, false);
        let mut pc = 0u16;
        for _ in 0..32 {
            let op = self.e.rom_at(routine, pc);
            let n = self.e.rom_at(routine, pc + 1);
            let target = || Sym { bank: routine.bank, addr: n as u16 | (self.e.rom_at(routine, pc + 2) as u16) << 8 };
            match op {
                // cp n
                0xfe => {
                    carry = a < n;
                    zero = a == n;
                    pc += 2;
                }
                // ld a, n
                0x3e => {
                    a = n;
                    pc += 2;
                }
                // and a
                0xa7 => {
                    carry = false;
                    zero = a == 0;
                    pc += 1;
                }
                // ld a, [nn]
                0xfa => {
                    let t = target();
                    a = self.r(t.addr);
                    pc += 3;
                }
                0xd0 | 0xc8 | 0xc9 => {
                    let ret = match op {
                        0xd0 => !carry,
                        0xc8 => zero,
                        _ => true,
                    };
                    if ret {
                        return carry;
                    }
                    pc += 1;
                }
                // call AICheckIfHPBelowFraction
                0xcd => {
                    let t = target();
                    if t.addr != self.e.ai_syms.AICheckIfHPBelowFraction.addr {
                        break;
                    }
                    carry = self.ai_hp_below_fraction(a);
                    zero = false;
                    pc += 3;
                }
                // jp c, nn / jp nn
                0xda | 0xc3 => {
                    let t = target();
                    if op == 0xda && !carry {
                        pc += 3;
                        continue;
                    }
                    return match self.ai_action(t) {
                        Some(act) => self.ai_do(act),
                        None => {
                            self.unsupported(format!("{name} jumps to an AI routine not ported"));
                            false
                        }
                    };
                }
                _ => break,
            }
        }
        self.unsupported(format!("{name}: an instruction the AI interpreter does not know"));
        false
    }

    /// Which item routine `t` is, with its item and amount read from its code.
    fn ai_action(&self, t: Sym) -> Option<Action> {
        let s = &self.e.ai_syms;
        let at = |i: u16| self.e.rom_at(t, i);
        let heal = || (at(0) == 0x3e && at(2) == 0x06).then(|| Action::Heal(at(1), at(3)));
        // AIUseX*: `ld b, effect / ld a, item`.
        let x = || (at(0) == 0x06 && at(2) == 0x3e).then(|| Action::XStat(at(3), at(1)));
        if t.addr == s.AISwitchIfEnoughMons.addr {
            Some(Action::Switch)
        } else if [s.AIUsePotion.addr, s.AIUseSuperPotion.addr, s.AIUseHyperPotion.addr].contains(&t.addr) {
            heal()
        } else if t.addr == s.AIUseFullRestore.addr {
            Some(Action::FullRestore)
        } else if t.addr == s.AIUseFullHeal.addr {
            Some(Action::FullHeal)
        } else if [s.AIUseXAttack.addr, s.AIUseXDefend.addr, s.AIUseXSpeed.addr, s.AIUseXSpecial.addr].contains(&t.addr) {
            x()
        } else if t.addr == s.AIUseGuardSpec.addr {
            Some(Action::GuardSpec)
        } else {
            None
        }
    }

    /// `AICheckIfHPBelowFraction`: carry when the enemy's HP is below max HP / `a`.
    fn ai_hp_below_fraction(&mut self, a: u8) -> bool {
        let r = &self.e.ram;
        if a == 0 {
            self.unsupported("a division by zero (the game hangs)");
            return false;
        }
        let max = self.r16(r.wEnemyMonMaxHP);
        let q = max / a as u16;
        self.set_product(q as u32);
        self.r16(r.wEnemyMonHP) < q
    }

    /// Carry out an item or a switch; true (carry) when the turn was used.
    fn ai_do(&mut self, act: Action) -> bool {
        let r = &self.e.ram;
        let s = &self.e.ai_syms;
        match act {
            Action::Switch => return self.ai_switch_if_enough_mons(),
            Action::Heal(item, amount) => {
                self.w(s.wAIItem.addr, item);
                let old = self.r16(r.wEnemyMonHP);
                let max = self.r16(r.wEnemyMonMaxHP);
                let new = old.wrapping_add(amount as u16);
                self.w16(r.wEnemyMonHP, if new > max { max } else { new });
                self.ai_print_item_use();
                self.note_hp(false, old);
            }
            Action::FullRestore => {
                self.ai_cure_status();
                self.w(s.wAIItem.addr, self.ai_item_id(s.AIUseFullRestore));
                let old = self.r16(r.wEnemyMonHP);
                let max = self.r16(r.wEnemyMonMaxHP);
                self.w16(r.wEnemyMonHP, max);
                self.ai_print_item_use();
                self.note_hp(false, old);
            }
            Action::FullHeal => {
                self.ai_cure_status();
                self.w(s.wAIItem.addr, self.ai_item_id(s.AIUseFullHeal));
                self.ai_print_item_use();
            }
            Action::GuardSpec => {
                self.set(r.wEnemyBattleStatus2, PROTECTED_BY_MIST);
                self.w(s.wAIItem.addr, self.ai_item_id(s.AIUseGuardSpec));
                self.ai_print_item_use();
                self.note_status_change();
            }
            Action::XStat(item, effect) => {
                self.w(s.wAIItem.addr, item);
                self.ai_print_item_use();
                let (num, eff) = (self.r(r.wEnemyMoveNum), self.r(r.wEnemyMoveEffect));
                let anim = self.ai_xstat_anim();
                self.w(r.wEnemyMoveNum, anim);
                self.w(r.wEnemyMoveEffect, effect);
                self.stat_modifier_up_effect();
                self.w(r.wEnemyMoveNum, num);
                self.w(r.wEnemyMoveEffect, eff);
            }
        }
        // DecrementAICount
        let c = self.r(r.wAICount).wrapping_sub(1);
        self.w(r.wAICount, c);
        true
    }

    /// The item an item routine loads (`ld a, ITEM`), the first such instruction in it (after
    /// any call).
    fn ai_item_id(&self, t: Sym) -> u8 {
        let mut i = 0u16;
        while i < 16 {
            match self.e.rom_at(t, i) {
                0x3e => return self.e.rom_at(t, i + 1),
                0xcd | 0x21 | 0x11 | 0x01 => i += 3,
                0xcb => i += 2,
                _ => i += 1,
            }
        }
        0
    }

    /// `AIIncreaseStat`'s `ld a, XSTATITEM_DUPLICATE_ANIM / ld [hli], a`.
    fn ai_xstat_anim(&self) -> u8 {
        let t = self.e.ai_syms.AIIncreaseStat;
        (0..24u16).find(|&i| self.e.rom_at(t, i) == 0x3e && self.e.rom_at(t, i + 2) == 0x22).map_or(0, |i| self.e.rom_at(t, i + 1))
    }

    /// `AIPrintItemUse_`: `GetItemName` leaves the item in `wNamedObjectIndex`.
    fn ai_print_item_use(&mut self) {
        let v = self.r(self.e.ai_syms.wAIItem.addr);
        self.w(self.e.ram.wNamedObjectIndex, v);
    }

    /// `AICureStatus`.
    fn ai_cure_status(&mut self) {
        let r = &self.e.ram;
        let at = self.e.ai_syms.wEnemyMon1Status.addr + self.r(r.wEnemyMonPartyPos) as u16 * PARTYMON_STRUCT_LENGTH;
        self.w(at, 0);
        self.w(r.wEnemyMonStatus, 0);
        self.res(r.wEnemyBattleStatus3, BADLY_POISONED);
        self.note_status_change();
    }

    /// `AISwitchIfEnoughMons`: switch if two or more of the party (by the party structs' HP)
    /// can fight.
    fn ai_switch_if_enough_mons(&mut self) -> bool {
        let r = &self.e.ram;
        let n = self.r(r.wEnemyPartyCount);
        let hp1 = self.e.ai_syms.wEnemyMon1HP.addr;
        let mut d = 0u8;
        let mut c = n;
        let mut k = 0u16;
        loop {
            if self.r16(hp1 + k * PARTYMON_STRUCT_LENGTH) != 0 {
                d = d.wrapping_add(1);
            }
            k += 1;
            c = c.wrapping_sub(1);
            if c == 0 {
                break;
            }
        }
        if d < 2 {
            return false;
        }
        // SwitchEnemyMon
        let pos = self.r(r.wEnemyMonPartyPos) as u16;
        let to = self.e.ram.wEnemyMon1 + MON_HP + pos * PARTYMON_STRUCT_LENGTH;
        debug_assert_eq!(MON_STATUS + 1 - MON_HP, 4);
        self.copy(r.wEnemyMonHP, to, MON_STATUS + 1 - MON_HP);
        self.w(r.wFirstMonsNotOutYet, 1);
        self.enemy_send_out();
        self.w(r.wFirstMonsNotOutYet, 0);
        !self.halted()
    }
}
