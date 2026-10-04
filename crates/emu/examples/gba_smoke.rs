//! Boot a Game Boy Advance ROM headless and report speed and determinism (development check).
use emu::gba::{Gba, GbaMem};
use emu::Buttons;

fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("ROM path");
    let rom = emu::read_file(&path)?;
    println!("ROM {} bytes, crc32 {:08x}", rom.len(), emu::gba::crc32(&rom));
    let mut g = Gba::new(&rom)?;
    let t = std::time::Instant::now();
    for f in 0..3000u32 {
        let b = if f > 600 && f % 40 < 4 { Buttons::A } else if f % 40 == 20 { Buttons::START } else { Buttons::NONE };
        g.run_frame(b);
    }
    let dt = t.elapsed().as_secs_f64();
    println!("rendering off: 3000 frames in {:.2}s = {:.0} fps", dt, 3000.0 / dt);
    g.set_rendering(true);
    let t = std::time::Instant::now();
    for _ in 0..1000 {
        g.run_frame(Buttons::NONE);
    }
    let dt = t.elapsed().as_secs_f64();
    println!("rendering on: 1000 frames in {:.2}s = {:.0} fps", dt, 1000.0 / dt);
    let nonblack = g.frame_pixels().iter().filter(|&&p| p & 0xFFFFFF != 0).count();
    println!("non-black pixels in last frame: {nonblack}");
    g.set_rendering(false);
    let t = std::time::Instant::now();
    let s = g.save_state();
    println!("state {} bytes, saved in {:?}", s.len(), t.elapsed());
    let info = emu::gba::state_info(&s).unwrap();
    println!("state info {:?}", info);
    let run = |g: &mut Gba| {
        for f in 0..500u32 {
            g.run_frame(if f % 30 < 3 { Buttons::A } else { Buttons::NONE });
        }
        (g.ewram().to_vec(), g.iwram().to_vec())
    };
    let t = std::time::Instant::now();
    g.restore(&s);
    println!("restored in {:?}", t.elapsed());
    let a = run(&mut g);
    g.restore(&s);
    let b = run(&mut g);
    println!("deterministic replay: {}", a == b);
    println!("u32 at 0x03005d80 (gRngValue in Emerald v1.6.0): {:08x}", g.read_u32(0x0300_5d80));
    Ok(())
}
