//! Make the simulator's symbol lists from what a decomp build leaves behind, without the decomp's
//! tools: a Game Boy Advance build's `.elf` (what `syms/elf_syms.py` does from `readelf -sW`) and
//! a Nintendo DS build's linker map, `main.nef.xMAP` / `main.elf.xMAP` (what `syms/nds_syms.py`
//! does). Game Boy builds need nothing: rgblink's `.sym` is read as it is.

use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;
#[cfg(test)]
use std::path::Path;

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(b.get(at..at + 2).ok_or_else(|| anyhow!("the ELF file is cut short"))?.try_into().unwrap()))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(b.get(at..at + 4).ok_or_else(|| anyhow!("the ELF file is cut short"))?.try_into().unwrap()))
}

struct Section {
    kind: u32,
    addr: u32,
    offset: u32,
    size: u32,
    link: u32,
    flags: u32,
}

fn sections(elf: &[u8]) -> Result<Vec<Section>> {
    if elf.get(..4) != Some(b"\x7fELF") {
        bail!("not an ELF file");
    }
    if elf[4] != 1 || elf[5] != 1 {
        bail!("not a 32-bit little-endian ELF file (a Game Boy Advance build's .elf is one)");
    }
    let (shoff, shentsize, shnum) = (u32_at(elf, 0x20)? as usize, u16_at(elf, 0x2E)? as usize, u16_at(elf, 0x30)? as usize);
    (0..shnum)
        .map(|i| {
            let h = shoff + i * shentsize;
            Ok(Section { kind: u32_at(elf, h + 4)?, flags: u32_at(elf, h + 8)?, addr: u32_at(elf, h + 0x0C)?, offset: u32_at(elf, h + 0x10)?, size: u32_at(elf, h + 0x14)?, link: u32_at(elf, h + 0x18)? })
        })
        .collect()
}

fn c_str(b: &[u8], at: usize) -> String {
    let s = b.get(at..).unwrap_or(&[]);
    String::from_utf8_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())]).into_owned()
}

const SHT_SYMTAB: u32 = 2;
const SHT_NOBITS: u32 = 8;
const SHF_ALLOC: u32 = 2;

/// The symbol list of a Game Boy Advance build from its `.elf`: one `ADDRESS SIZE KIND NAME [FILE]`
/// line per symbol, as `syms/elf_syms.py` writes it.
pub fn elf_to_syms(elf: &[u8]) -> Result<String> {
    let secs = sections(elf)?;
    let symtab = secs.iter().find(|s| s.kind == SHT_SYMTAB).ok_or_else(|| anyhow!("the ELF file has no symbol table (was it stripped?)"))?;
    let strtab = secs.get(symtab.link as usize).ok_or_else(|| anyhow!("the ELF file's symbol names are missing"))?;
    let names = elf.get(strtab.offset as usize..(strtab.offset + strtab.size) as usize).ok_or_else(|| anyhow!("the ELF file is cut short"))?;
    let mut out: Vec<(u32, String)> = Vec::new();
    let mut current_file = String::new();
    for i in 1..symtab.size as usize / 16 {
        let e = symtab.offset as usize + i * 16;
        let (name_at, value, size) = (u32_at(elf, e)? as usize, u32_at(elf, e + 4)?, u32_at(elf, e + 8)?);
        let info = *elf.get(e + 12).ok_or_else(|| anyhow!("the ELF file is cut short"))?;
        let shndx = u16_at(elf, e + 14)?;
        let name = c_str(names, name_at);
        let (kind, local) = (info & 0xF, info >> 4 == 0);
        if kind == 4 {
            current_file = name;
            continue;
        }
        // Sections, undefined and absolute symbols, and nameless ones.
        if kind == 3 || shndx == 0 || shndx == 0xFFF1 || name.is_empty() {
            continue;
        }
        let k = match kind {
            2 => 'F',
            1 => 'O',
            _ => 'N',
        };
        // Local labels: asm-internal.
        if k == 'N' && local {
            continue;
        }
        let mut line = format!("{value:08x} {size:x} {k} {name}");
        if local {
            line.push(' ');
            line.push_str(&current_file);
        }
        out.push((value, line));
    }
    if out.is_empty() {
        bail!("the ELF file's symbol table is empty");
    }
    out.sort_by_key(|e| e.0);
    let mut text = String::from("# address size kind(F function, O object, N label) name [object file, for static symbols]\n");
    for (_, l) in out {
        text.push_str(&l);
        text.push('\n');
    }
    Ok(text)
}

