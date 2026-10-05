//! Text: the encrypted message banks of `msgdata` (`message.c`), the character map, and the
//! 9-bit packed form trainer names use (`String_ConcatTrainerName`).

use crate::charmap::WESTERN;
use anyhow::{Result, anyhow, bail};

/// The character a code stands for (`?` when it is not a Western character).
pub fn char_of(code: u16) -> char {
    match WESTERN.binary_search_by_key(&code, |&(c, _)| c) {
        Ok(i) => WESTERN[i].1,
        Err(_) => '?',
    }
}

/// The code of a character (for writing names into RAM).
pub fn code_of(ch: char) -> Option<u16> {
    WESTERN.iter().find(|&&(_, c)| c == ch).map(|&(code, _)| code)
}

pub const CHAR_EOS: u16 = 0xFFFF;
pub const CHAR_NEWLINE: u16 = 0xE000;
pub const CHAR_VAR: u16 = 0xFFFE;
pub const CHAR_COMPRESSED_MARK: u16 = 0xF100;

/// Decode a string of character codes, up to the end mark: placeholders (`0xFFFE` and its
/// arguments) become `{}`, line breaks spaces.
pub fn decode(codes: &[u16]) -> String {
    if codes.first() == Some(&CHAR_COMPRESSED_MARK) {
        return decode(&unpack(&codes[1..]));
    }
    let mut s = String::new();
    let mut i = 0;
    while i < codes.len() {
        let c = codes[i];
        match c {
            CHAR_EOS => break,
            CHAR_VAR => {
                // 0xFFFE, the command, its argument count, the arguments.
                let args = codes.get(i + 2).copied().unwrap_or(0) as usize;
                s.push_str("{}");
                i += 3 + args;
                continue;
            }
            CHAR_NEWLINE | 0x25BC | 0x25BD => s.push(' '),
            // The "PKMN" ligatures (shown as ₧ and ₦ in the decomp's character map).
            0x1E0 => s.push_str("PK"),
            0x1E1 => s.push_str("MN"),
            _ => s.push(char_of(c)),
        }
        i += 1;
    }
    s
}

/// Decode a string from little-endian bytes in RAM (a nickname, a trainer name).
pub fn decode_bytes(b: &[u8]) -> String {
    let codes: Vec<u16> = b.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
    decode(&codes)
}

/// Unpack a 9-bit packed string (what follows `0xF100`), 15 bits per word.
pub fn unpack(words: &[u16]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut shift = 0;
    while i < words.len() {
        let mut c = (words[i] >> shift) & 0x1FF;
        shift += 9;
        if shift >= 15 {
            i += 1;
            shift -= 15;
            if shift != 0 {
                c |= (words.get(i).copied().unwrap_or(0xFFFF) << (9 - shift)) & 0x1FF;
            }
        }
        if c == 0x1FF {
            break;
        }
        out.push(c);
    }
    out.push(CHAR_EOS);
    out
}

/// Every string of a message bank, decrypted.
pub fn bank(data: &[u8]) -> Result<Vec<Vec<u16>>> {
    if data.len() < 4 {
        bail!("a message bank is too short");
    }
    let count = u16::from_le_bytes([data[0], data[1]]) as usize;
    let seed = u16::from_le_bytes([data[2], data[3]]) as u32;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let at = 4 + i * 8;
        let e = data.get(at..at + 8).ok_or_else(|| anyhow!("message {i} lies outside its bank"))?;
        let key = seed.wrapping_mul(765).wrapping_mul(i as u32 + 1) & 0xFFFF;
        let key = key | key << 16;
        let offset = (u32::from_le_bytes([e[0], e[1], e[2], e[3]]) ^ key) as usize;
        let length = (u32::from_le_bytes([e[4], e[5], e[6], e[7]]) ^ key) as usize;
        let raw = data.get(offset..offset + length * 2).ok_or_else(|| anyhow!("message {i}'s text lies outside its bank"))?;
        let mut k = ((i as u32 + 1).wrapping_mul(596_947) & 0xFFFF) as u16;
        let s = raw
            .chunks_exact(2)
            .map(|p| {
                let c = u16::from_le_bytes([p[0], p[1]]) ^ k;
                k = k.wrapping_add(18_749);
                c
            })
            .collect();
        out.push(s);
    }
    Ok(out)
}

/// A bank's strings as text.
pub fn bank_text(data: &[u8]) -> Result<Vec<String>> {
    Ok(bank(data)?.iter().map(|s| decode(s)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters() {
        assert_eq!(char_of(0x12B), 'A');
        assert_eq!(char_of(0x145), 'a');
        assert_eq!(char_of(0x121), '0');
        assert_eq!(char_of(0x1DE), ' ');
        assert_eq!(char_of(0x1BB), '♂');
        assert_eq!(code_of('é'), Some(0x188));
        assert_eq!(decode(&[0x12B, 0x145, 0xE000, 0x121, 0xFFFF, 0x12B]), "Aa 0");
    }

    #[test]
    fn packed_names() {
        // "Ab" packed: 9-bit codes 0x12B, 0x146, then the end mark 0x1FF.
        let codes = [0x12Bu32, 0x146, 0x1FF];
        let mut bits: u64 = 0;
        for (k, c) in codes.iter().enumerate() {
            bits |= (*c as u64) << (9 * k);
        }
        let words: Vec<u16> = (0..2).map(|w| ((bits >> (15 * w)) & 0x7FFF) as u16).collect();
        let mut s = vec![CHAR_COMPRESSED_MARK];
        s.extend(words);
        assert_eq!(decode(&s), "Ab");
    }

    #[test]
    fn bank_round_trip() {
        // One entry "Hi" in a bank with seed 0x1234, encrypted the way the game decrypts it.
        let seed = 0x1234u32;
        let text = [0x132u16, 0x14D, 0xFFFF];
        let key = (seed * 765) & 0xFFFF;
        let key = key | key << 16;
        let mut data = vec![1, 0, 0x34, 0x12];
        data.extend_from_slice(&(12u32 ^ key).to_le_bytes());
        data.extend_from_slice(&(3u32 ^ key).to_le_bytes());
        let mut k = (596_947u32 & 0xFFFF) as u16;
        for c in text {
            data.extend_from_slice(&(c ^ k).to_le_bytes());
            k = k.wrapping_add(18_749);
        }
        assert_eq!(bank_text(&data).unwrap(), vec!["Hi".to_string()]);
    }
}
