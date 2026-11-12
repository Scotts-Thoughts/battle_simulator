//! The battle's memory: a byte image of EWRAM and IWRAM (copied from the emulator's snapshot) and
//! the ROM, by bus address, and the typed handles (`F<T>`, `Bf`) the generated layout gives for
//! every field.

use crate::battle::UnsupportedPanic;
use std::marker::PhantomData;

/// An offset or address a game does not have.
pub const NONE: u32 = u32::MAX;

/// A bitfield: the offset of its container (of `size` bytes) and its bits.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Bits {
    pub off: u32,
    pub shift: u8,
    pub width: u8,
    pub size: u8,
}

impl Bits {
    pub const NONE: Bits = Bits { off: NONE, shift: 0, width: 0, size: 0 };
}

/// A field this game does not have: the battle is handed over.
#[cold]
#[inline(never)]
pub fn absent(what: &str) -> ! {
    std::panic::panic_any(UnsupportedPanic(format!("{what} is not in this game's layout")))
}

/// A scalar the memory holds (little-endian).
pub trait Scalar: Copy + Default + std::fmt::Debug + PartialEq {
    const SIZE: u32;
    fn from_u32(v: u32) -> Self;
    fn to_u32(self) -> u32;
}

macro_rules! scalar {
    ($t:ty, $n:expr) => {
        impl Scalar for $t {
            const SIZE: u32 = $n;
            #[inline]
            fn from_u32(v: u32) -> Self {
                v as $t
            }
            #[inline]
            fn to_u32(self) -> u32 {
                self as u32
            }
        }
    };
}
scalar!(u8, 1);
scalar!(i8, 1);
scalar!(u16, 2);
scalar!(i16, 2);
scalar!(u32, 4);
scalar!(i32, 4);

/// A scalar field at an address.
#[derive(Debug)]
pub struct F<T> {
    pub addr: u32,
    _t: PhantomData<T>,
}

impl<T> Clone for F<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for F<T> {}

impl<T: Scalar> F<T> {
    #[inline]
    pub fn new(addr: u32) -> F<T> {
        F { addr, _t: PhantomData }
    }

    /// The element `i` places further on (`&field[i]` for an array field's first element).
    #[inline]
    pub fn at(self, i: usize) -> F<T> {
        F::new(self.addr + i as u32 * T::SIZE)
    }
}

/// A bitfield at an address (the container's).
#[derive(Copy, Clone, Debug)]
pub struct Bf {
    pub addr: u32,
    pub b: Bits,
}

impl Bf {
    #[inline]
    pub fn new(addr: u32, b: Bits) -> Bf {
        Bf { addr, b }
    }

    #[inline]
    fn mask(self) -> u32 {
        if self.b.width >= 32 { u32::MAX } else { (1u32 << self.b.width) - 1 }
    }
}

/// Anything `Battle::get` and `Battle::set` take: a scalar field or a bitfield.
pub trait Loc: Copy {
    type T: Copy;
    fn load(self, m: &Mem) -> Self::T;
    fn store(self, m: &mut Mem, v: Self::T);
}

impl<T: Scalar> Loc for F<T> {
    type T = T;
    #[inline]
    fn load(self, m: &Mem) -> T {
        T::from_u32(match T::SIZE {
            1 => m.r8(self.addr) as u32,
            2 => m.r16(self.addr) as u32,
            _ => m.r32(self.addr),
        })
    }
    #[inline]
    fn store(self, m: &mut Mem, v: T) {
        match T::SIZE {
            1 => m.w8(self.addr, v.to_u32() as u8),
            2 => m.w16(self.addr, v.to_u32() as u16),
            _ => m.w32(self.addr, v.to_u32()),
        }
    }
}

impl Loc for Bf {
    type T = u32;
    #[inline]
    fn load(self, m: &Mem) -> u32 {
        let c = match self.b.size {
            1 => m.r8(self.addr) as u32,
            2 => m.r16(self.addr) as u32,
            _ => m.r32(self.addr),
        };
        (c >> self.b.shift) & self.mask()
    }
    #[inline]
    fn store(self, m: &mut Mem, v: u32) {
        let mask = self.mask() << self.b.shift;
        match self.b.size {
            1 => {
                let c = m.r8(self.addr) as u32;
                m.w8(self.addr, ((c & !mask) | ((v << self.b.shift) & mask)) as u8)
            }
            2 => {
                let c = m.r16(self.addr) as u32;
                m.w16(self.addr, ((c & !mask) | ((v << self.b.shift) & mask)) as u16)
            }
            _ => {
                let c = m.r32(self.addr);
                m.w32(self.addr, (c & !mask) | ((v << self.b.shift) & mask))
            }
        }
    }
}

pub const EWRAM: u32 = 0x0200_0000;
pub const EWRAM_SIZE: usize = 0x4_0000;
pub const IWRAM: u32 = 0x0300_0000;
pub const IWRAM_SIZE: usize = 0x8000;
pub const ROM: u32 = 0x0800_0000;
/// Scratch memory the port uses for the C code's locals whose address is taken (`&value`):
/// `Battle::tmp_*` put a value there and give its address. The game has nothing here (it is
/// the cartridge's SRAM window), and nothing compares it.
pub const SCRATCH: u32 = 0x0E00_0000;
pub const SCRATCH_SIZE: usize = 0x2000;

