#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod engine;
mod icons;
mod input;
mod listeners;
mod sound;
mod theme;

use app::StealthClickerApp;
use config::AppConfig;

fn load_app_icon() -> Option<egui::IconData> {
    let icon_bytes = include_bytes!("../../assets/icon.png");
    let img = image::load_from_memory(icon_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let config = AppConfig::load();
    let initial_title = config.window_title();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1020.0, 650.0])
        .with_min_inner_size([920.0, 610.0])
        .with_title(initial_title);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Stealth Clicker Pro",
        options,
        Box::new(move |cc| Ok(Box::new(StealthClickerApp::new(cc, config)))),
    )
}
