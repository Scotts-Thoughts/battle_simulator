//! The Generation 3 English text encoding (pokeemerald `charmap.txt`), for names in the ROM and RAM.

/// The terminator.
pub const EOS: u8 = 0xFF;

/// Decode one byte for display. Control codes and unknown bytes come back as `None`.
pub fn decode_char(b: u8) -> Option<char> {
    Some(match b {
        0x00 => ' ',
        0x06 => 'É',
        0x1B => 'é',
        0x2D => '&',
        0x2E => '+',
        0x35 => '=',
        0x36 => ';',
        0x5B => '%',
        0x5C => '(',
        0x5D => ')',
        0x85 => '<',
        0x86 => '>',
        0xA1..=0xAA => (b'0' + (b - 0xA1)) as char,
        0xAB => '!',
        0xAC => '?',
        0xAD => '.',
        0xAE => '-',
        0xB0 => '…',
        0xB1 => '“',
        0xB2 => '”',
        0xB3 => '‘',
        0xB4 => '\'',
        0xB5 => '♂',
        0xB6 => '♀',
        0xB8 => ',',
        0xB9 => '×',
        0xBA => '/',
        0xBB..=0xD4 => (b'A' + (b - 0xBB)) as char,
        0xD5..=0xEE => (b'a' + (b - 0xD5)) as char,
        0xF0 => ':',
        _ => return None,
    })
}

/// Decode an `EOS`-terminated string.
pub fn decode(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in bytes.iter().take_while(|&&b| b != EOS) {
        match b {
            // The "PKMN" ligatures (`{PK}{MN}` in pokeemerald's charmap): Emerald's
            // "{PKMN} TRAINER" class (Steven, May, Brendan, Wally).
            0x53 => s.push_str("PK"),
            0x54 => s.push_str("MN"),
            _ => s.push(decode_char(b).unwrap_or('?')),
        }
    }
    s
}

/// Encode plain text (letters, digits, space and common punctuation), without a terminator.
pub fn encode(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| match c {
            'A'..='Z' => 0xBB + (c as u8 - b'A'),
            'a'..='z' => 0xD5 + (c as u8 - b'a'),
            '0'..='9' => 0xA1 + (c as u8 - b'0'),
            '!' => 0xAB,
            '?' => 0xAC,
            '.' => 0xAD,
            '-' => 0xAE,
            '\'' => 0xB4,
            '♂' => 0xB5,
            '♀' => 0xB6,
            ',' => 0xB8,
            '/' => 0xBA,
            ':' => 0xF0,
            'é' => 0x1B,
            _ => 0x00,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let e = encode("POKé BALL 12!");
        assert_eq!(decode(&[e.as_slice(), &[EOS, 0xBB]].concat()), "POKé BALL 12!");
        assert_eq!(decode(&[0xC2, 0xC9, 0xC7, 0xBF, 0xFF]), "HOME");
    }
}
