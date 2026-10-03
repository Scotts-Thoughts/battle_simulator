//! The English text encoding (pokecrystal `charmap.asm`), for names in the ROM and text on screen.

/// Decode one byte for display. Unprintable control codes come back as `None`.
pub fn decode_char(b: u8) -> Option<&'static str> {
    Some(match b {
        0x7f => " ",
        0x80..=0x99 => &"ABCDEFGHIJKLMNOPQRSTUVWXYZ"[(b - 0x80) as usize..(b - 0x80) as usize + 1],
        0x9a => "(",
        0x9b => ")",
        0x9c => ":",
        0x9d => ";",
        0x9e => "[",
        0x9f => "]",
        0xa0..=0xb9 => &"abcdefghijklmnopqrstuvwxyz"[(b - 0xa0) as usize..(b - 0xa0) as usize + 1],
        0xc0 => "Ä",
        0xc1 => "Ö",
        0xc2 => "Ü",
        0xc3 => "ä",
        0xc4 => "ö",
        0xc5 => "ü",
        0xd0 => "'d",
        0xd1 => "'l",
        0xd2 => "'m",
        0xd3 => "'r",
        0xd4 => "'s",
        0xd5 => "'t",
        0xd6 => "'v",
        0xdf => "←",
        0xe0 => "'",
        0xe1 => "PK",
        0xe2 => "MN",
        0xe3 => "-",
        0xe6 => "?",
        0xe7 => "!",
        0xe8 => ".",
        0xe9 => "&",
        0xea => "é",
        0xeb => "→",
        0xec => "▷",
        0xed => "▶",
        0xee => "▼",
        0xef => "♂",
        0xf0 => "¥",
        0xf1 => "×",
        0xf2 => ".",
        0xf3 => "/",
        0xf4 => ",",
        0xf5 => "♀",
        0xf6..=0xff => &"0123456789"[(b - 0xf6) as usize..(b - 0xf6) as usize + 1],
        0x54 => "POKé",
        0x4a => "PKMN",
        0x25 => "%",
        0x1f => "¯",
        0x6e => "′",
        0x6f => "″",
        0x72 => "“",
        0x73 => "”",
        0x74 => "·",
        0x75 => "…",
        0x79 => "┌",
        0x7a => "─",
        0x7b => "┐",
        0x7c => "│",
        0x7d => "└",
        0x7e => "┘",
        0x60 => "■",
        0x61 => "▲",
        _ => return None,
    })
}

/// Decode a `@`-terminated (0x50) name.
pub fn decode_name(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in bytes {
        if b == 0x50 {
            break;
        }
        s.push_str(decode_char(b).unwrap_or("?"));
    }
    s
}

/// Decode one row of on-screen tiles; tiles that are not text become spaces.
pub fn decode_screen_row(tiles: &[u8]) -> String {
    tiles.iter().map(|&b| decode_char(b).filter(|s| s.chars().count() == 1).unwrap_or(" ")).collect()
}

/// Encode plain text into tile bytes (letters, digits, space and common punctuation).
pub fn encode(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| match c {
            'A'..='Z' => 0x80 + (c as u8 - b'A'),
            'a'..='z' => 0xa0 + (c as u8 - b'a'),
            '0'..='9' => 0xf6 + (c as u8 - b'0'),
            ' ' => 0x7f,
            '(' => 0x9a,
            ')' => 0x9b,
            ':' => 0x9c,
            '-' => 0xe3,
            '?' => 0xe6,
            '!' => 0xe7,
            '.' => 0xe8,
            '/' => 0xf3,
            ',' => 0xf4,
            '\'' => 0xe0,
            '▶' => 0xed,
            _ => 0x7f,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let bytes = encode("FIGHT PKMN 123");
        assert_eq!(decode_screen_row(&bytes), "FIGHT PKMN 123");
        assert_eq!(decode_name(&[0x91, 0x84, 0x83, 0x50, 0x80]), "RED");
    }
}
