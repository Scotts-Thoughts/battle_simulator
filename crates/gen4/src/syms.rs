//! The symbol list of a Nintendo DS build, as `battlesim syms` (or `syms/nds_syms.py`) writes it from the linker map:
//! `ADDRESS SIZE KIND OVERLAY NAME FILE` per line (sizes in hex; KIND F function, O object, N
//! label; OVERLAY the overlay number, `-` for the ARM9 binary). Overlays share address ranges, so
//! a symbol is only meaningful while its overlay is loaded.

use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Sym {
    /// RAM address (Thumb functions keep their Thumb bit).
    pub addr: u32,
    pub size: u32,
    pub function: bool,
    /// The overlay the symbol lives in (`None`: the ARM9 binary, always loaded).
    pub overlay: Option<u16>,
}

impl Sym {
    /// Where the code or data starts (a function's address without the Thumb bit).
    pub fn start(self) -> u32 {
        if self.function { self.addr & !1 } else { self.addr }
    }

    pub fn thumb(self) -> bool {
        self.function && self.addr & 1 != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Syms {
    /// Every symbol by name: (object file, symbol).
    by_name: HashMap<String, Vec<(String, Sym)>>,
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
            if parts.len() < 6 {
                bail!("line {}: expected `ADDRESS SIZE KIND OVERLAY NAME FILE`", n + 1);
            }
            let addr = u32::from_str_radix(parts[0], 16).with_context(|| format!("line {}: address", n + 1))?;
            let size = u32::from_str_radix(parts[1], 16).with_context(|| format!("line {}: size", n + 1))?;
            let overlay = match parts[3] {
                "-" => None,
                o => Some(o.parse().with_context(|| format!("line {}: overlay", n + 1))?),
            };
            let sym = Sym { addr, size, function: parts[2] == "F", overlay };
            s.by_name.entry(parts[4].to_string()).or_default().push((parts[5].to_string(), sym));
        }
        Ok(s)
    }

    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Syms> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("parsing {}", path.display()))
    }

    /// The symbol of that name, if exactly one file defines it.
    pub fn get(&self, name: &str) -> Option<Sym> {
        match self.by_name.get(name).map(|v| v.as_slice()) {
            Some([(_, s)]) => Some(*s),
            _ => None,
        }
    }

    /// The symbol of that name in an object file whose name contains `file`.
    pub fn get_in(&self, name: &str, file: &str) -> Option<Sym> {
        let v = self.by_name.get(name)?;
        let hits: Vec<Sym> = v.iter().filter(|(f, _)| f.contains(file)).map(|(_, s)| *s).collect();
        match hits.as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    pub fn require(&self, name: &str) -> Result<Sym> {
        self.get(name).ok_or_else(|| anyhow!("symbol `{name}` is not in the symbol list (or is defined in several files)"))
    }

    pub fn require_in(&self, name: &str, file: &str) -> Result<Sym> {
        self.get_in(name, file).ok_or_else(|| anyhow!("symbol `{name}` of {file} is not in the symbol list"))
    }

    pub fn len(&self) -> usize {
        self.by_name.values().map(|v| v.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_overlays_and_statics() {
        let s = Syms::parse(
            "# header\n021c0bfc 4 O - sFieldSystem src_field_system.c.o\n0223f8dd 2c F 16 BattleSystem_RandNext src_battle_ov16_0223DF00.c.o\n02260000 4 O 16 sTable src_a.c.o\n02260010 4 O 16 sTable src_b.c.o\n",
        )
        .unwrap();
        assert_eq!(s.get("sFieldSystem"), Some(Sym { addr: 0x021C_0BFC, size: 4, function: false, overlay: None }));
        let r = s.require("BattleSystem_RandNext").unwrap();
        assert_eq!((r.start(), r.thumb(), r.overlay), (0x0223_F8DC, true, Some(16)));
        assert_eq!(s.get("sTable"), None);
        assert_eq!(s.get_in("sTable", "src_b").unwrap().addr, 0x0226_0010);
    }
}