/// Whether an `.elf` is the build of `rom`: every section the build put in ROM (0x08000000 on)
/// holds the same bytes in both. Returns how many bytes were compared.
pub fn elf_matches_rom(elf: &[u8], rom: &[u8]) -> Result<usize> {
    let mut compared = 0;
    for s in sections(elf)? {
        if s.flags & SHF_ALLOC == 0 || s.kind == SHT_NOBITS || s.size == 0 || !(0x0800_0000..0x0A00_0000).contains(&s.addr) {
            continue;
        }
        let at = (s.addr - 0x0800_0000) as usize;
        let want = elf.get(s.offset as usize..(s.offset + s.size) as usize).ok_or_else(|| anyhow!("the ELF file is cut short"))?;
        let got = rom.get(at..at + want.len()).ok_or_else(|| anyhow!("the ROM is shorter than the build in the ELF file"))?;
        if got != want {
            bail!("the ELF file is not the build of this ROM (the code or data at {:#010x} differs); pick the .elf made by the same build as the ROM", s.addr);
        }
        compared += want.len();
    }
    if compared == 0 {
        bail!("the ELF file has nothing in ROM to compare");
    }
    Ok(compared)
}

/// The symbol list of a Nintendo DS build from its linker map (`main.nef.xMAP`,
/// `main.elf.xMAP`): one `ADDRESS SIZE KIND OVERLAY NAME FILE` line per symbol, as
/// `syms/nds_syms.py` writes it.
pub fn xmap_to_syms(map: &str) -> Result<String> {
    let lines: Vec<&str> = map.lines().collect();
    // `#>0000002A          SDK_OVERLAY.overlay42.ID (linker command file)`
    let mut overlay_ids: HashMap<&str, u32> = HashMap::new();
    for line in &lines {
        let Some(rest) = line.strip_prefix("#>") else { continue };
        let (hex, rest) = rest.split_at(rest.len().min(8));
        let Ok(id) = u32::from_str_radix(hex, 16) else { continue };
        let Some(name) = rest.trim_start().strip_prefix("SDK_OVERLAY.").and_then(|r| r.split_once(".ID ")).map(|(n, _)| n) else { continue };
        if hex.len() == 8 && !name.contains(char::is_whitespace) {
            overlay_ids.insert(name, id);
        }
    }

    struct Entry<'a> {
        addr: u32,
        size: u32,
        kind: &'a str,
        section: &'a str,
        name: &'a str,
        obj: &'a str,
    }
    let mut entries = Vec::new();
    let mut mapping: HashMap<(&str, &str), Vec<(u32, u8)>> = HashMap::new();
    let mut section: Option<&str> = None;
    for line in &lines {
        // `# .overlay42` / `# .main.bss`: the section the following lines are in.
        if let Some(s) = line.strip_prefix("# .")
            && !s.is_empty()
            && !s.contains(char::is_whitespace)
        {
            section = Some(s.strip_suffix(".bss").filter(|r| !r.is_empty()).unwrap_or(s));
            continue;
        }
        // `  02000800 00000048 .text   OS_IrqHandler\t(libos.a os_irqHandler.o)`
        let Some(rest) = line.strip_prefix("  ") else { continue };
        let Some(sec) = section else { continue };
        let b = rest.as_bytes();
        if b.len() < 19 || b[8] != b' ' || b[17] != b' ' || b[18] != b'.' {
            continue;
        }
        let (Ok(addr), Ok(size)) = (u32::from_str_radix(&rest[..8], 16), u32::from_str_radix(&rest[9..17], 16)) else { continue };
        if !rest[..8].bytes().all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c)) || !rest[9..17].bytes().all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c)) {
            continue;
        }
        let rest = &rest[18..];
        let Some((kind, rest)) = rest.split_once(char::is_whitespace) else { continue };
        let rest = rest.trim_start();
        let Some((name, obj)) = rest.split_once("\t(") else { continue };
        if name.is_empty() || name.contains(char::is_whitespace) {
            continue;
        }
        let Some(obj) = obj.trim_end().strip_suffix(')') else { continue };
        if let Some(m) = ["$t", "$a", "$d"].iter().position(|&m| m == name) {
            mapping.entry((sec, obj)).or_default().push((addr, b"tad"[m]));
            continue;
        }
        if name.starts_with(['$', '.', '@']) {
            continue;
        }
        entries.push(Entry { addr, size, kind, section: sec, name, obj });
    }
    for v in mapping.values_mut() {
        v.sort_by_key(|&(a, k)| (a, k == b'd'));
    }
    let code_kind = |section: &str, obj: &str, addr: u32| -> Option<u8> {
        let marks = mapping.get(&(section, obj))?;
        if let Some(&(_, k)) = marks.iter().find(|&&(a, k)| a == addr && k != b'd') {
            return Some(k);
        }
        marks.iter().rev().find(|&&(a, _)| a < addr).map(|&(_, k)| k).filter(|&k| k != b'd')
    };

    let mut out: Vec<(u32, String)> = Vec::with_capacity(entries.len());
    for e in &entries {
        let ovl = overlay_ids.get(e.section).map(|id| id.to_string()).unwrap_or_else(|| "-".into());
        let mut addr = e.addr;
        let k = match e.kind {
            ".text" | ".init" | ".itcm" => {
                if code_kind(e.section, e.obj, e.addr) == Some(b't') {
                    addr |= 1;
                }
                'F'
            }
            ".rodata" | ".data" | ".bss" | ".sbss" | ".sdata" | ".dtcm" | ".ctor" | ".exception" | ".exceptix" => 'O',
            _ => 'N',
        };
        out.push((addr & !1, format!("{addr:08x} {:x} {k} {ovl} {} {}", e.size, e.name, e.obj.replace(' ', "/"))));
    }
    if out.is_empty() {
        bail!("no symbols in the linker map (is it a Nintendo DS build's main.nef.xMAP or main.elf.xMAP?)");
    }
    out.sort_by_key(|e| e.0);
    let mut text = String::from("# address size kind(F function, O object, N label) overlay(- = always loaded) name object-file\n");
    for (_, l) in out {
        text.push_str(&l);
        text.push('\n');
    }
    Ok(text)
}

