//! `battlesim-gui`: the desktop app. `battlesim-gui watch ...` opens straight into watching one
//! run (what `battlesim replay --watch` starts). `battlesim-gui <file>` opens a file as if it were
//! dropped on the window: double-clicking a `.battlesim` bundle starts it that way (`file_assoc`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bundle;
mod charts;
mod compare;
mod export;
mod file_assoc;
mod form;
mod graphics;
mod issues;
mod issues_screen;
mod library;
mod mon_edit;
mod new_battle;
mod prefs;
mod presets;
mod replays;
mod reset_times;
mod router_link;
mod report;
mod sprites;
mod storage;
mod theme;
mod trainer_art;
mod updater;
mod updates_screen;
mod variants;
mod video;
mod viewer;

use sim::driver::RngMode;
use std::path::PathBuf;

/// The smallest the window can be made, in points.
const MIN_WINDOW: [f32; 2] = [1100.0, 600.0];

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    // wgpu on Vulkan alone first. Asked for every backend it starts them all and then draws
    // with Vulkan anyway (the first one it lists), and looking over DirectX 12's adapters put
    // about half a second on every launch before the window showed. Without Vulkan, whatever
    // wgpu finds (DirectX 12); OpenGL only if wgpu can't start at all, since Intel's OpenGL
    // driver has crashed the app mid-session.
    for backends in [wgpu::Backends::VULKAN, wgpu::Backends::all()] {
        match launch(&args, eframe::Renderer::Wgpu, backends) {
            Err(eframe::Error::Wgpu(e)) => eprintln!("wgpu couldn't start on {backends:?} ({e})"),
            result => return result,
        }
    }
    launch(&args, eframe::Renderer::Glow, wgpu::Backends::all())
}

fn launch(args: &[String], renderer: eframe::Renderer, backends: wgpu::Backends) -> eframe::Result {
    // WGPU_BACKEND, when set, still picks the backend.
    let mut wgpu_setup = eframe::egui_wgpu::WgpuSetupCreateNew::default();
    wgpu_setup.instance_descriptor.backends = wgpu::Backends::from_env().unwrap_or(backends);
    let paths = app::PathOverrides {
        rom: arg(args, "--rom").map(PathBuf::from),
        sym: arg(args, "--sym").map(PathBuf::from),
        boot_rom: arg(args, "--boot-rom").map(PathBuf::from),
    };
    let watch = args.get(1).map(String::as_str) == Some("watch");
    // Where the window was and how big, when it was last closed: it opens there again (eframe
    // keeps it on a monitor that's still connected, and remembers maximized). Saved on close and
    // every 30 s while it moves. A watch window keeps its own, so it doesn't move the main one.
    let window_file = prefs::dir().map(|d| d.join(if watch { "watch-window.ron" } else { "window.ron" }));
    let options = eframe::NativeOptions {
        persistence_path: window_file,
        // The size only before the first launch, or with the window file gone.
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 860.0])
            // Narrower, rows that can't shrink (your Pokémon's moves on 2 Configure, the level
            // test on 4 Test) no longer fit; lower, the rail's items overlap. A window remembered
            // smaller opens at this size. To see every screen at a size: SNAPSHOT_SIZES=1100x600
            // with the snapshots test (app.rs).
            .with_min_inner_size(MIN_WINDOW)
            .with_title(concat!("Battle Simulator v", env!("CARGO_PKG_VERSION")))
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/porygon-z.png")).expect("bundled icon is a valid PNG")),
        renderer,
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration { wgpu_setup: wgpu_setup.into(), ..Default::default() },
        ..Default::default()
    };
    if watch {
        let state: PathBuf = arg(args, "--state").unwrap_or_default().into();
        let strategy: PathBuf = arg(args, "--strategy").unwrap_or_default().into();
        let seed = arg(args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
        let index = arg(args, "--index").and_then(|s| s.parse().ok()).unwrap_or(0);
        let mode = match arg(args, "--mode").as_deref() {
            Some("ideal") => RngMode::Ideal,
            Some("parity") => RngMode::Parity,
            _ => RngMode::Authentic,
        };
        let turbo = args.iter().any(|a| a == "--turbo");
        let turn = arg(args, "--turn").and_then(|s| s.parse().ok());
        return eframe::run_native(
            "Battle Simulator",
            options,
            Box::new(move |cc| {
                theme::apply(&cc.egui_ctx);
                app::App::watch(paths, state, strategy, seed, index, mode, turbo, turn, &cc.egui_ctx)
                    .map(|a| Box::new(a) as Box<dyn eframe::App>)
                    .map_err(|e| format!("{e:#}").into())
            }),
        );
    }
    let state = arg(args, "--state").map(PathBuf::from);
    let strategy = arg(args, "--strategy").map(PathBuf::from);
    // A file to open (Windows passes the double-clicked one): the first argument that isn't an
    // option or an option's value.
    let open = args.get(1).filter(|a| !a.starts_with('-')).map(PathBuf::from);
    file_assoc::register_if_missing();
    eframe::run_native(
        "Battle Simulator",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            let mut app = app::App::with_files(paths, state, strategy);
            app.listen_for_router(&cc.egui_ctx);
            if let Some(p) = open {
                app.open_file(p);
            }
            Ok(Box::new(app))
        }),
    )
}
