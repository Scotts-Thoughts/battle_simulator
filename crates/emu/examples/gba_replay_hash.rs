//! Play a Game Boy Advance `.replay` written by the simulator on this crate's mGBA and print a
//! hash of RAM every 1000 frames and at the end (development check): `gba_replay_hash ROM REPLAY`.
//! The same hashes from Super Shuckie's own mGBA wrapper mean the replay plays out the same there.
use emu::Buttons;
use emu::gba::Gba;

fn varint(b: &[u8], i: &mut usize) -> u64 {
    let n = b[*i] as usize;
    *i += 1;
    let mut v = [0u8; 8];
    v[..n].copy_from_slice(&b[*i..*i + n]);
    *i += n;
    u64::from_le_bytes(v)
}

fn bytes<'a>(b: &'a [u8], i: &mut usize) -> &'a [u8] {
    let n = varint(b, i) as usize;
    let s = &b[*i..*i + n];
    *i += n;
    s
}

fn fnv(parts: &[&[u8]]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for p in parts {
        for &x in *p {
            h ^= x as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

/// The simulator's button mask for a GBA key word (the inverse of `Buttons::to_gba_keys`).
fn buttons(keys: u16) -> Buttons {
    let order = [Buttons::A, Buttons::B, Buttons::SELECT, Buttons::START, Buttons::RIGHT, Buttons::LEFT, Buttons::UP, Buttons::DOWN, Buttons::R, Buttons::L];
    Buttons(order.iter().enumerate().filter(|(k, _)| keys & (1 << k) != 0).fold(0, |acc, (_, b)| acc | b.0))
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rom = emu::read_file(&args[1])?;
    let rep = std::fs::read(&args[2])?;
    let mut i = 2048;
    assert_eq!(rep[i], 0xF0, "keyframe first");
    i += 1;
    let input = bytes(&rep, &mut i);
    let mut keys = u16::from_le_bytes([input[0], input[1]]);
    i += 2;
    varint(&rep, &mut i);
    varint(&rep, &mut i);
    varint(&rep, &mut i);
    let state = bytes(&rep, &mut i).to_vec();
    let mut g = Gba::new(&rom)?;
    g.load_state(&state)?;
    let mut frames = 0u64;
    while i < rep.len() {
        match rep[i] {
            0x80 => {
                i += 1;
                varint(&rep, &mut i);
                g.run_frame(buttons(keys));
                frames += 1;
                if frames.is_multiple_of(1000) {
                    println!("frame {frames}: {:016x}", fnv(&[g.ewram(), g.iwram()]));
                }
            }
            0x82 => {
                keys = u16::from_le_bytes([rep[i + 1], rep[i + 2]]);
                i += 3;
            }
            op => anyhow::bail!("unexpected packet {op:#x} at {i}"),
        }
    }
    println!("end, frame {frames}: {:016x}", fnv(&[g.ewram(), g.iwram()]));
    Ok(())
}
