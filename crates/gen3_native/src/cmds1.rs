//! Ported from the decomp (see each function's C name). Generated stubs: every function
//! hands the battle over until it is ported.

#![allow(unused_imports, unreachable_code, clippy::all)]

use crate::prelude::*;

impl<'e> Battle<'e> {
    /// `static void Cmd_attackcanceler(void)` (battle_script_commands.c:918)
    #[allow(unused_variables)]
    pub fn cmd_attackcanceler(&mut self) {
        self.unsupported("Cmd_attackcanceler is not ported")
    }

    /// `static void JumpIfMoveFailed(u8 adder, u16 move)` (battle_script_commands.c:1012)
    #[allow(unused_variables)]
    pub fn jump_if_move_failed(&mut self, adder: u8, move_: u16) {
        self.unsupported("JumpIfMoveFailed is not ported")
    }

    /// `static void Cmd_jumpifaffectedbyprotect(void)` (battle_script_commands.c:1030)
    #[allow(unused_variables)]
    pub fn cmd_jumpifaffectedbyprotect(&mut self) {
        self.unsupported("Cmd_jumpifaffectedbyprotect is not ported")
    }

    /// `static bool8 JumpIfMoveAffectedByProtect(u16 move)` (battle_script_commands.c:1044)
    #[allow(unused_variables)]
    pub fn jump_if_move_affected_by_protect(&mut self, move_: u16) -> bool {
        self.unsupported("JumpIfMoveAffectedByProtect is not ported")
    }

    /// `static bool8 AccuracyCalcHelper(u16 move)` (battle_script_commands.c:1057)
    #[allow(unused_variables)]
    pub fn accuracy_calc_helper(&mut self, move_: u16) -> bool {
        self.unsupported("AccuracyCalcHelper is not ported")
    }

    /// `static void Cmd_accuracycheck(void)` (battle_script_commands.c:1102)
    #[allow(unused_variables)]
    pub fn cmd_accuracycheck(&mut self) {
        self.unsupported("Cmd_accuracycheck is not ported")
    }

    /// `static void Cmd_attackstring(void)` (battle_script_commands.c:1194)
    #[allow(unused_variables)]
    pub fn cmd_attackstring(&mut self) {
        self.unsupported("Cmd_attackstring is not ported")
    }

    /// `static void Cmd_ppreduce(void)` (battle_script_commands.c:1208)
    #[allow(unused_variables)]
    pub fn cmd_ppreduce(&mut self) {
        self.unsupported("Cmd_ppreduce is not ported")
    }

    /// `static void Cmd_critcalc(void)` (battle_script_commands.c:1256)
    #[allow(unused_variables)]
    pub fn cmd_critcalc(&mut self) {
        self.unsupported("Cmd_critcalc is not ported")
    }

    /// `static void Cmd_damagecalc(void)` (battle_script_commands.c:1293)
    #[allow(unused_variables)]
    pub fn cmd_damagecalc(&mut self) {
        self.unsupported("Cmd_damagecalc is not ported")
    }

    /// `void AI_CalcDmg(u8 attacker, u8 defender)` (battle_script_commands.c:1309)
    #[allow(unused_variables)]
    pub fn ai_calc_dmg(&mut self, attacker: u8, defender: u8) {
        self.unsupported("AI_CalcDmg is not ported")
    }

    /// `static void ModulateDmgByType(u8 multiplier)` (battle_script_commands.c:1324)
    #[allow(unused_variables)]
    pub fn modulate_dmg_by_type(&mut self, multiplier: u8) {
        self.unsupported("ModulateDmgByType is not ported")
    }

    /// `static void Cmd_typecalc(void)` (battle_script_commands.c:1358)
    #[allow(unused_variables)]
    pub fn cmd_typecalc(&mut self) {
        self.unsupported("Cmd_typecalc is not ported")
    }

    /// `static void CheckWonderGuardAndLevitate(void)` (battle_script_commands.c:1429)
    #[allow(unused_variables)]
    pub fn check_wonder_guard_and_levitate(&mut self) {
        self.unsupported("CheckWonderGuardAndLevitate is not ported")
    }

    /// `static void ModulateDmgByType2(u8 multiplier, u16 move, u8 *flags)` (battle_script_commands.c:1505)
    #[allow(unused_variables)]
    pub fn modulate_dmg_by_type2(&mut self, multiplier: u8, move_: u16, flags: u32 /* u8 *flags (an address) */) {
        self.unsupported("ModulateDmgByType2 is not ported")
    }

    /// `u8 TypeCalc(u16 move, u8 attacker, u8 defender)` (battle_script_commands.c:1539)
    #[allow(unused_variables)]
    pub fn type_calc(&mut self, move_: u16, attacker: u8, defender: u8) -> u8 {
        self.unsupported("TypeCalc is not ported")
    }

