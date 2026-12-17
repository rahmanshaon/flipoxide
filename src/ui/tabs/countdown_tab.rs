//! Calendar entry and saved date targets.
use crate::{
    engine::countdown::{progress, Countdown},
    state::settings::Settings,
    ui::components::{
        button,
        flip_group::{self, Part},
        time_picker,
    },
};
use chrono::{DateTime, Datelike, Local};
use eframe::egui::{self, Ui};

/// Show a date countdown and edit named local targets.
pub fn show(ui: &mut Ui, c: &mut Countdown, s: &mut Settings, now: DateTime<Local>, hidden: bool) {
    if c.selected > s.targets.len() {
        c.select(0, &s.targets);
    }
    if !hidden {
        egui::ScrollArea::horizontal()
            .id_salt("dates")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui.selectable_label(c.selected == 0, &c.year.name).clicked() {
                        c.select(0, &s.targets);
                    }
                    for (i, t) in s.targets.iter().enumerate() {
                        if ui.selectable_label(c.selected == i + 1, &t.name).clicked() {
                            c.select(i + 1, &s.targets);
                        }
                    }
                });
            });
    }
    let target = if c.selected == 0 {
        &c.year
    } else {
        &s.targets[c.selected - 1]
    };
    let seconds = target.remaining(now);
    let d = seconds.unwrap_or(0);
    let parts = [
        (d / 86400, "DAYS"),
        (d / 3600 % 24, "HOURS"),
        (d / 60 % 60, "MIN"),
        (d % 60, "SEC"),
    ]
    .map(|(value, label)| Part {
        value,
        label,
        decimal: false,
    });
    flip_group::show(
        ui,
        ("countdown", c.selected),
        &parts,
        s,
        (ui.available_height() - if hidden { 80. } else { 234. }).max(104.),
    );
    ui.vertical_centered(|ui| {
        if seconds.is_none() {
            ui.label("This time does not exist locally. Choose another time.");
        } else if d == 0 || (c.selected == 0 && c.celebration.is_some_and(|end| now < end)) {
            ui.heading(
                egui::RichText::new(if c.selected == 0 {
                    "Happy New Year!".into()
                } else {
                    format!("{} has arrived!", target.name)
                })
                .color(ui.visuals().hyperlink_color),
            );
        } else if let Some(date) = target.instant() {
            ui.strong(date.format("%A, %B %-d, %Y  ·  %H:%M:%S").to_string());
        }
        if c.selected == 0 {
            let pct = progress(now);
            ui.label(format!("{}  ·  {:.1}% elapsed", now.year(), pct * 100.));
            ui.add(
                egui::ProgressBar::new(pct)
                    .desired_width(ui.available_width().min(480.))
                    .fill(ui.visuals().hyperlink_color)
                    .desired_height(7.),
            );
        }
    });
    if hidden {
        return;
    }
    ui.add_space(8.);
    ui.separator();
    egui::ScrollArea::vertical()
        .id_salt("edit-countdown")
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut c.draft.name)
                        .desired_width(140.)
                        .hint_text("Event name"),
                );
                if s.behavior.sunday {
                    time_picker::sunday_calendar(ui, &mut c.draft.date);
                } else {
                    ui.add(egui_extras::DatePickerButton::new(&mut c.draft.date));
                }
            });
            ui.horizontal_wrapped(|ui| {
                time_picker::show(ui, &mut c.draft.seconds, 23);
            });
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(
                    !c.draft.name.trim().is_empty() && c.draft.instant().is_some(),
                    |ui| {
                        if button::primary(ui, "Save new").clicked() {
                            s.targets.push(c.draft.clone());
                            crate::ui::components::toast::notify(ui.ctx(), "Countdown saved");
                            c.selected = s.targets.len();
                        }
                        if c.selected > 0 && ui.button("Update").clicked() {
                            s.targets[c.selected - 1] = c.draft.clone();
                        }
                    },
                );
                if c.selected > 0 && ui.button("Remove").clicked() {
                    s.targets.remove(c.selected - 1);
                    c.select(0, &s.targets);
                }
            });
            if c.draft.instant().is_none() {
                ui.label("Choose a valid local time.");
            }
        });
}
