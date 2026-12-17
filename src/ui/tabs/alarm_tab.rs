//! Alarm list and blocking ringing surface.
use crate::{
    audio::TONES,
    engine::alarm::Alarm,
    state::settings::Settings,
    ui::components::{button, time_picker},
};
use chrono::{DateTime, Local};
use eframe::egui::{self, RichText, Ui};

/// Edit schedules with persistent local due times.
pub fn show(ui: &mut Ui, s: &mut Settings, now: DateTime<Local>) {
    ui.horizontal(|ui| {
        ui.heading("Alarms");
        if button::primary(ui, "+ Alarm").clicked() {
            s.alarms.push(Alarm::upcoming(now, s.sound.alarm));
        }
    });
    if s.alarms.is_empty() {
        ui.add_space(ui.available_height() * 0.3);
        ui.vertical_centered(|ui| {
            ui.heading("No alarms yet");
            ui.weak("Add an alarm for a single reminder or a weekly routine.");
        });
    }
    let mut remove = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (i, a) in s.alarms.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(16)
                    .corner_radius(12.)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(a.time()).size(26.).strong());
                            ui.add(
                                egui::TextEdit::singleline(&mut a.label)
                                    .desired_width(135.)
                                    .hint_text("Alarm label"),
                            );
                            let state = if a.enabled { "Enabled" } else { "Disabled" };
                            if ui
                                .toggle_value(&mut a.enabled, state)
                                .on_hover_text("Turn this alarm on or off")
                                .changed()
                            {
                                a.schedule(now);
                            }
                            if ui.button("Remove").clicked() {
                                remove = Some(i);
                            }
                        });
                        if let Some(due) = a.due {
                            let prefix = if a.snoozed { "Snoozed until" } else { "Next" };
                            ui.weak(format!(
                                "{prefix}   {}",
                                due.format("%a, %-d %b   ·   %H:%M:%S")
                            ));
                        }
                        ui.horizontal_wrapped(|ui| {
                            if time_picker::show(ui, &mut a.seconds, 23) {
                                a.schedule(now);
                            }
                            if ui
                                .selectable_label(!a.days.contains(&true), "Once")
                                .clicked()
                            {
                                a.days = [false; 7];
                                a.schedule(now);
                            }
                            ui.spacing_mut().button_padding.x = 7.;
                            for n in 0..7 {
                                let j = (n + if s.behavior.sunday { 6 } else { 0 }) % 7;
                                if ui
                                    .toggle_value(
                                        &mut a.days[j],
                                        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][j],
                                    )
                                    .changed()
                                {
                                    a.schedule(now);
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Snooze");
                            ui.add(
                                egui::DragValue::new(&mut a.snooze)
                                    .range(1..=60)
                                    .suffix(" min"),
                            );
                            egui::ComboBox::from_id_salt("tone")
                                .selected_text(TONES[a.tone])
                                .show_ui(ui, |ui| {
                                    for (id, name) in TONES.iter().enumerate() {
                                        ui.selectable_value(&mut a.tone, id, *name);
                                    }
                                });
                            ui.add(egui::Slider::new(&mut a.volume, 0.0..=1.).text("Volume"));
                            ui.checkbox(&mut a.fade, "Fade in");
                        });
                    });
            });
        }
    });
    if let Some(i) = remove {
        s.alarms.remove(i);
        crate::ui::components::toast::notify(ui.ctx(), "Alarm removed");
    }
}

/// Cover the app with the ringing alarm until the user resolves it.
pub fn ringing(ctx: &egui::Context, a: &Alarm, missed: bool) -> Option<bool> {
    egui::Modal::new(egui::Id::new("ring"))
        .backdrop_color(ctx.style().visuals.panel_fill)
        .frame(egui::Frame::new())
        .show(ctx, |ui| {
            ui.set_width(ctx.screen_rect().width().min(460.) - 40.);
            ui.vertical_centered(|ui| {
                ui.colored_label(
                    ui.visuals().hyperlink_color,
                    if missed {
                        "MISSED ALARM"
                    } else if a.snoozed {
                        "SNOOZED ALARM"
                    } else {
                        "ALARM"
                    },
                );
                ui.label(RichText::new(a.ringing_time()).size(54.).strong());
                ui.heading(&a.label);
                ui.add_space(24.);
                if button::primary(ui, &format!("Snooze {} min", a.snooze)).clicked() {
                    return Some(true);
                }
                if ui.button("Dismiss").clicked() {
                    return Some(false);
                }
                None
            })
            .inner
        })
        .inner
}
