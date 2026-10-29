//! `engine/battle/ai/redundant.asm`: `AI_Redundant`, whether a move effect would fail because
//! it is already in place.
//!
//! The effects come from the ROM's `AI_Redundant.Moves` (`dbw effect, check`); each check is
//! found by the name of its local label.

use crate::Battle;
use crate::consts::*;

impl Battle<'_> {
    /// `AI_Redundant`: true (nz) when move effect `c` is a bad choice because it's already been
    /// used (or would do nothing).
    pub(crate) fn ai_redundant(&mut self, c: u8) -> bool {
        let e = self.e;
        let r = &e.ram;
        let table = e.ai.AI_Redundant_Moves;
        let mut p = table.addr;
        let ptr = loop {
            let b = self.rom(table.bank, p);
            if b == 0xff {
                return false; // .NotRedundant
            }
            if b == c {
                break e.rom_word(table.bank, p + 1);
            }
            p += 3;
        };
        let name = e.syms.name_at(e.ai.AI_Redundant.bank, ptr).unwrap_or("?");
        let check = name.strip_prefix("AI_Redundant.").unwrap_or(name);
        match check {
            "LightScreen" => self.bit(r.wEnemyScreens, SCREENS_LIGHT_SCREEN),
            "Mist" => self.bit(r.wEnemySubStatus4, SUBSTATUS_MIST),
            "FocusEnergy" => self.bit(r.wEnemySubStatus4, SUBSTATUS_FOCUS_ENERGY),
            "Confuse" => self.bit(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED) || self.bit(r.wPlayerScreens, SCREENS_SAFEGUARD),
            "Transform" => self.bit(r.wEnemySubStatus5, SUBSTATUS_TRANSFORMED),
            "Reflect" => self.bit(r.wEnemyScreens, SCREENS_REFLECT),
            "Substitute" => self.bit(r.wEnemySubStatus4, SUBSTATUS_SUBSTITUTE),
            "LeechSeed" => self.bit(r.wPlayerSubStatus4, SUBSTATUS_LEECH_SEED),
            "Disable" => self.r(r.wPlayerDisableCount) != 0,
            "Encore" => self.bit(r.wPlayerSubStatus5, SUBSTATUS_ENCORED),
            "Snore" | "SleepTalk" => self.r(r.wEnemyMonStatus) & SLP_MASK == 0,
            "MeanLook" => self.bit(r.wEnemySubStatus5, SUBSTATUS_CANT_RUN),
            "Nightmare" => self.r(r.wBattleMonStatus) == 0 || self.bit(r.wPlayerSubStatus1, SUBSTATUS_NIGHTMARE),
            "Spikes" => self.bit(r.wPlayerScreens, SCREENS_SPIKES),
            "Foresight" => self.bit(r.wPlayerSubStatus1, SUBSTATUS_IDENTIFIED),
            "PerishSong" => self.bit(r.wPlayerSubStatus1, SUBSTATUS_PERISH),
            "Sandstorm" => self.r(r.wBattleWeather) == WEATHER_SANDSTORM,
            "Attract" => {
                let same = self.check_opposite_gender();
                if self.halted() {
                    return false;
                }
                same || self.bit(r.wPlayerSubStatus1, SUBSTATUS_IN_LOVE)
            }
            "Safeguard" => self.bit(r.wEnemyScreens, SCREENS_SAFEGUARD),
            "RainDance" => self.r(r.wBattleWeather) == WEATHER_RAIN,
            "SunnyDay" => self.r(r.wBattleWeather) == WEATHER_SUN,
            "DreamEater" => self.r(r.wBattleMonStatus) & SLP_MASK == 0,
            "Swagger" => self.bit(r.wPlayerSubStatus3, SUBSTATUS_CONFUSED),
            // The game's bug: bit 5 of wEnemyScreens is never set (Future Sight is never
            // seen as redundant).
            "FutureSight" => self.bit(r.wEnemyScreens, 5),
            "Heal" | "MorningSun" | "Synthesis" | "Moonlight" => self.ai_check_enemy_max_hp(),
            "Teleport" | "Redundant" => true,
            "NotRedundant" => false,
            _ => {
                self.unsupported(format!("AI_Redundant check {name}"));
                false
            }
        }
    }
}

// --- stubs of routines owned by other modules (removed at merge) ---

impl Battle<'_> {
    /// `CheckOppositeGender` (`move_effects/attract.asm`): true (carry) when the two Pokémon
    /// out are of the same gender or one is genderless.
    pub(crate) fn check_opposite_gender(&mut self) -> bool {
        self.unsupported("CheckOppositeGender");
        false
    }
}