    /// `u8 AI_TypeCalc(u16 move, u16 targetSpecies, u8 targetAbility)` (battle_script_commands.c:1597)
    #[allow(unused_variables)]
    pub fn ai_type_calc(&mut self, move_: u16, target_species: u16, target_ability: u8) -> u8 {
        self.unsupported("AI_TypeCalc is not ported")
    }

    /// `static inline void ApplyRandomDmgMultiplier(void)` (battle_script_commands.c:1642)
    #[allow(unused_variables)]
    pub fn apply_random_dmg_multiplier(&mut self) {
        self.unsupported("ApplyRandomDmgMultiplier is not ported")
    }

    /// `static void UNUSED Unused_ApplyRandomDmgMultiplier(void)` (battle_script_commands.c:1656)
    #[allow(unused_variables)]
    pub fn unused_apply_random_dmg_multiplier(&mut self) {
        self.unsupported("Unused_ApplyRandomDmgMultiplier is not ported")
    }

    /// `static void Cmd_adjustnormaldamage(void)` (battle_script_commands.c:1661)
    #[allow(unused_variables)]
    pub fn cmd_adjustnormaldamage(&mut self) {
        self.unsupported("Cmd_adjustnormaldamage is not ported")
    }

    /// `static void Cmd_adjustnormaldamage2(void)` (battle_script_commands.c:1704)
    #[allow(unused_variables)]
    pub fn cmd_adjustnormaldamage2(&mut self) {
        self.unsupported("Cmd_adjustnormaldamage2 is not ported")
    }

    /// `static void Cmd_attackanimation(void)` (battle_script_commands.c:1746)
    #[allow(unused_variables)]
    pub fn cmd_attackanimation(&mut self) {
        self.unsupported("Cmd_attackanimation is not ported")
    }

    /// `static void Cmd_waitanimation(void)` (battle_script_commands.c:1800)
    #[allow(unused_variables)]
    pub fn cmd_waitanimation(&mut self) {
        self.unsupported("Cmd_waitanimation is not ported")
    }

    /// `static void Cmd_healthbarupdate(void)` (battle_script_commands.c:1806)
    #[allow(unused_variables)]
    pub fn cmd_healthbarupdate(&mut self) {
        self.unsupported("Cmd_healthbarupdate is not ported")
    }

    /// `static void Cmd_datahpupdate(void)` (battle_script_commands.c:1842)
    #[allow(unused_variables)]
    pub fn cmd_datahpupdate(&mut self) {
        self.unsupported("Cmd_datahpupdate is not ported")
    }

    /// `static void Cmd_critmessage(void)` (battle_script_commands.c:1968)
    #[allow(unused_variables)]
    pub fn cmd_critmessage(&mut self) {
        self.unsupported("Cmd_critmessage is not ported")
    }

    /// `static void Cmd_effectivenesssound(void)` (battle_script_commands.c:1981)
    #[allow(unused_variables)]
    pub fn cmd_effectivenesssound(&mut self) {
        self.unsupported("Cmd_effectivenesssound is not ported")
    }

    /// `static void Cmd_resultmessage(void)` (battle_script_commands.c:2028)
    #[allow(unused_variables)]
    pub fn cmd_resultmessage(&mut self) {
        self.unsupported("Cmd_resultmessage is not ported")
    }

    /// `static void Cmd_printstring(void)` (battle_script_commands.c:2117)
    #[allow(unused_variables)]
    pub fn cmd_printstring(&mut self) {
        self.unsupported("Cmd_printstring is not ported")
    }

    /// `static void Cmd_printselectionstring(void)` (battle_script_commands.c:2128)
    #[allow(unused_variables)]
    pub fn cmd_printselectionstring(&mut self) {
        self.unsupported("Cmd_printselectionstring is not ported")
    }

    /// `static void Cmd_waitmessage(void)` (battle_script_commands.c:2139)
    #[allow(unused_variables)]
    pub fn cmd_waitmessage(&mut self) {
        self.unsupported("Cmd_waitmessage is not ported")
    }

    /// `static void Cmd_printfromtable(void)` (battle_script_commands.c:2160)
    #[allow(unused_variables)]
    pub fn cmd_printfromtable(&mut self) {
        self.unsupported("Cmd_printfromtable is not ported")
    }

    /// `static void Cmd_printselectionstringfromtable(void)` (battle_script_commands.c:2174)
    #[allow(unused_variables)]
    pub fn cmd_printselectionstringfromtable(&mut self) {
        self.unsupported("Cmd_printselectionstringfromtable is not ported")
    }

    /// `u8 GetBattlerTurnOrderNum(u8 battlerId)` (battle_script_commands.c:2190)
    #[allow(unused_variables)]
    pub fn get_battler_turn_order_num(&mut self, battler_id: u8) -> u8 {
        self.unsupported("GetBattlerTurnOrderNum is not ported")
    }

