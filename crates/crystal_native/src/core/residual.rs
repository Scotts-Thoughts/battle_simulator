//! `core.asm`: residual damage and what happens between turns (`ResidualDamage` through
//! `HandleWeather`, the HP helpers), held items that act between turns, and Spikes.
//!
//! Not ported yet: each entry point stops the battle as unsupported.

use crate::Battle;

syms! {
    /// The symbols this file uses beyond [`crate::Ram`] and [`crate::RomSyms`] (add them here:
    /// `Name` or `field = "Name.local"`), at `self.e.residual`. RAM symbols are used
    /// through their `.addr`.
    ResidualSyms: crystal::Sym, |s| s;
}


impl Battle<'_> {
    /// `ResidualDamage`: poison, burn, Leech Seed, Nightmare, Curse on the user. True (z) when
    /// the user fainted.
    pub(crate) fn residual_damage(&mut self) -> bool {
        self.unsupported("ResidualDamage");
        false
    }

    /// `HandleFutureSight`.
    pub(crate) fn handle_future_sight(&mut self) {
        self.unsupported("HandleFutureSight");
    }

    /// `HandleWeather`.
    pub(crate) fn handle_weather(&mut self) {
        self.unsupported("HandleWeather");
    }

    /// `HandleWrap`.
    pub(crate) fn handle_wrap(&mut self) {
        self.unsupported("HandleWrap");
    }

    /// `HandlePerishSong`.
    pub(crate) fn handle_perish_song(&mut self) {
        self.unsupported("HandlePerishSong");
    }

    /// `HandleLeftovers`.
    pub(crate) fn handle_leftovers(&mut self) {
        self.unsupported("HandleLeftovers");
    }

    /// `HandleMysteryberry`.
    pub(crate) fn handle_mysteryberry(&mut self) {
        self.unsupported("HandleMysteryberry");
    }

    /// `HandleDefrost`.
    pub(crate) fn handle_defrost(&mut self) {
        self.unsupported("HandleDefrost");
    }

    /// `HandleSafeguard`.
    pub(crate) fn handle_safeguard(&mut self) {
        self.unsupported("HandleSafeguard");
    }

    /// `HandleScreens`.
    pub(crate) fn handle_screens(&mut self) {
        self.unsupported("HandleScreens");
    }

    /// `HandleStatBoostingHeldItems`.
    pub(crate) fn handle_stat_boosting_held_items(&mut self) {
        self.unsupported("HandleStatBoostingHeldItems");
    }

    /// `HandleHealingItems`.
    pub(crate) fn handle_healing_items(&mut self) {
        self.unsupported("HandleHealingItems");
    }
}
