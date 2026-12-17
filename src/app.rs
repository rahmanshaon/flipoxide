//! Desktop shell and navigation.
use crate::{
    state::{persistence, settings::Settings},
    ui::components::tab_bar::{self, Tab},
};
use eframe::egui;

/// State shared by all seven views.
pub struct Flipoxide {
    tab: Tab,
    settings: Settings,
    saved: Settings,
}

impl Flipoxide {
    /// Set up the UI with the last saved preferences.
    pub fn new(ctx: &egui::Context, settings: Settings) -> Self {
        settings.palette().apply(ctx);
        Self {
            tab: settings.behavior.start,
            saved: settings.clone(),
            settings,
        }
    }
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
                for (i, name) in crate::theme::presets::NAMES.iter().enumerate() {
                    if ui
                        .selectable_label(self.settings.theme.index == i, *name)
                        .on_hover_text(format!(
                            "Digit contrast {:.1} to 1",
                            self.settings.palette().contrast()
                        ))
                        .clicked()
                    {
                        self.settings.theme.index = i;
                    }
                }
            } else {
                ui.centered_and_justified(|ui| ui.heading(self.tab.name()));
            }
        });
        if self.settings != self.saved {
            self.settings.palette().apply(ctx);
            if let Err(err) =
                persistence::path().and_then(|p| persistence::write(&p, &self.settings))
            {
                eprintln!("Unable to save preferences: {err}");
            }
            self.saved = self.settings.clone();
        }
    }
}
