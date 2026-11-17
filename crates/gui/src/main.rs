//! `battlesim-gui`: the desktop app. `battlesim-gui watch ...` opens straight into watching one
//! run (what `battlesim replay --watch` starts).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bundle;
mod charts;
mod compare;
mod export;
mod form;
mod graphics;
mod issues;
mod issues_screen;
mod library;
mod mon_edit;
mod prefs;
mod presets;
mod replays;
mod reset_times;
mod report;
mod sprites;
mod theme;
mod trainer_art;
mod variants;
mod viewer;

use sim::driver::RngMode;
use std::path::PathBuf;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    // wgpu first (DirectX 12 on Windows, on the high-performance GPU); OpenGL only if wgpu can't
    // start, since Intel's OpenGL driver has crashed the app mid-session.
    match launch(&args, eframe::Renderer::Wgpu) {
        Err(eframe::Error::Wgpu(e)) => {
            eprintln!("wgpu couldn't start ({e}); falling back to OpenGL");
            launch(&args, eframe::Renderer::Glow)
        }
        result => result,
    }
}

fn launch(args: &[String], renderer: eframe::Renderer) -> eframe::Result {
    let paths = app::PathOverrides {
        rom: arg(args, "--rom").map(PathBuf::from),
        sym: arg(args, "--sym").map(PathBuf::from),
        boot_rom: arg(args, "--boot-rom").map(PathBuf::from),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_title(concat!("Battle Simulator v", env!("CARGO_PKG_VERSION")))
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/porygon-z.png")).expect("bundled icon is a valid PNG")),
        renderer,
        ..Default::default()
    };
    if args.get(1).map(String::as_str) == Some("watch") {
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
    eframe::run_native(
        "Battle Simulator",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::with_files(paths, state, strategy)))
        }),
    )
}
