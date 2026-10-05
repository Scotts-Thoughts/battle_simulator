//! Development check: does creating and dropping melonDS cores leak memory? Creates a core, runs
//! a few frames, drops it, over and over, printing the process's private memory.
//! `nds_leak ROM main|threads|keep ITERATIONS` — `main`: every core on the main thread; `threads`:
//! every core on a new thread that then ends; `keep`: one core, restored from a state each time.
use emu::Buttons;
use emu::nds::Nds;

#[repr(C)]
#[derive(Default)]
struct ProcessMemoryCountersEx {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
}

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn K32GetProcessMemoryInfo(process: isize, counters: *mut ProcessMemoryCountersEx, cb: u32) -> i32;
}

fn private_mb() -> usize {
    let mut c = ProcessMemoryCountersEx { cb: std::mem::size_of::<ProcessMemoryCountersEx>() as u32, ..Default::default() };
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    c.private_usage >> 20
}

fn cycle(rom: &[u8]) {
    let mut n = Nds::new(rom, &[]).unwrap();
    for _ in 0..60 {
        n.run_frame(Buttons::NONE);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rom = std::fs::read(&args[1]).unwrap();
    let mode = args[2].as_str();
    let iterations: usize = args[3].parse().unwrap();
    println!("start: {} MB", private_mb());
    let mut keep = (mode == "keep").then(|| {
        let mut n = Nds::new(&rom, &[]).unwrap();
        for _ in 0..60 {
            n.run_frame(Buttons::NONE);
        }
        let s = n.save_state();
        (n, s)
    });
    for i in 1..=iterations {
        match mode {
            "main" => cycle(&rom),
            "threads" => std::thread::scope(|sc| {
                sc.spawn(|| cycle(&rom));
            }),
            _ => {
                let (n, s) = keep.as_mut().unwrap();
                n.restore(s);
                for _ in 0..60 {
                    n.run_frame(Buttons::NONE);
                }
            }
        }
        if i % 5 == 0 {
            println!("after {i}: {} MB", private_mb());
        }
    }
}
