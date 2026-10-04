//! Render a save state's screen to a PNG (development check): `screenshot STATE OUT.png [FRAMES]`.
//! Runs FRAMES frames (default 2) with rendering on, then writes the last one.
use sim::game::{Game, GamePaths};
use std::io::Write;

fn crc32(data: &[u8]) -> u32 {
    emu::gba::crc32(data)
}

fn png(width: u32, height: u32, argb: &[u32]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((width * height * 3 + height) as usize);
    for y in 0..height {
        raw.push(0); // filter: none
        for x in 0..width {
            let p = argb[(y * width + x) as usize];
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
    }
    // zlib with stored (uncompressed) blocks.
    let mut z = vec![0x78, 0x01];
    for (i, block) in raw.chunks(65535).enumerate() {
        let last = (i + 1) * 65535 >= raw.len();
        z.push(last as u8);
        z.extend_from_slice(&(block.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(block.len() as u16)).to_le_bytes());
        z.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = kind.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let state = std::fs::read(&args[1])?;
    let frames: u32 = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(2);
    let game = Game::load(&GamePaths::resolve(None, None, None, None, Some(&state))?)?;
    let kind = game.backend.machine_kind_for_state(&state)?;
    let mut m = game.machine(kind)?;
    game.backend.load_state(m.as_mut(), &state)?;
    m.set_rendering(true);
    for _ in 0..frames {
        m.run_frame(emu::Buttons::NONE);
    }
    let (w, h) = m.frame_dimensions();
    std::fs::File::create(&args[2])?.write_all(&png(w as u32, h as u32, m.frame_pixels()))?;
    println!("wrote {} ({w}x{h})", args[2]);
    Ok(())
}
