//! The Nintendo DS ROM image: the header, the ARM9 binary and its overlays (decompressed when the
//! build compressed them, as HeartGold/SoulSilver do), the NitroFS file system, and NARC archives.

use anyhow::{Context, Result, anyhow, bail};
use std::collections::HashMap;

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// One entry of the ARM9 overlay table (`y9.bin`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Overlay {
    pub id: u32,
    pub ram_address: u32,
    pub ram_size: u32,
    pub bss_size: u32,
    pub file_id: u32,
    pub compressed: bool,
}

/// A parsed DS ROM image.
pub struct NdsRom<'a> {
    data: &'a [u8],
    /// NitroFS path (`/poketool/waza/pl_waza_tbl.narc`, `a/0/1/1`) -> file id.
    paths: HashMap<String, u16>,
}

impl<'a> NdsRom<'a> {
    pub fn parse(data: &'a [u8]) -> Result<NdsRom<'a>> {
        if data.len() < 0x200 {
            bail!("too small to be a Nintendo DS ROM");
        }
        let mut rom = NdsRom { data, paths: HashMap::new() };
        rom.paths = rom.read_fnt().context("reading the ROM's file name table")?;
        Ok(rom)
    }

    /// The 12-character title (`POKEMON PL`).
    pub fn title(&self) -> String {
        self.data[0..12].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
    }

    /// The 4-character game code (`CPUE`).
    pub fn game_code(&self) -> String {
        self.data[0x0C..0x10].iter().map(|&c| c as char).collect()
    }

    pub fn version(&self) -> u8 {
        self.data[0x1E]
    }

    fn h32(&self, at: usize) -> u32 {
        le32(self.data, at)
    }

    fn slice(&self, start: u32, len: u32) -> Result<&'a [u8]> {
        self.data.get(start as usize..start as usize + len as usize).ok_or_else(|| anyhow!("a ROM section lies outside the file"))
    }

    pub fn arm9_ram_address(&self) -> u32 {
        self.h32(0x28)
    }

    /// The ARM9 binary as it sits in RAM from `arm9_ram_address` on (decompressed if the build
    /// compressed it).
    pub fn arm9(&self) -> Result<Vec<u8>> {
        let off = self.h32(0x20);
        let size = self.h32(0x2C);
        let bin = self.slice(off, size)?;
        // The footer after the binary points at `_start_ModuleParams`, whose sixth word is the
        // end of the compressed part (0 when the binary is stored as it is).
        let footer = self.slice(off + size, 12)?;
        if le32(footer, 0) != 0xDEC0_0621 {
            return Ok(bin.to_vec());
        }
        let params = le32(footer, 4) as usize;
        let compressed_end = bin.get(params + 0x14..params + 0x18).map(|b| le32(b, 0)).unwrap_or(0);
        if compressed_end == 0 {
            return Ok(bin.to_vec());
        }
        let end = (compressed_end - self.arm9_ram_address()) as usize;
        let mut out = blz_decompress(bin.get(..end).ok_or_else(|| anyhow!("the ARM9's compressed end is outside it"))?)
            .context("decompressing the ARM9 binary")?;
        out.extend_from_slice(&bin[end..]);
        Ok(out)
    }

    /// The ARM9 overlay table.
    pub fn overlays(&self) -> Result<Vec<Overlay>> {
        let t = self.slice(self.h32(0x50), self.h32(0x54))?;
        Ok(t.chunks_exact(32)
            .map(|e| Overlay {
                id: le32(e, 0),
                ram_address: le32(e, 4),
                ram_size: le32(e, 8),
                bss_size: le32(e, 12),
                file_id: le32(e, 24),
                compressed: le32(e, 28) & (1 << 24) != 0,
            })
            .collect())
    }

    /// Overlay `id`'s code and data as loaded in RAM from its `ram_address` (decompressed).
    pub fn overlay(&self, id: u32) -> Result<(Overlay, Vec<u8>)> {
        let ovl = self.overlays()?.into_iter().find(|o| o.id == id).ok_or_else(|| anyhow!("the ROM has no overlay {id}"))?;
        let file = self.file_by_id(ovl.file_id as u16)?;
        let data = if ovl.compressed { blz_decompress(file).with_context(|| format!("decompressing overlay {id}"))? } else { file.to_vec() };
        Ok((ovl, data))
    }

    /// A file of the file system by id.
    pub fn file_by_id(&self, id: u16) -> Result<&'a [u8]> {
        let fat = self.h32(0x48) as usize + id as usize * 8;
        let (start, end) = (le32(self.data, fat), le32(self.data, fat + 4));
        if end < start {
            bail!("file {id} has a broken allocation entry");
        }
        self.slice(start, end - start)
    }

    /// A file of the file system by path (`poketool/waza/pl_waza_tbl.narc`; a leading `/` is
    /// optional).
    pub fn file(&self, path: &str) -> Result<&'a [u8]> {
        let p = path.trim_start_matches('/');
        let id = *self.paths.get(p).ok_or_else(|| anyhow!("the ROM has no file {path}"))?;
        self.file_by_id(id)
    }

    pub fn has_file(&self, path: &str) -> bool {
        self.paths.contains_key(path.trim_start_matches('/'))
    }

    fn read_fnt(&self) -> Result<HashMap<String, u16>> {
        let fnt = self.slice(self.h32(0x40), self.h32(0x44))?;
        let mut out = HashMap::new();
        // Directory 0xF000 is the root; walk the tree from it.
        let mut stack = vec![(0xF000u16, String::new())];
        let dir_count = le16(fnt, 6) as usize;
        while let Some((dir, prefix)) = stack.pop() {
            let i = (dir & 0x0FFF) as usize;
            if i >= dir_count {
                bail!("directory {dir:#x} is outside the table");
            }
            let mut at = le32(fnt, i * 8) as usize;
            let mut file_id = le16(fnt, i * 8 + 4);
            loop {
                let t = *fnt.get(at).ok_or_else(|| anyhow!("the file name table is cut short"))?;
                at += 1;
                if t == 0 {
                    break;
                }
                let len = (t & 0x7F) as usize;
                let name = String::from_utf8_lossy(fnt.get(at..at + len).ok_or_else(|| anyhow!("a name runs past the table"))?).into_owned();
                at += len;
                let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
                if t & 0x80 != 0 {
                    let sub = le16(fnt, at);
                    at += 2;
                    stack.push((sub, path));
                } else {
                    out.insert(path, file_id);
                    file_id += 1;
                }
            }
        }
        Ok(out)
    }
}

