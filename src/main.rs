//! Desktop entry point for Flipoxide.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod engine;
mod notifications;
#[cfg(test)]
mod smoke;
mod state;
mod theme;
mod ui;
#[cfg(windows)]
mod windows;

fn app_icon() -> image::ImageResult<eframe::egui::IconData> {
    let icon = image::load_from_memory_with_format(
        include_bytes!("../assets/flipoxide.ico"),
        image::ImageFormat::Ico,
    )?
    .into_rgba8();
    Ok(eframe::egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    })
}

fn main() -> eframe::Result {
    let settings = state::persistence::load();
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_transparent(!cfg!(windows))
        .with_inner_size([1120., 720.])
        .with_min_inner_size([350., 420.])
        .with_fullscreen(settings.behavior.fullscreen);
    match app_icon() {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(error) => eprintln!("Cannot load the window icon: {error}"),
    }
    if settings.behavior.top {
        viewport = viewport.with_always_on_top();
    }
    if let Some([x, y, w, h]) = settings.bounds.filter(|_| settings.behavior.remember) {
        viewport = viewport
            .with_position([x, y])
            .with_inner_size([w.clamp(350., 16384.), h.clamp(420., 16384.)]);
    }
    let options = eframe::NativeOptions {
        viewport,
        #[cfg(windows)]
        wgpu_options: windows::graphics(),
        ..Default::default()
    };
    eframe::run_native(
        "Flipoxide",
        options,
        Box::new(move |cc| Ok(Box::new(app::Flipoxide::new(&cc.egui_ctx, settings)))),
    )
}
