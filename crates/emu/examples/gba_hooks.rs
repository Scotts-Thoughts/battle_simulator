//! Check the code hooks (development check): `gba_hooks ROM RANDOM_ADDR RNG_VALUE_ADDR`.
//! A record hook on `Random` must fire and leave the run identical to an unhooked one; a reseed
//! hook must change what `Random` returns, the same way for the same seed.
use emu::Buttons;
use emu::gba::{Gba, GbaMem, HookKind};

fn hex(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).expect("hex address")
}

fn play(g: &mut Gba, frames: u32) -> (Vec<u8>, Vec<u8>) {
    for f in 0..frames {
        let b = if f > 600 && f % 40 < 4 { Buttons::A } else if f % 40 == 20 { Buttons::START } else { Buttons::NONE };
        g.run_frame(b);
    }
    (g.ewram().to_vec(), g.iwram().to_vec())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let rom = emu::read_file(&args[1])?;
    let random = hex(&args[2]);
    let rng_value = hex(&args[3]);

    let mut plain = Gba::new(&rom)?;
    let a = play(&mut plain, 2000);

    let mut hooked = Gba::new(&rom)?;
    hooked.add_hook(random, HookKind::Record)?;
    let t = std::time::Instant::now();
    let b = play(&mut hooked, 2000);
    let hits = hooked.take_hits();
    println!("record hook: {} hits in {:?}; RAM identical to the unhooked run: {}", hits.len(), t.elapsed(), a == b);
    if let Some(h) = hits.last() {
        println!("last hit at pc {:08x}, gRngValue then {:08x}, now {:08x}", h.registers[15], h.ram.read_u32(rng_value), hooked.read_u32(rng_value));
    }

    let state = plain.save_state();
    let mut reseeded = Gba::new(&rom)?;
    reseeded.load_state(&state)?;
    reseeded.add_hook(random, HookKind::Reseed(rng_value))?;
    let mut outs = vec![];
    for seed in [1u64, 2, 1] {
        reseeded.restore(&state);
        reseeded.seed_hooks(seed);
        play(&mut reseeded, 300);
        outs.push(reseeded.read_u32(rng_value));
    }
    plain.restore(&state);
    play(&mut plain, 300);
    println!(
        "reseed hook: seed 1 -> {:08x}, seed 2 -> {:08x}, seed 1 again -> {:08x}; unhooked -> {:08x}",
        outs[0],
        outs[1],
        outs[2],
        plain.read_u32(rng_value)
    );
    reseeded.clear_hooks();
    reseeded.restore(&state);
    play(&mut reseeded, 300);
    println!("after clear_hooks: {:08x} (matches unhooked: {})", reseeded.read_u32(rng_value), reseeded.read_u32(rng_value) == plain.read_u32(rng_value));
    Ok(())
}
