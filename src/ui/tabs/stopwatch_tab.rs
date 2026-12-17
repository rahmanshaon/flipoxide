//! Stopwatch controls and split comparison.
use crate::{
    engine::stopwatch::{format, Stopwatch},
    state::settings::Settings,
    ui::components::{
        button,
        flip_group::{self, Part},
    },
};
use eframe::egui::{self, Ui};
use std::time::{Duration, Instant};

/// Show the running clock and recent laps.
pub fn show(ui: &mut Ui, w: &mut Stopwatch, s: &Settings, now: Instant, hidden: bool) {
    let d = w.elapsed(now);
    if w.running() {
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
    let parts = [
        Part::pair(d.as_secs() / 60),
        Part::pair(d.as_secs() % 60),
        Part {
            decimal: true,
            ..Part::pair((d.subsec_millis() / 10) as u64)
        },
    ];
    flip_group::show(
        ui,
        "stopwatch",
        &parts,
        s,
        ui.available_height()
            * if hidden {
                1.
            } else if ui.available_height() < 410. {
                0.37
            } else {
                0.51
            },
    );
    if hidden {
        return;
    }
    button::row(ui, 252., |ui| {
        if button::primary(ui, if w.running() { "Pause" } else { "Start" }).clicked() {
            w.toggle(now);
        }
        if ui
            .add_enabled(w.running(), egui::Button::new("Lap"))
            .clicked()
        {
            w.lap(now);
        }
        if ui.button("Reset").clicked() {
            *w = Stopwatch::default();
        }
    });
    ui.add_space(16.);
    ui.separator();
    ui.horizontal(|ui| {
        ui.heading("Laps");
        if ui
            .add_enabled(!w.splits.is_empty(), egui::Button::new("Copy splits"))
            .clicked()
        {
            ui.ctx().copy_text(w.export());
            crate::ui::components::toast::notify(ui.ctx(), "Lap times copied");
        }
    });
    if w.splits.is_empty() {
        ui.weak("Start the stopwatch and press L to mark a lap.");
        return;
    }
    let lengths = (0..w.splits.len()).map(|i| w.length(i));
    let best = lengths.clone().min();
    let worst = lengths.max();
    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Grid::new("splits")
            .striped(true)
            .min_col_width((ui.available_width() / 4. - 12.).max(50.))
            .show(ui, |ui| {
                for title in ["Lap", "Duration", "Split", ""] {
                    ui.strong(title);
                }
                ui.end_row();
                for (i, split) in w.splits.iter().enumerate().rev() {
                    let length = w.length(i);
                    ui.label((i + 1).to_string());
                    ui.monospace(format(length));
                    ui.monospace(format(*split));
                    if best != worst && Some(length) == best {
                        ui.colored_label(ui.visuals().hyperlink_color, "Best");
                    } else if best != worst && Some(length) == worst {
                        ui.strong("Slowest");
                    }
                    ui.end_row();
                }
            });
    });
}
