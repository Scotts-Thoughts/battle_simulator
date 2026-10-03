//! `battlesim-gui`: the desktop app. `battlesim-gui watch ...` opens straight into watching one
//! run (what `battlesim replay --watch` starts).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod charts;
mod form;
mod prefs;
mod theme;
mod viewer;

use sim::driver::RngMode;
use sim::game::GamePaths;
use std::path::PathBuf;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let mut paths = GamePaths::default();
    if let Some(p) = arg(&args, "--rom") {
        paths.rom = p.into();
    }
    if let Some(p) = arg(&args, "--sym") {
        paths.sym = p.into();
    }
    if let Some(p) = arg(&args, "--boot-rom") {
        paths.boot_rom = p.into();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_title("Battle Simulator")
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/porygon-z.png")).expect("bundled icon is a valid PNG")),
        ..Default::default()
    };
    if args.get(1).map(String::as_str) == Some("watch") {
        let state: PathBuf = arg(&args, "--state").unwrap_or_default().into();
        let strategy: PathBuf = arg(&args, "--strategy").unwrap_or_default().into();
        let seed = arg(&args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
        let index = arg(&args, "--index").and_then(|s| s.parse().ok()).unwrap_or(0);
        let mode = match arg(&args, "--mode").as_deref() {
            Some("ideal") => RngMode::Ideal,
            _ => RngMode::Authentic,
        };
        let turbo = args.iter().any(|a| a == "--turbo");
        let turn = arg(&args, "--turn").and_then(|s| s.parse().ok());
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
    let state = arg(&args, "--state").map(PathBuf::from);
    let strategy = arg(&args, "--strategy").map(PathBuf::from);
    eframe::run_native(
        "Battle Simulator",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::with_files(paths, state, strategy)))
        }),
    )
}
