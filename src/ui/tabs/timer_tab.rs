//! Presets, duration entry and multiple timers.
use crate::{
    engine::timer::{Timer, Timers},
    state::settings::Settings,
    ui::components::{
        button,
        flip_group::{self, Part},
        time_picker,
    },
};
use eframe::egui::{self, Ui};
use std::time::Instant;

/// Display and edit a selected timer without pausing others.
pub fn show(ui: &mut Ui, timers: &mut Timers, s: &Settings, now: Instant, hidden: bool) {
    if hidden {
        let t = &timers.items[timers.selected];
        let left = t.left(now).as_millis().div_ceil(1000) as u64;
        flip_group::show(
            ui,
            ("timer", timers.selected),
            &[
                Part::pair(left / 3600),
                Part::pair(left / 60 % 60),
                Part::pair(left % 60),
            ],
            s,
            ui.available_height(),
        );
        return;
    }
    ui.horizontal(|ui| {
        if ui.button("+ Timer").clicked() {
            timers.selected = timers.items.len();
            timers.items.push(Timer::new(timers.selected + 1));
        }
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, t) in timers.items.iter().enumerate() {
                    let label = if t.running() {
                        format!("{}  ·  {}s", t.name, t.left(now).as_millis().div_ceil(1000))
                    } else {
                        t.name.clone()
                    };
                    ui.selectable_value(&mut timers.selected, i, label);
                }
            });
        });
    });
    let multi = timers.items.len() > 1;
    let t = &mut timers.items[timers.selected];
    let left = t.left(now).as_millis().div_ceil(1000) as u64;
    let parts = [
        Part::pair(left / 3600),
        Part::pair(left / 60 % 60),
        Part::pair(left % 60),
    ];
    flip_group::show(
        ui,
        ("timer", timers.selected),
        &parts,
        s,
        (ui.available_height() - 174.).max(86.),
    );
    button::row(ui, 180., |ui| {
        if ui
            .add_enabled_ui(t.seconds != 0, |ui| {
                button::primary(
                    ui,
                    if t.running() {
                        "Pause"
                    } else if left == 0 {
                        "Restart"
                    } else {
                        "Start"
                    },
                )
            })
            .inner
            .clicked()
        {
            t.toggle(now);
        }
        if ui.button("Reset").clicked() {
            t.reset();
        }
    });
    ui.add_enabled_ui(!t.running(), |ui| {
        button::row(ui, 248., |ui| {
            ui.spacing_mut().button_padding.x = 6.;
            for m in [1, 5, 10, 15, 25, 60] {
                if ui
                    .selectable_label(t.seconds == m * 60, format!("{m}m"))
                    .clicked()
                {
                    t.seconds = m * 60;
                    t.reset();
                }
            }
        });
        button::row(ui, 156., |ui| {
            if time_picker::show(ui, &mut t.seconds, 99) {
                t.reset();
            }
        });
    });
    let mut remove = false;
    button::row(ui, 280., |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut t.name)
                .desired_width(164.)
                .hint_text("Timer name"),
        );
        remove = ui
            .add_enabled(multi && !t.running(), egui::Button::new("Remove"))
            .clicked();
    });
    if remove {
        timers.items.remove(timers.selected);
        timers.selected = 0;
        crate::ui::components::toast::notify(ui.ctx(), "Timer removed");
    }
}
