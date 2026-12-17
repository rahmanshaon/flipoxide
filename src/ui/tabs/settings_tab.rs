//! Searchable preference sections and a live flip preview.
use crate::{
    audio::{Audio, TONES},
    state::settings::Settings,
    ui::components::{
        card_panel,
        flip_group::{self, Part},
    },
};
use chrono::{Local, Timelike};
use eframe::egui::{self, Ui};

/// Transient preference editor state.
#[derive(Default)]
pub struct Preferences {
    query: String,
}

fn choices(ui: &mut Ui, title: &str, index: &mut usize, items: &[&str]) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(title);
        ui.spacing_mut().button_padding.x = 9.;
        for (i, name) in items.iter().enumerate() {
            ui.selectable_value(index, i, *name);
        }
    });
}

fn appearance(ui: &mut Ui, s: &mut Settings) {
    let a = &mut s.appearance;
    choices(
        ui,
        "Layout",
        &mut a.layout,
        &["Horizontal", "Stacked", "Compact", "Minimal"],
    );
    choices(ui, "Font", &mut a.font, &["Barlow Condensed", "Monospace"]);
    choices(ui, "Flip", &mut a.style, &["Eased", "Linear", "Instant"]);
    ui.add(
        egui::Slider::new(&mut a.speed, 100..=950)
            .suffix(" ms")
            .text("Flip duration"),
    );
    ui.add(egui::Slider::new(&mut a.scale, 0.4..=1.5).text("Card size"));
    ui.add(egui::Slider::new(&mut a.radius, 0.0..=32.).text("Corner radius"));
    ui.add(egui::Slider::new(&mut a.gap, 2.0..=32.).text("Gap"));
    ui.add(egui::Slider::new(&mut a.opacity, 0.3..=1.).text("Window opacity"));
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut a.hinge, "Hinges");
        ui.checkbox(&mut a.shadows, "Shadows");
        ui.checkbox(&mut a.gradient, "Gradient background");
    });
}

fn preview(ui: &mut Ui, s: &Settings, h: f32) {
    let now = Local::now();
    ui.strong("Live preview");
    flip_group::show(
        ui,
        "preview",
        &[
            Part::pair(now.minute() as u64),
            Part::pair(now.second() as u64),
        ],
        s,
        h,
    );
    ui.weak(format!(
        "Digit contrast   {:.1} to 1",
        s.palette().contrast()
    ));
}

impl Preferences {
    /// Draw the editor with a persistent preview on larger windows.
    pub fn show(&mut self, ui: &mut Ui, s: &mut Settings, audio: &mut Audio) {
        if ui.available_width() > 850. {
            egui::SidePanel::right("preview-pane")
                .resizable(false)
                .exact_width(ui.available_width() * 0.34)
                .frame(egui::Frame::new().inner_margin(16))
                .show_inside(ui, |ui| {
                    preview(ui, s, ui.available_height().min(290.));
                });
        } else {
            preview(ui, s, ui.available_height().min(106.));
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading("Settings");
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search settings")
                    .desired_width(185.),
            );
            if !self.query.is_empty() && ui.button("Clear").clicked() {
                self.query.clear();
            }
        });
        let query = self.query.trim().to_lowercase();
        let found = std::cell::Cell::new(false);
        let matches = |terms: &str| {
            let hit = terms.contains(&query);
            if hit {
                found.set(true);
            }
            hit
        };
        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
            if matches("appearance layout horizontal stacked compact minimal card size scale corner radius gap hinges shadows font speed duration flip style background gradient solid window opacity"){
                card_panel::show(ui,"Appearance",|ui|appearance(ui,s));
            }
            if matches("theme colors"){
                card_panel::show(ui,"Theme",|ui|choices(ui,"Palette",&mut s.theme.index,&crate::theme::presets::NAMES));
            }
            if matches("sound flip tick test"){
                card_panel::show(ui,"Sound",|ui|{
                    ui.checkbox(&mut s.sound.tick,"Flip tick");
                    for (i,name) in TONES.iter().enumerate(){if ui.button(*name).clicked(){audio.play(Some(i),s.sound.volume);}}
                });
            }
            if !found.get(){ui.weak("No matching settings. Try a shorter search.");}
        });
    }
}
