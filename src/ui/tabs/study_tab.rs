//! Focus timer, goals and local study history.
use crate::{
    engine::study::Study,
    state::settings::Settings,
    ui::components::{
        button,
        flip_group::{self, Part},
    },
};
use chrono::NaiveDate;
use eframe::egui::{self, Ui};
use std::time::Instant;

fn sessions(count: u32) -> String {
    let unit = if count == 1 { "session" } else { "sessions" };
    format!("{count} {unit}")
}

/// Display the current phase and daily goal.
pub fn show(
    ui: &mut Ui,
    study: &mut Study,
    s: &mut Settings,
    now: Instant,
    today: NaiveDate,
    hidden: bool,
) {
    ui.vertical_centered(|ui| {
        ui.heading(format!(
            "{}   ·   Session {}",
            study.label(),
            study.count + u64::from(study.label() == "Focus")
        ));
        if !s.study.subject.is_empty() {
            ui.weak(&s.study.subject);
        }
    });
    let left = study.left(&s.study).as_millis().div_ceil(1000) as u64;
    flip_group::show(
        ui,
        "study",
        &[Part::pair(left / 60), Part::pair(left % 60)],
        s,
        ui.available_height()
            * if hidden {
                1.
            } else if ui.available_height() < 425. {
                0.31
            } else {
                0.47
            },
    );
    if hidden {
        return;
    }
    button::row(ui, 180., |ui| {
        if button::primary(ui, if study.running() { "Pause" } else { "Start" }).clicked() {
            study.toggle(now);
        }
        if ui.button("Reset").clicked() {
            study.reset();
        }
    });
    let p = &mut s.study;
    let day = p.days.get(&today).cloned().unwrap_or_default();
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.label(format!(
                "Today   {:02}:{:02} focused   ·   {}   ·   {}-day streak",
                day.seconds / 60,
                day.seconds % 60,
                sessions(day.sessions),
                p.streak(today)
            ));
            ui.weak(format!("Daily goal   ·   {} min", p.goal));
            ui.add(
                egui::ProgressBar::new(day.seconds as f32 / (p.goal * 60) as f32)
                    .desired_width(ui.available_width().min(460.))
                    .fill(ui.visuals().hyperlink_color)
                    .desired_height(7.),
            );
        });
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut p.subject)
                    .desired_width(160.)
                    .hint_text("Subject (optional)"),
            );
            ui.checkbox(&mut p.auto, "Auto-start next phase");
        });
        ui.collapsing("Session lengths and daily goal", |ui| {
            ui.add_enabled_ui(!study.running(), |ui| {
                for (duration, name) in
                    p.minutes
                        .iter_mut()
                        .zip(["Focus", "Short break", "Long break"])
                {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(duration).range(1..=240).suffix(" min"));
                        ui.label(name);
                    });
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut p.every).range(1..=20));
                ui.label("Sessions before a long break");
            });
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut p.goal)
                        .range(1..=1440)
                        .suffix(" min"),
                );
                ui.label("Daily goal");
            });
        });
        ui.collapsing("Focus history", |ui| {
            if p.days.is_empty() {
                ui.weak("Your first focus session will appear here.");
            }
            for (date, d) in p.days.iter().rev() {
                ui.label(format!(
                    "{date}   ·   {} min   ·   {}",
                    d.seconds / 60,
                    sessions(d.sessions)
                ));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn labels_use_the_saved_session_count() {
        assert_eq!(super::sessions(0), "0 sessions");
        assert_eq!(super::sessions(1), "1 session");
        assert_eq!(super::sessions(2), "2 sessions");
    }
}
