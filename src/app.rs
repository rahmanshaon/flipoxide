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
            ui.centered_and_justified(|ui| ui.heading(self.tab.name()));
        });
    }
}
