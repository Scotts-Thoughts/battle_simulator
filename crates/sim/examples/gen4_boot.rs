//! Development check for Generation 4 fixtures: power on (with a battery save or none), press A in
//! pulses as `fixture` does (B once the field map is up), and every N frames print the field's
//! state and write the screen to OUT_DIR/frame-F.png.
//! `gen4_boot platinum|heartgold SAV|- FRAMES EVERY OUT_DIR [BUTTONS]` (BUTTONS: a string of
//! letters pressed in turn, one per pulse, e.g. `AAS` for A, A, START; default `A`; `AAS@73:B`
//! switches to `B` once overlay 73 is loaded; `T` touches the Poké Ball in the middle, `Y` the YES button, `t` the bottom right).
use emu::Buttons;
use emu::nds::{Nds, NdsMem};
use sim::game::{GameKind, GamePaths};
use std::io::Write;

fn png(width: u32, height: u32, argb: &[u32]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((width * height * 3 + height) as usize);
    for y in 0..height {
        raw.push(0);
        for x in 0..width {
            let p = argb[(y * width + x) as usize];
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
    }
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
        out.extend_from_slice(&emu::gba::crc32(&c).to_be_bytes());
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
    let kind = if args[1] == "platinum" { GameKind::Platinum } else { GameKind::HeartGold };
    let sav = if args[2] == "-" { Vec::new() } else { std::fs::read(&args[2])? };
    let frames: u64 = args[3].parse()?;
    let every: u64 = args[4].parse()?;
    let out = std::path::PathBuf::from(&args[5]);
    let spec = args.get(6).cloned().unwrap_or("A".into());
    let (first, then) = match spec.split_once('@') {
        Some((a, rest)) => {
            let (ov, b) = rest.split_once(':').expect("OVERLAY:BUTTONS after @");
            (a.to_string(), Some((ov.parse::<u32>()?, b.to_string())))
        }
        None => (spec.clone(), None),
    };
    let mut buttons: Vec<char> = first.chars().collect();
    let mut switched = false;
    std::fs::create_dir_all(&out)?;
    let paths = GamePaths::for_game(kind);
    let rom = std::fs::read(&paths.rom)?;
    let syms = gen4::Syms::load(&paths.sym)?;
    let version = if kind == GameKind::Platinum { gen4::Version::Platinum } else { gen4::Version::HeartGold };
    let a = gen4::Addrs::resolve(&syms, version)?;
    let mut n = Nds::new(&rom, &sav)?;
    n.set_rendering(true);
    let mut field = false;
    for f in 0..frames {
        let fs = n.read_u32(a.field_system);
        let pm = if n.is_ram(fs) { n.read_u32(fs) } else { 0 };
        let (parent, child) = if n.is_ram(pm) { (n.read_u32(pm), n.read_u32(pm + 4)) } else { (0, 0) };
        let task = if n.is_ram(fs) { n.read_u32(fs + 0x10) } else { 0 };
        if n.is_ram(parent) {
            field = true;
        }
        if let Some((ov, b)) = &then
            && !switched
            && (0..24).any(|i| n.read_u32(a.overlay_table + i * 8) == *ov && n.read_u32(a.overlay_table + i * 8 + 4) != 0)
        {
            println!("frame {f}: overlay {ov} loaded, pressing {b} from now on");
            buttons = b.chars().collect();
            switched = true;
        }
        if f % every == 0 {
            let loaded: Vec<u32> = (0..24).filter(|&i| n.read_u32(a.overlay_table + i * 8 + 4) != 0).map(|i| n.read_u32(a.overlay_table + i * 8)).collect();
            println!("frame {f:>6}: fs {fs:#x} parent {parent:#x} child {child:#x} task {task:#x} overlays {loaded:?}");
            std::fs::File::create(out.join(format!("frame-{f:06}.png")))?.write_all(&png(256, 384, n.frame_pixels()))?;
        }
        let pulse = (f / 8) as usize;
        let b = match if field { 'B' } else { buttons[pulse % buttons.len()] } {
            'A' => Buttons::A,
            'B' => Buttons::B,
            'S' => Buttons::START,
            'U' => Buttons::UP,
            'D' => Buttons::DOWN,
            'L' => Buttons::LEFT,
            'R' => Buttons::RIGHT,
            'T' => Buttons::touch(128, 100),
            'Y' => Buttons::touch(120, 80),
            't' => Buttons::touch(215, 172),
            _ => Buttons::NONE,
        };
        n.run_frame(if f % 8 < 4 { b } else { Buttons::NONE });
    }
    Ok(())
}
