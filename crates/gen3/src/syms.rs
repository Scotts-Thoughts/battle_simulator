//! The symbol list of a Game Boy Advance build, as `battlesim syms` (or `syms/elf_syms.py`) writes it from the `.elf`:
//! `ADDRESS SIZE KIND NAME [FILE]` per line (sizes in hex; KIND F function, O object, N label;
//! FILE names the object file of a `static` symbol, so equal static names can be told apart).

use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Sym {
    /// Bus address (Thumb functions keep their Thumb bit).
    pub addr: u32,
    pub size: u32,
    pub function: bool,
}

impl Sym {
    /// Where the code or data starts (a function's address without the Thumb bit; data can sit
    /// at odd addresses).
    pub fn start(self) -> u32 {
        if self.function { self.addr & !1 } else { self.addr }
    }

    /// Offset into the ROM file, for symbols in ROM.
    pub fn rom_offset(self) -> usize {
        (self.start() & 0x01FF_FFFF) as usize
    }
}

#[derive(Clone, Debug, Default)]
pub struct Syms {
    /// Global symbols by name.
    global: HashMap<String, Sym>,
    /// Static symbols by name: (object file, symbol).
    local: HashMap<String, Vec<(String, Sym)>>,
    /// Every name by address (for logs).
    by_addr: std::collections::BTreeMap<u32, String>,
}

impl Syms {
    pub fn parse(text: &str) -> Result<Syms> {
        let mut s = Syms::default();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 4 {
                bail!("line {}: expected `ADDRESS SIZE KIND NAME [FILE]`", n + 1);
            }
            let addr = u32::from_str_radix(parts[0], 16).with_context(|| format!("line {}: address", n + 1))?;
            let size = u32::from_str_radix(parts[1], 16).with_context(|| format!("line {}: size", n + 1))?;
            let sym = Sym { addr, size, function: parts[2] == "F" };
            s.by_addr.entry(addr).or_insert_with(|| parts[3].to_string());
            match parts.get(4) {
                Some(file) => s.local.entry(parts[3].to_string()).or_default().push((file.to_string(), sym)),
                None => {
                    s.global.insert(parts[3].to_string(), sym);
                }
            }
        }
        Ok(s)
    }

    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Syms> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("parsing {}", path.display()))
    }

    /// A global symbol, or a static one if exactly one file defines it.
    pub fn get(&self, name: &str) -> Option<Sym> {
        if let Some(s) = self.global.get(name) {
            return Some(*s);
        }
        match self.local.get(name).map(|v| v.as_slice()) {
            Some([(_, s)]) => Some(*s),
            _ => None,
        }
    }

    /// A static symbol of one object file (`battle_controller_player.o`), or else the global one of
    /// that name (the games differ in what they make static).
    pub fn get_in(&self, name: &str, file: &str) -> Option<Sym> {
        self.local.get(name).and_then(|v| v.iter().find(|(f, _)| f == file).map(|(_, s)| *s)).or_else(|| self.global.get(name).copied())
    }

    /// Every symbol of that name: the global one (file `None`) and the statics with their files.
    pub fn all(&self, name: &str) -> Vec<(Option<&str>, Sym)> {
        let mut out: Vec<(Option<&str>, Sym)> = self.global.get(name).map(|s| (None, *s)).into_iter().collect();
        if let Some(v) = self.local.get(name) {
            out.extend(v.iter().map(|(f, s)| (Some(f.as_str()), *s)));
        }
        out
    }

    pub fn require(&self, name: &str) -> Result<Sym> {
        self.get(name).ok_or_else(|| anyhow!("symbol `{name}` is not in the symbol list (or is defined in several files)"))
    }

    pub fn require_in(&self, name: &str, file: &str) -> Result<Sym> {
        self.get_in(name, file).ok_or_else(|| anyhow!("symbol `{name}` of {file} is not in the symbol list"))
    }

    /// The function containing `addr` (Thumb bit ignored) and the offset into it.
    pub fn function_at(&self, addr: u32) -> Option<(&str, u32)> {
        let addr = addr & !1;
        self.by_addr.range(..=addr | 1).rev().find_map(|(&a, n)| {
            let s = self.all(n).into_iter().map(|(_, s)| s).find(|s| s.addr == a && s.function)?;
            (addr < s.start() + s.size.max(2)).then(|| (n.as_str(), addr - s.start()))
        })
    }

    /// The name of the symbol at exactly `addr` (for logs).
    pub fn name_at(&self, addr: u32) -> Option<&str> {
        self.by_addr.get(&addr).map(|s| s.as_str())
    }

    pub fn len(&self) -> usize {
        self.global.len() + self.local.values().map(|v| v.len()).sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_globals_and_statics() {
        let s = Syms::parse(
            "# header\n02024084 160 O gBattleMons\n08057895 266 F HandleInputChooseAction battle_controller_player.o\n0815983d 184 F HandleInputChooseAction battle_controller_safari.o\n0806f615 2c F Random\n",
        )
        .unwrap();
        assert_eq!(s.get("gBattleMons"), Some(Sym { addr: 0x0202_4084, size: 0x160, function: false }));
        assert_eq!(s.get("HandleInputChooseAction"), None);
        assert_eq!(s.get_in("HandleInputChooseAction", "battle_controller_player.o").unwrap().start(), 0x0805_7894);
        assert_eq!(s.get_in("Random", "random.o").unwrap().start(), 0x0806_f614);
        assert_eq!(s.require("Random").unwrap().rom_offset(), 0x6f614);
        let odd = Syms::parse("0831a01b 1207 O gMoveNames
").unwrap();
        assert_eq!(odd.require("gMoveNames").unwrap().rom_offset(), 0x31a01b);
    }
}
