//! Local clock face and display switches.
use crate::{
    engine::clock,
    state::settings::Settings,
    ui::components::flip_group::{self, Part},
};
use chrono::{DateTime, Local};
use eframe::egui::{self, RichText, Ui};

/// Draw the clock and report a visible time change.
pub fn show(ui: &mut Ui, s: &mut Settings, now: DateTime<Local>, hidden: bool) -> bool {
    let b = &s.behavior;
    let (digits, period) = clock::dial(now.time(), b.h24);
    let parts = digits.map(Part::pair);
    let n = if b.seconds { 3 } else { 2 };
    let h = ui.available_height();
    let face = (h - if hidden { 90. } else { 154. })
        .max(100.)
        .min(if s.appearance.layout == 1 {
            h
        } else {
            ui.available_width() * 0.35 * s.appearance.scale + 56.
        });
    ui.add_space(((h - face - if hidden { 80. } else { 140. }) * 0.5).max(0.));
    ui.vertical_centered(|ui| {
        let zone = if b.zone {
            format!("   ·   UTC{}", now.format("%:z"))
        } else {
            String::new()
        };
        let mode = if period.is_empty() {
            "LOCAL TIME"
        } else {
            period
        };
        egui::Frame::new()
            .corner_radius(8.)
            .inner_margin(egui::Margin::symmetric(12, 5))
            .fill(ui.visuals().hyperlink_color.gamma_multiply(0.1))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("{mode}{zone}"))
                        .strong()
                        .size(13.)
                        .color(ui.visuals().hyperlink_color),
                );
            });
    });
    let changed = flip_group::show(ui, "clock", &parts[..n], s, face);
    ui.vertical_centered(|ui| {
        if b.date {
            ui.label(
                RichText::new(now.format(clock::DATES[b.format]).to_string())
                    .size((ui.available_width() / 43.).clamp(17., 28.)),
            );
        }
    });
    if !hidden {
        ui.add_space((ui.available_height() - 48.).max(0.));
        let b = &mut s.behavior;
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(8., 6.);
            ui.add_space((ui.available_width() * 0.5 - 148.).max(0.));
            let label = if b.h24 { "24 h" } else { "12 h" };
            if ui
                .button(label)
                .on_hover_text("Switch hour format")
                .clicked()
            {
                b.h24 = !b.h24;
            }
            ui.toggle_value(&mut b.seconds, "Seconds");
            ui.toggle_value(&mut b.date, "Date");
            ui.toggle_value(&mut b.zone, "Zone");
        });
    }
    changed
}
