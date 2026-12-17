//! Desktop entry point for Flipoxide.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod engine;
mod state;
mod theme;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_transparent(true)
            .with_inner_size([1120., 720.])
            .with_min_inner_size([350., 420.]),
        ..Default::default()
    };
    eframe::run_native(
        "Flipoxide",
        options,
        Box::new(|cc| {
            Ok(Box::new(app::Flipoxide::new(
                &cc.egui_ctx,
                state::persistence::load(),
            )))
        }),
    )
}