/// The members of a NARC archive.
pub fn narc(data: &[u8]) -> Result<Vec<&[u8]>> {
    if data.get(0..4) != Some(b"NARC") {
        bail!("not a NARC archive");
    }
    let mut at = le16(data, 0x0C) as usize;
    let mut fat: Option<Vec<(u32, u32)>> = None;
    let mut gmif = None;
    while at + 8 <= data.len() {
        let magic = &data[at..at + 4];
        let size = le32(data, at + 4) as usize;
        match magic {
            b"BTAF" => {
                let n = le16(data, at + 8) as usize;
                fat = Some((0..n).map(|i| (le32(data, at + 12 + i * 8), le32(data, at + 16 + i * 8))).collect());
            }
            b"GMIF" => gmif = Some(at + 8),
            _ => {}
        }
        if size == 0 {
            break;
        }
        at += size;
    }
    let (fat, base) = (fat.ok_or_else(|| anyhow!("the NARC has no BTAF"))?, gmif.ok_or_else(|| anyhow!("the NARC has no GMIF"))?);
    fat.iter()
        .map(|&(s, e)| data.get(base + s as usize..base + e as usize).ok_or_else(|| anyhow!("a NARC member lies outside it")))
        .collect()
}

/// Nintendo's backward LZ (the DS SDK's compressed ARM9 and overlays), as CUE's `blz` decodes
/// it: the last 8 bytes say how much is compressed and how much the data grows.
pub fn blz_decompress(pak: &[u8]) -> Result<Vec<u8>> {
    let n = pak.len();
    if n < 4 {
        bail!("too short for backward LZ");
    }
    let inc_len = le32(pak, n - 4) as usize;
    if inc_len == 0 {
        return Ok(pak[..n - 4].to_vec());
    }
    if n < 8 {
        bail!("too short for backward LZ");
    }
    let hdr_len = pak[n - 5] as usize;
    if !(8..=0x0B).contains(&hdr_len) || n <= hdr_len {
        bail!("not backward-LZ data (header length {hdr_len})");
    }
    let enc_len = (le32(pak, n - 8) & 0x00FF_FFFF) as usize;
    if enc_len > n {
        bail!("backward-LZ length {enc_len} is larger than the data");
    }
    let dec_len = n - enc_len;
    let pak_len = enc_len - hdr_len;
    let raw_len = dec_len + enc_len + inc_len;
    let mut raw = Vec::with_capacity(raw_len);
    raw.extend_from_slice(&pak[..dec_len]);
    // The compressed stream and its output both run backwards: invert, decode forwards, invert.
    let enc: Vec<u8> = pak[dec_len..dec_len + pak_len].iter().rev().copied().collect();
    let mut p = 0usize;
    let mut flags = 0u8;
    let mut mask = 0u8;
    while raw.len() < raw_len {
        mask >>= 1;
        if mask == 0 {
            if p == enc.len() {
                break;
            }
            flags = enc[p];
            p += 1;
            mask = 0x80;
        }
        if flags & mask == 0 {
            if p == enc.len() {
                break;
            }
            raw.push(enc[p]);
            p += 1;
        } else {
            if p + 1 >= enc.len() {
                break;
            }
            let pos = ((enc[p] as usize) << 8) | enc[p + 1] as usize;
            p += 2;
            let len = ((pos >> 12) + 3).min(raw_len - raw.len());
            let back = (pos & 0xFFF) + 3;
            if back > raw.len() {
                bail!("backward-LZ reference before the start");
            }
            for _ in 0..len {
                let b = raw[raw.len() - back];
                raw.push(b);
            }
        }
    }
    raw[dec_len..].reverse();
    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blz_uncompressed_marker() {
        // inc_len 0: the data is stored as it is, minus the 4-byte footer.
        assert_eq!(blz_decompress(&[1, 2, 3, 0, 0, 0, 0]).unwrap(), vec![1, 2, 3]);
    }

    #[test]
    fn blz_literals_and_copies() {
        // "ABC" x 10, compressed backwards behind a 2-byte stored prefix. Decoded in reverse
        // order the output is "CBA" then two copies 3 back (18 and 9 bytes); flags 0b0001_1000.
        let enc_forward = [0x18u8, b'C', b'B', b'A', 0xF0, 0x00, 0x60, 0x00];
        let mut pak = b"xy".to_vec();
        pak.extend(enc_forward.iter().rev());
        let enc_len = enc_forward.len() as u32 + 8;
        pak.extend_from_slice(&enc_len.to_le_bytes()[..3]);
        pak.push(8);
        pak.extend_from_slice(&(30 - enc_len).to_le_bytes());
        let out = blz_decompress(&pak).unwrap();
        assert_eq!(&out[..2], b"xy");
        assert_eq!(&out[2..], "ABC".repeat(10).as_bytes());
    }
}
