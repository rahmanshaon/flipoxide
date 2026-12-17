//! Desktop shell and navigation.
use crate::ui::components::tab_bar::{self, Tab};
use eframe::egui;

/// State shared by all seven views.
#[derive(Default)]
pub struct Flipoxide {
    tab: Tab,
}

impl eframe::App for Flipoxide {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("navigation").show(ctx, |ui| {
            if let Some(tab) = tab_bar::show(ui, self.tab) {
                self.tab = tab;
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.tab == Tab::Settings {
                for (i, name) in crate::theme::presets::NAMES.iter().take(8).enumerate() {
                    let palette = crate::theme::presets::preset(i);
                    if ui
                        .button(*name)
                        .on_hover_text(format!("Digit contrast {:.1} to 1", palette.contrast()))
                        .clicked()
                    {
                        palette.apply(ctx);
                    }
                }
            } else {
                ui.centered_and_justified(|ui| ui.heading(self.tab.name()));
            }
        });
    }
}
