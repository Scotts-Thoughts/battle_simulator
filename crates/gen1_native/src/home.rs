//! Home-bank helpers: memory access, whose turn it is, the math routines, `GetMonHeader`.

use crate::Battle;
use crate::consts::*;

impl Battle<'_> {
    // --- memory -----------------------------------------------------------------------------

    #[inline]
    pub(crate) fn r(&self, a: u16) -> u8 {
        self.m[a as usize]
    }

    #[inline]
    pub(crate) fn w(&mut self, a: u16, v: u8) {
        self.m[a as usize] = v;
    }

    /// Big-endian word (HP, stats, damage).
    #[inline]
    pub(crate) fn r16(&self, a: u16) -> u16 {
        u16::from_be_bytes([self.r(a), self.r(a.wrapping_add(1))])
    }

    #[inline]
    pub(crate) fn w16(&mut self, a: u16, v: u16) {
        let [hi, lo] = v.to_be_bytes();
        self.w(a, hi);
        self.w(a.wrapping_add(1), lo);
    }

    #[inline]
    pub(crate) fn bit(&self, a: u16, n: u8) -> bool {
        self.r(a) & (1 << n) != 0
    }

    #[inline]
    pub(crate) fn set(&mut self, a: u16, n: u8) {
        self.m[a as usize] |= 1 << n;
    }

    #[inline]
    pub(crate) fn res(&mut self, a: u16, n: u8) {
        self.m[a as usize] &= !(1 << n);
    }

    pub(crate) fn copy(&mut self, from: u16, to: u16, len: u16) {
        for i in 0..len {
            let v = self.r(from.wrapping_add(i));
            self.w(to.wrapping_add(i), v);
        }
    }

    pub(crate) fn fill(&mut self, at: u16, len: u16, v: u8) {
        for i in 0..len {
            self.w(at.wrapping_add(i), v);
        }
    }

    /// Copy `len` bytes of ROM (a symbol plus an offset) into memory (`FarCopyData`).
    pub(crate) fn copy_from_rom(&mut self, from: crystal::Sym, offset: u16, to: u16, len: u16) {
        for i in 0..len {
            let v = self.e.rom_at(from, offset.wrapping_add(i));
            self.w(to.wrapping_add(i), v);
        }
    }

    // --- turn -------------------------------------------------------------------------------

    /// `hWhoseTurn`: 0 on the player's turn, 1 on the enemy's.
    #[inline]
    pub(crate) fn whose_turn(&self) -> u8 {
        self.r(self.e.ram.hWhoseTurn)
    }

    #[inline]
    pub(crate) fn player_turn(&self) -> bool {
        self.whose_turn() == 0
    }

    pub(crate) fn set_turn(&mut self, t: u8) {
        let a = self.e.ram.hWhoseTurn;
        self.w(a, t);
    }

    /// `hWhoseTurn ^= 1`.
    pub(crate) fn flip_turn(&mut self) {
        let a = self.e.ram.hWhoseTurn;
        let t = self.r(a) ^ 1;
        self.w(a, t);
    }

    /// The player's address on the player's turn, else the enemy's.
    #[inline]
    pub(crate) fn user(&self, player: u16, enemy: u16) -> u16 {
        if self.player_turn() { player } else { enemy }
    }

    /// The other side's.
    #[inline]
    pub(crate) fn opp(&self, player: u16, enemy: u16) -> u16 {
        if self.player_turn() { enemy } else { player }
    }

    /// `IsInArray` on one of the effect lists.
    #[inline]
    pub(crate) fn in_list(list: &[u8], v: u8) -> bool {
        list.contains(&v)
    }

    // --- math (`home/math.asm`) ---------------------------------------------------------------
    //
    // `hProduct`/`hDividend`/`hQuotient` are the same four bytes; `hMultiplicand` is their last
    // three, `hMultiplier`/`hDivisor` the byte after. The routines' own scratch bytes are display-
    // free HRAM the checks skip, so only the results are kept exact.

    /// The four bytes at `hProduct` as one value.
    pub(crate) fn product(&self) -> u32 {
        let p = self.e.ram.hProduct;
        u32::from_be_bytes([self.r(p), self.r(p + 1), self.r(p + 2), self.r(p + 3)])
    }

    pub(crate) fn set_product(&mut self, v: u32) {
        let p = self.e.ram.hProduct;
        for (i, b) in v.to_be_bytes().into_iter().enumerate() {
            self.w(p + i as u16, b);
        }
    }

    /// `Multiply`: the three bytes at `hMultiplicand` times `hMultiplier`, into `hProduct`.
    pub(crate) fn multiply(&mut self) {
        let mc = self.e.ram.hMultiplicand;
        let a = u32::from_be_bytes([0, self.r(mc), self.r(mc + 1), self.r(mc + 2)]);
        let m = self.r(self.e.ram.hMultiplier) as u32;
        self.set_product(a * m);
    }

    /// `Divide` with `b` = 4: `hDividend` by `hDivisor` into `hQuotient`, the remainder in
    /// `hRemainder`. A divisor of 0 hangs the game; that battle is handed over.
    pub(crate) fn divide(&mut self) {
        let d = self.r(self.e.ram.hDivisor) as u32;
        if d == 0 {
            self.unsupported("a division by zero (the game hangs)");
            return;
        }
        let v = self.product();
        self.set_product(v / d);
        let rem = self.e.ram.hRemainder;
        self.w(rem, (v % d) as u8);
    }

    // --- Pokémon data -------------------------------------------------------------------------

    /// The Pokédex number of an internal species id (`IndexToPokedex`).
    pub(crate) fn dex_of(&self, species: u8) -> u8 {
        self.e.data.dex_of.get(species as usize).copied().unwrap_or(0)
    }

    /// `GetMonHeader` for `wCurSpecies`: the base data into `wMonHeader`, with `wMonHIndex` the
    /// species.
    pub(crate) fn get_mon_header(&mut self) {
        let r = &self.e.ram;
        let species = self.r(r.wCurSpecies);
        let (header, index) = (r.wMonHeader, r.wMonHIndex);
        match (species == self.e.ids.MEW, self.e.variant.mew_base_stats) {
            (true, Some(mew)) => self.copy_from_rom(mew, 0, header, BASE_DATA_SIZE),
            _ => {
                let dex = self.dex_of(species);
                if dex == 0 {
                    self.unsupported(format!("GetMonHeader for species {species:#04x}"));
                    return;
                }
                let off = (dex as u16 - 1) * BASE_DATA_SIZE;
                self.copy_from_rom(self.e.romsym.BaseStats, off, header, BASE_DATA_SIZE);
            }
        }
        self.w(index, species);
    }
}