/// EWRAM and IWRAM (owned, per battle) and the ROM (shared).
#[derive(Clone)]
pub struct Mem<'e> {
    pub ewram: Box<[u8]>,
    pub iwram: Box<[u8]>,
    pub rom: &'e [u8],
    pub scratch: Box<[u8]>,
    /// The next free byte of `scratch` (it wraps).
    pub scratch_next: usize,
}

#[cold]
#[inline(never)]
fn bad(what: &str, addr: u32) -> ! {
    std::panic::panic_any(UnsupportedPanic(format!("{what} {addr:08X} (outside EWRAM, IWRAM and ROM)")))
}

impl<'e> Mem<'e> {
    pub fn new(ewram: &[u8], iwram: &[u8], rom: &'e [u8]) -> Mem<'e> {
        assert_eq!(ewram.len(), EWRAM_SIZE);
        assert_eq!(iwram.len(), IWRAM_SIZE);
        Mem { ewram: ewram.into(), iwram: iwram.into(), rom, scratch: vec![0; SCRATCH_SIZE].into(), scratch_next: 0 }
    }

    /// `n` bytes of scratch memory (zeroed), 4-aligned: their address.
    pub fn tmp(&mut self, n: usize) -> u32 {
        let n4 = (n + 3) & !3;
        assert!(n4 <= SCRATCH_SIZE / 4, "scratch request of {n} bytes");
        if self.scratch_next + n4 > SCRATCH_SIZE {
            self.scratch_next = 0;
        }
        let at = self.scratch_next;
        self.scratch_next += n4;
        self.scratch[at..at + n4].fill(0);
        SCRATCH + at as u32
    }

    /// Copy another image's RAM over this one (no allocation).
    pub fn copy_from(&mut self, other: &Mem<'e>) {
        self.ewram.copy_from_slice(&other.ewram);
        self.iwram.copy_from_slice(&other.iwram);
        self.rom = other.rom;
    }

    #[inline]
    fn slice(&self, addr: u32, n: usize) -> &[u8] {
        let off = (addr & 0x00FF_FFFF) as usize;
        let s = match addr >> 24 {
            0x02 => self.ewram.get(off..off + n),
            0x03 => self.iwram.get(off..off + n),
            0x08..=0x09 => self.rom.get((addr & 0x01FF_FFFF) as usize..(addr & 0x01FF_FFFF) as usize + n),
            0x0E => self.scratch.get(off..off + n),
            _ => None,
        };
        match s {
            Some(s) => s,
            None => bad("read of", addr),
        }
    }

    #[inline]
    fn slice_mut(&mut self, addr: u32, n: usize) -> &mut [u8] {
        let off = (addr & 0x00FF_FFFF) as usize;
        let s = match addr >> 24 {
            0x02 => self.ewram.get_mut(off..off + n),
            0x03 => self.iwram.get_mut(off..off + n),
            0x0E => self.scratch.get_mut(off..off + n),
            _ => None,
        };
        match s {
            Some(s) => s,
            None => bad("write to", addr),
        }
    }

    #[inline]
    pub fn r8(&self, addr: u32) -> u8 {
        self.slice(addr, 1)[0]
    }

    #[inline]
    pub fn r16(&self, addr: u32) -> u16 {
        let s = self.slice(addr, 2);
        u16::from_le_bytes([s[0], s[1]])
    }

    #[inline]
    pub fn r32(&self, addr: u32) -> u32 {
        let s = self.slice(addr, 4);
        u32::from_le_bytes([s[0], s[1], s[2], s[3]])
    }

    #[inline]
    pub fn w8(&mut self, addr: u32, v: u8) {
        self.slice_mut(addr, 1)[0] = v;
    }

    #[inline]
    pub fn w16(&mut self, addr: u32, v: u16) {
        self.slice_mut(addr, 2).copy_from_slice(&v.to_le_bytes());
    }

    #[inline]
    pub fn w32(&mut self, addr: u32, v: u32) {
        self.slice_mut(addr, 4).copy_from_slice(&v.to_le_bytes());
    }

    pub fn read(&self, addr: u32, n: usize) -> &[u8] {
        self.slice(addr, n)
    }

    pub fn write(&mut self, addr: u32, bytes: &[u8]) {
        self.slice_mut(addr, bytes.len()).copy_from_slice(bytes);
    }

    /// `memcpy(dst, src, n)` within RAM (or from ROM).
    pub fn copy(&mut self, dst: u32, src: u32, n: usize) {
        let tmp = self.slice(src, n).to_vec();
        self.slice_mut(dst, n).copy_from_slice(&tmp);
    }

    /// `memset(dst, v, n)`.
    pub fn fill(&mut self, dst: u32, v: u8, n: usize) {
        self.slice_mut(dst, n).fill(v);
    }

    pub fn is_ram(addr: u32) -> bool {
        matches!(addr >> 24, 0x02 | 0x03)
    }
}