    /// `void SetMoveEffect(bool8 primary, u8 certain)` (battle_script_commands.c:2214)
    #[allow(unused_variables)]
    pub fn set_move_effect(&mut self, primary: bool, certain: u8) {
        self.unsupported("SetMoveEffect is not ported")
    }

    /// `static void Cmd_seteffectwithchance(void)` (battle_script_commands.c:2884)
    #[allow(unused_variables)]
    pub fn cmd_seteffectwithchance(&mut self) {
        self.unsupported("Cmd_seteffectwithchance is not ported")
    }

    /// `static void Cmd_seteffectprimary(void)` (battle_script_commands.c:2917)
    #[allow(unused_variables)]
    pub fn cmd_seteffectprimary(&mut self) {
        self.unsupported("Cmd_seteffectprimary is not ported")
    }

    /// `static void Cmd_seteffectsecondary(void)` (battle_script_commands.c:2922)
    #[allow(unused_variables)]
    pub fn cmd_seteffectsecondary(&mut self) {
        self.unsupported("Cmd_seteffectsecondary is not ported")
    }

    /// `static void Cmd_clearstatusfromeffect(void)` (battle_script_commands.c:2927)
    #[allow(unused_variables)]
    pub fn cmd_clearstatusfromeffect(&mut self) {
        self.unsupported("Cmd_clearstatusfromeffect is not ported")
    }

    /// `static void Cmd_tryfaintmon(void)` (battle_script_commands.c:2941)
    #[allow(unused_variables)]
    pub fn cmd_tryfaintmon(&mut self) {
        self.unsupported("Cmd_tryfaintmon is not ported")
    }

    /// `static void Cmd_dofaintanimation(void)` (battle_script_commands.c:3028)
    #[allow(unused_variables)]
    pub fn cmd_dofaintanimation(&mut self) {
        self.unsupported("Cmd_dofaintanimation is not ported")
    }

    /// `static void Cmd_cleareffectsonfaint(void)` (battle_script_commands.c:3039)
    #[allow(unused_variables)]
    pub fn cmd_cleareffectsonfaint(&mut self) {
        self.unsupported("Cmd_cleareffectsonfaint is not ported")
    }

    /// `static void Cmd_jumpifstatus(void)` (battle_script_commands.c:3057)
    #[allow(unused_variables)]
    pub fn cmd_jumpifstatus(&mut self) {
        self.unsupported("Cmd_jumpifstatus is not ported")
    }

    /// `static void Cmd_jumpifstatus2(void)` (battle_script_commands.c:3069)
    #[allow(unused_variables)]
    pub fn cmd_jumpifstatus2(&mut self) {
        self.unsupported("Cmd_jumpifstatus2 is not ported")
    }

    /// `static void Cmd_jumpifability(void)` (battle_script_commands.c:3081)
    #[allow(unused_variables)]
    pub fn cmd_jumpifability(&mut self) {
        self.unsupported("Cmd_jumpifability is not ported")
    }

    /// `static void Cmd_jumpifsideaffecting(void)` (battle_script_commands.c:3128)
    #[allow(unused_variables)]
    pub fn cmd_jumpifsideaffecting(&mut self) {
        self.unsupported("Cmd_jumpifsideaffecting is not ported")
    }

    /// `static void Cmd_jumpifstat(void)` (battle_script_commands.c:3148)
    #[allow(unused_variables)]
    pub fn cmd_jumpifstat(&mut self) {
        self.unsupported("Cmd_jumpifstat is not ported")
    }

    /// `static void Cmd_jumpifstatus3condition(void)` (battle_script_commands.c:3188)
    #[allow(unused_variables)]
    pub fn cmd_jumpifstatus3condition(&mut self) {
        self.unsupported("Cmd_jumpifstatus3condition is not ported")
    }

    /// `static void Cmd_jumpiftype(void)` (battle_script_commands.c:3213)
    #[allow(unused_variables)]
    pub fn cmd_jumpiftype(&mut self) {
        self.unsupported("Cmd_jumpiftype is not ported")
    }

    /// `static void Cmd_getexp(void)` (battle_script_commands.c:3225)
    #[allow(unused_variables)]
    pub fn cmd_getexp(&mut self) {
        self.unsupported("Cmd_getexp is not ported")
    }

    /// `static void Cmd_checkteamslost(void)` (battle_script_commands.c:3507)
    #[allow(unused_variables)]
    pub fn cmd_checkteamslost(&mut self) {
        self.unsupported("Cmd_checkteamslost is not ported")
    }

    /// `static void MoveValuesCleanUp(void)` (battle_script_commands.c:3594)
    #[allow(unused_variables)]
    pub fn move_values_clean_up(&mut self) {
        self.unsupported("MoveValuesCleanUp is not ported")
    }

}