/// Read an `.elf` and write its symbol list to `out`.
pub fn convert_elf(elf: &std::path::Path, out: &std::path::Path) -> Result<()> {
    let bytes = std::fs::read(elf).with_context(|| format!("reading {}", elf.display()))?;
    std::fs::write(out, elf_to_syms(&bytes)?).with_context(|| format!("writing {}", out.display()))
}

/// Read a linker map and write its symbol list to `out`.
pub fn convert_xmap(map: &std::path::Path, out: &std::path::Path) -> Result<()> {
    let bytes = std::fs::read(map).with_context(|| format!("reading {}", map.display()))?;
    std::fs::write(out, xmap_to_syms(&String::from_utf8_lossy(&bytes))?).with_context(|| format!("writing {}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slice of pokeplatinum's `main.nef.xMAP`: an overlay, ARM and Thumb code, data.
    const MAP: &str = "#>00000010          SDK_OVERLAY.overlay16.ID (linker command file)
# .main
  02000800 00000000 .text   $a	(crt0.o)
  02000800 00000048 .text   _start	(crt0.o)
  02000900 00000000 .text   $t	(libos.a os_init.o)
  02000900 00000010 .text   OS_Init	(libos.a os_init.o)
  02000910 00000004 .rodata sTable	(libos.a os_init.o)
# .overlay16
  0221FC20 00000000 .text   $t	(battle_system.o)
  0221FC20 0000001C .text   BattleSystem_RandNext	(battle_system.o)
# .main.bss
  021C0000 00000004 .bss    gSystem	(main.o)
";

    #[test]
    fn linker_map_to_syms() {
        let text = xmap_to_syms(MAP).unwrap();
        let lines: Vec<&str> = text.lines().skip(1).collect();
        assert_eq!(
            lines,
            [
                "02000800 48 F - _start crt0.o",
                "02000901 10 F - OS_Init libos.a/os_init.o",
                "02000910 4 O - sTable libos.a/os_init.o",
                "021c0000 4 O - gSystem main.o",
                "0221fc21 1c F 16 BattleSystem_RandNext battle_system.o",
            ]
        );
    }

    /// On this PC: the pret builds' files make exactly the shipped symbol lists.
    #[test]
    fn pret_builds_make_the_shipped_lists() {
        let syms = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../syms");
        for (elf, shipped) in [("A:/decomps/pokeemerald/pokeemerald.elf", "emerald.syms"), ("A:/decomps/pokefirered/pokefirered_rev1.elf", "firered.syms")] {
            let Ok(bytes) = std::fs::read(elf) else { continue };
            assert_eq!(elf_to_syms(&bytes).unwrap(), std::fs::read_to_string(syms.join(shipped)).unwrap(), "{elf}");
        }
    }

    #[test]
    fn not_an_elf() {
        assert!(elf_to_syms(b"not an elf at all").is_err());
        assert!(xmap_to_syms("nothing here").is_err());
    }
}
