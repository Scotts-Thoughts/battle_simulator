//! Development check: find SameBoy's divider in a save state and move it.
use emu::{Buttons, Emulator};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rom = emu::read_file(&args[1])?;
    let boot = emu::read_file(emu::DEFAULT_BOOT_ROM_PATH)?;
    let state = emu::read_file(&args[2])?;
    let mut e = Emulator::new(&rom, &boot);
    e.load_state(&state)?;
    println!("div counter {:04x?}", e.div_counter());
    for v in [0x0003u16, 0x1233, 0xfff3] {
        println!("set {v:04x}: {}", e.set_div_counter(v));
        println!("  now {:04x?}", e.div_counter());
        e.run_frame(Buttons::NONE);
        println!("  after a frame {:04x?}", e.div_counter());
    }
    Ok(())
}
