//! `engine/battle/ai/move.asm`: `AIChooseMove`, the enemy trainer's move choice.
//!
//! Every move starts at a score of 20 (80 when it cannot be used); each scoring layer the
//! trainer class enables (`TrainerClassAttributes`, `AIScoringPointers`) then raises or lowers
//! the scores in `wEnemyAIMoveScores` (lower is better), and one of the best moves is picked at
//! random. The layers are in `scoring.rs` (and `smart.rs`, `redundant.rs`).
//!
//! Which layers run, and the tables they read, come from the ROM: a layer is found by the name
//! of the routine its pointer points at, so a build that moves or reorders them still works, and
//! a pointer to a routine this port does not know stops the battle as unsupported.

use crate::Battle;
use crate::consts::*;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.ai`. RAM symbols are used
    /// through their `.addr`.
    AiSyms: crystal::Sym, |s| s;
    // RAM
    wPredefID, wPredefAddress, wEnemyAISwitchScore,
    // move.asm
    TrainerClassAttributes, AIScoringPointers, AIScoring, PredefPointers, SmallFarFlagActionPredef,
    CheckTypeMatchupPredef,
    // scoring.asm's tables
    AI_Smart_EffectHandlers, StatusOnlyEffects, UsefulMoves, EncoreMoves, RainDanceMoves, SunnyDayMoves,
    StallMoves, RecklessMoves, ConstantDamageEffects, ResidualMoves, RiskyEffects,
    SandstormImmuneTypes = "AI_Smart_Sandstorm.SandstormImmuneTypes",
    // redundant.asm
    AI_Redundant, AI_Redundant_Moves = "AI_Redundant.Moves",
}

impl Battle<'_> {
    /// `AIChooseMove`: score the enemy's moves and pick one into `wCurEnemyMove` and
    /// `wCurEnemyMoveNum`.
    pub(crate) fn ai_choose_move(&mut self) {
        let e = self.e;
        let r = &e.ram;
        // Wild Pokémon attack at random (elsewhere); link battles get the move from the link.
        if self.r(r.wBattleMode) == 1 {
            return;
        }
        if self.r(r.wLinkMode) != 0 {
            return;
        }
        // No use picking a move if there's no choice.
        if self.check_enemy_locked_in() {
            return;
        }

        // The default score is 20. Unusable moves are given a score of 80.
        let scores = r.wEnemyAIMoveScores;
        self.fill(scores, NUM_MOVES as u16, 20);

        // Don't pick disabled moves. (The game scans on until it finds the move; it is always
        // one of the four.)
        let disabled = self.r(r.wEnemyDisabledMove);
        if disabled != 0 {
            let Some(c) = (0..NUM_MOVES as u16).find(|&i| self.r(r.wEnemyMonMoves + i) == disabled) else {
                return self.unsupported("AIChooseMove: the disabled move is not one of the enemy's moves");
            };
            self.w(scores + c, 80);
        }

        // Don't pick moves with 0 PP.
        for i in 0..NUM_MOVES as u16 {
            if self.r(r.wEnemyMonPP + i) & PP_MASK == 0 {
                self.w(scores + i, 80);
            }
        }

        // .ApplyLayers: the trainer class's AI flags (all classes use the first's in the
        // Battle Tower).
        let attrs = e.ai.TrainerClassAttributes;
        let mut flags = attrs.addr + TRNATTR_AI_MOVE_WEIGHTS as u16;
        if self.r(r.wInBattleTowerBattle) & 1 == 0 {
            let a = self.r(r.wTrainerClass).wrapping_sub(1);
            flags = flags.wrapping_add(a as u16 * 7); // Trainer2AI - Trainer1AI
        }
        for c in 0..16u8 {
            // predef SmallFarFlagAction (CHECK_FLAG c in BANK(TrainerClassAttributes):hl).
            self.predef_enter(e.ai.SmallFarFlagActionPredef, flags);
            let set = self.rom(attrs.bank, flags.wrapping_add((c >> 3) as u16)) & (1 << (c & 7)) != 0;
            self.predef_exit(flags);
            if !set {
                continue;
            }
            let ptrs = e.ai.AIScoringPointers;
            let ptr = e.rom_word(ptrs.bank, ptrs.addr + 2 * c as u16);
            let name = e.syms.name_at(e.ai.AIScoring.bank, ptr).unwrap_or("?");
            match name {
                "AI_Basic" | "AIScoring" => self.ai_basic(),
                "AI_Setup" => self.ai_setup(),
                "AI_Types" => self.ai_types(),
                "AI_Offensive" => self.ai_offensive(),
                "AI_Smart" => self.ai_smart(),
                "AI_Opportunist" => self.ai_opportunist(),
                "AI_Aggressive" => self.ai_aggressive(),
                "AI_Cautious" => self.ai_cautious(),
                "AI_Status" => self.ai_status(),
                "AI_Risky" => self.ai_risky(),
                "AI_None" => {}
                other => return self.unsupported(format!("AI scoring layer {other}")),
            }
            if self.halted() {
                return;
            }
        }

        // .DecrementScores: decrement the scores of all moves one by one until one reaches 0
        // (starting over at the first move, and at an empty slot).
        let moves = r.wEnemyMonMoves;
        if self.r(moves) == 0 {
            // The game loops forever here.
            return self.unsupported("AIChooseMove: the enemy has no moves");
        }
        let hit = 'pass: loop {
            for i in 0..NUM_MOVES as u16 {
                if self.r(moves + i) == 0 {
                    continue 'pass;
                }
                let v = self.r(scores + i).wrapping_sub(1);
                self.w(scores + i, v);
                if v == 0 {
                    break 'pass i;
                }
            }
        };

        // .PickLowestScoreMoves: the moves up to the one that reached 0 were decremented once
        // more than the rest; undo that, so the best scores are now 1.
        for i in 0..=hit {
            let v = self.r(scores + i).wrapping_add(1);
            self.w(scores + i, v);
        }
        // Keep the move id of each move scored 1, 0 for the rest (and for blank moves).
        for i in 0..NUM_MOVES as u16 {
            let m = self.r(moves + i);
            if m == 0 {
                self.w(scores + i, 0);
            }
            let keep = self.r(scores + i) == 1;
            self.w(scores + i, if keep { m } else { 0 });
        }

        // .ChooseMove: one of them at random.
        let c = loop {
            let c = self.random("AIChooseMove.ChooseMove") & 3; // maskbits NUM_MOVES
            if self.r(scores + c as u16) != 0 {
                break c;
            }
        };
        let m = self.r(scores + c as u16);
        self.w(r.wCurEnemyMove, m);
        self.w(r.wCurEnemyMoveNum, c);
    }

    /// The bookkeeping `Predef` (and `GetPredefPointer`) leave before calling predef `entry`
    /// (its `*Predef` label in `PredefPointers`) with `hl`: `wPredefID`, `wPredefHL` and
    /// `wPredefAddress`.
    pub(crate) fn predef_enter(&mut self, entry: crystal::Sym, hl: u16) {
        let e = self.e;
        let id = ((entry.addr - e.ai.PredefPointers.addr) / 3) as u8;
        self.w(e.ai.wPredefID.addr, id);
        self.w16(e.ram.wPredefHL, hl);
        // `dab`: the address (low byte first), then the bank.
        let lo = self.rom(entry.bank, entry.addr);
        let hi = self.rom(entry.bank, entry.addr + 1);
        let at = e.ai.wPredefAddress.addr;
        self.w(at + 1, lo);
        self.w(at, hi);
    }

    /// `Predef.Return`: the predef's `hl` back in `wPredefHL`.
    pub(crate) fn predef_exit(&mut self, hl: u16) {
        let a = self.e.ram.wPredefHL;
        self.w16(a, hl);
    }
}
