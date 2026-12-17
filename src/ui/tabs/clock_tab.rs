//! Local clock face and display switches.
use crate::{
    engine::clock,
    state::settings::Settings,
    ui::components::{
        flip_group::{self, Part},
        toggle,
    },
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
    let controls = if hidden { 0. } else { 56. };
    let date = if b.date { 44. } else { 0. };
    let budget = (h - controls - date - 62.).max(72.);
    let face = if s.appearance.layout == 1 {
        budget
    } else {
        budget.min(ui.available_width() * if n == 3 { 0.24 } else { 0.35 } + 40.)
    };
    ui.add_space((budget - face) * 0.5 + 8.);
    let zone = if b.zone {
        format!("    ·    UTC{}", now.format("%:z"))
    } else {
        String::new()
    };
    let mode = if period.is_empty() {
        "LOCAL TIME"
    } else {
        period
    };
    let accent = ui.visuals().hyperlink_color;
    let badge = ui.painter().layout_no_wrap(
        format!("{mode}{zone}"),
        egui::FontId::proportional(13.),
        accent,
    );
    let (area, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.), egui::Sense::hover());
    let r = egui::Rect::from_center_size(area.center(), badge.size() + egui::vec2(36., 12.));
    ui.painter()
        .rect_filled(r, 14., accent.gamma_multiply(0.10));
    ui.painter()
        .circle_filled(r.left_center() + egui::vec2(13., 0.), 3., accent);
    ui.painter()
        .galley(r.left_top() + egui::vec2(23., 6.), badge, accent);
    let changed = flip_group::show(ui, "clock", &parts[..n], s, face);
    if b.date {
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(now.format(clock::DATES[b.format]).to_string())
                    .size((ui.available_width() / 47.).clamp(17., 30.)),
            );
        });
    }
    if !hidden {
        ui.add_space((ui.available_height() - 52.).max(0.));
        let b = &mut s.behavior;
        let width = ui.available_width();
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding = egui::vec2(12., 8.);
            ui.add_space(((width - 248.) * 0.5).max(0.));
            let label = if b.h24 { "24 h" } else { "12 h" };
            if ui
                .button(label)
                .on_hover_text("Switch hour format")
                .clicked()
            {
                b.h24 = !b.h24;
            }
            toggle::show(ui, &mut b.seconds, "Seconds", "Show seconds");
            toggle::show(ui, &mut b.date, "Date", "Show the local date");
            toggle::show(ui, &mut b.zone, "Zone", "Show the UTC offset");
        });
    }
    changed
}
