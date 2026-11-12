//! `engine/battle/effects.asm` and `engine/battle/move_effects/*.asm`: the move effects.
//!
//! `JumpMoveEffect` calls the routine `MoveEffectPointerTable` gives for the effect of the move of
//! the side whose turn it is. The table is read from the ROM and each routine is matched to its
//! port by name ([`handler_for`]), so a build that points an effect elsewhere (stp Yellow's
//! `ALWAYS_SP_DOWN2_EFFECT`) gets the right routine, and an effect with no port is handed over.

mod effects;
mod move_effects;
mod stats;

use crate::{Battle, Engine};

/// A ported effect routine.
pub(crate) type Handler = fn(&mut Battle);

syms! {
    /// The symbols the effects use.
    EffectSyms: crystal::Sym, |s| s;
    MoveEffectPointerTable,
    // RAM (the address is `.addr`).
    wPlayerMonMinimized, wEnemyMonMinimized, wChargeMoveNum, wTransformedEnemyMonOriginalDVs,
    wPayDayMoney = "wPayDayMoney" | "wcd6d",
    wEnemyMon1Status, wPartyMon1Status, wChangeMonPicPlayerTurnSpecies, wChangeMonPicEnemyTurnSpecies,
    wBattleMonSpecies2, wSpriteFlipped,
}

/// The port of the effect routine named `name` (a global label in the ROM's `.sym`).
fn handler_for(name: &str) -> Option<Handler> {
    let h: Handler = match name {
        "SleepEffect" => |b| b.sleep_effect(),
        "PoisonEffect" => |b| b.poison_effect(),
        "DrainHPEffect" => |b| b.drain_hp_effect(),
        "ExplodeEffect" => |b| b.explode_effect(),
        "FreezeBurnParalyzeEffect" => |b| b.freeze_burn_paralyze_effect(),
        "StatModifierUpEffect" => |b| b.stat_modifier_up_effect(),
        "StatModifierDownEffect" => |b| b.stat_modifier_down_effect(),
        "BideEffect" => |b| b.bide_effect(),
        "ThrashPetalDanceEffect" => |b| b.thrash_petal_dance_effect(),
        "SwitchAndTeleportEffect" => |b| b.switch_and_teleport_effect(),
        "TwoToFiveAttacksEffect" => |b| b.two_to_five_attacks_effect(),
        "FlinchSideEffect" => |b| b.flinch_side_effect(),
        "OneHitKOEffect" => |b| b.one_hit_ko_effect(),
        "ChargeEffect" => |b| b.charge_effect(),
        "TrappingEffect" => |b| b.trapping_effect(),
        "MistEffect" => |b| b.mist_effect(),
        "FocusEnergyEffect" => |b| b.focus_energy_effect(),
        "RecoilEffect" => |b| b.recoil_effect(),
        "ConfusionSideEffect" => |b| b.confusion_side_effect(),
        "ConfusionEffect" => |b| b.confusion_effect(),
        "ParalyzeEffect" => |b| b.paralyze_effect(),
        "SubstituteEffect" => |b| b.substitute_effect(),
        "HyperBeamEffect" => |b| b.hyper_beam_effect(),
        "RageEffect" => |b| b.rage_effect(),
        "MimicEffect" => |b| b.mimic_effect(),
        "LeechSeedEffect" => |b| b.leech_seed_effect(),
        "SplashEffect" => |b| b.splash_effect(),
        "DisableEffect" => |b| b.disable_effect(),
        "PayDayEffect" => |b| b.pay_day_effect(),
        "ConversionEffect" => |b| b.conversion_effect(),
        "HazeEffect" => |b| b.haze_effect(),
        "HealEffect" => |b| b.heal_effect(),
        "TransformEffect" => |b| b.transform_effect(),
        "ReflectLightScreenEffect" => |b| b.reflect_light_screen_effect(),
        _ => return None,
    };
    Some(h)
}

impl Engine {
    /// Read `MoveEffectPointerTable` (one pointer per effect, from effect 1) and match each
    /// routine to its port by name.
    pub(crate) fn build_effect_table(&mut self) {
        let t = self.effects_syms.MoveEffectPointerTable;
        // NUM_MOVE_EFFECTS is $56 in every build here.
        let n = 0x56u16;
        let mut handlers = vec![None];
        let mut names = vec![String::new()];
        for i in 0..n {
            let p = self.rom_word(t.bank, t.addr + i * 2);
            let name = if p == 0 { String::new() } else { self.syms.name_at(t.bank, p).unwrap_or("?").to_string() };
            // The pointer must be the routine's own address, not inside it.
            let exact = self.syms.get(&name).is_some_and(|s| s.addr == p);
            handlers.push(if exact { handler_for(&name) } else { None });
            names.push(if p == 0 { "NULL".into() } else { name });
        }
        self.effect_handlers = handlers;
        self.effect_names = names;
    }
}

impl Battle<'_> {
    /// `JumpMoveEffect`: run the effect of the current side's move; returns the game's `b` (1).
    pub(crate) fn jump_move_effect(&mut self) -> u8 {
        let r = &self.e.ram;
        let effect = if self.player_turn() { self.r(r.wPlayerMoveEffect) } else { self.r(r.wEnemyMoveEffect) };
        match self.e.effect_handlers.get(effect as usize).copied().flatten() {
            Some(h) => h(self),
            None => {
                let name = self.e.effect_names.get(effect as usize).cloned().unwrap_or_else(|| "beyond the table".into());
                self.unsupported(format!("move effect {effect:#04x} ({name})"));
            }
        }
        1
    }
}
