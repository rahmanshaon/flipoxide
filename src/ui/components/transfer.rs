//! Native JSON dialogs, kept off the timing loop.
use crate::{
    state::{persistence, settings::Settings},
    ui::components::{button, toast},
};
use eframe::egui;
use std::{
    io,
    sync::mpsc::{self, Receiver, TryRecvError},
};

type ResultMessage = io::Result<Option<Settings>>;

fn record_summary(alarms: usize, countdowns: usize, days: usize) -> String {
    let count = |n, unit: &str| format!("{n} {unit}{}", if n == 1 { "" } else { "s" });
    format!(
        "{}, {} and {} of focus history",
        count(alarms, "alarm"),
        count(countdowns, "countdown"),
        count(days, "day")
    )
}

/// Only one native dialog or import confirmation at a time.
#[derive(Default)]
pub struct Transfer {
    reader: Option<Receiver<ResultMessage>>,
    pending: Option<Settings>,
}

impl Transfer {
    /// Whether a settings confirmation is visible.
    pub fn confirming(&self) -> bool {
        self.pending.is_some()
    }

    /// Start a read or a write and return control to the clock.
    pub fn controls(&mut self, ui: &mut egui::Ui, s: &Settings) {
        ui.label("JSON files include preferences, alarms, countdowns and focus history.");
        ui.add_enabled_ui(self.reader.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Export JSON").clicked() {
                    self.open(ui.ctx(), Some(s.clone()));
                }
                if ui.button("Import JSON").clicked() {
                    self.open(ui.ctx(), None);
                }
            });
        });
    }

    fn open(&mut self, ctx: &egui::Context, value: Option<Settings>) {
        let (sender, reader) = mpsc::channel();
        self.reader = Some(reader);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let dialog = rfd::FileDialog::new().add_filter("Flipoxide settings", &["json"]);
            let result = match value {
                Some(s) => dialog
                    .set_file_name("flipoxide.json")
                    .save_file()
                    .map(|p| persistence::write(&p, &s).map(|_| None)),
                None => dialog.pick_file().map(|p| persistence::read(&p).map(Some)),
            };
            if let Some(result) = result {
                let _ = sender.send(result);
            }
            ctx.request_repaint();
        });
    }

    /// Apply imports only after validation and explicit confirmation.
    pub fn update(&mut self, ctx: &egui::Context, s: &mut Settings) {
        if let Some(reader) = &self.reader {
            match reader.try_recv() {
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {}
                Ok(Ok(Some(data))) => self.pending = Some(data),
                Ok(Ok(None)) => toast::notify(ctx, "Settings exported"),
                Ok(Err(e)) => toast::notify(ctx, format!("File error · {e}")),
            }
            self.reader = None;
        }
        if let Some(incoming) = self.pending.as_ref() {
            let modal = egui::Modal::new(egui::Id::new("import")).show(ctx, |ui| {
                ui.set_max_width((ctx.screen_rect().width() - 64.).min(390.));
                ui.heading("Import settings?");
                ui.label("This file will replace your current preferences and local records.");
                ui.label(record_summary(
                    incoming.alarms.len(),
                    incoming.targets.len(),
                    incoming.study.days.len(),
                ));
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        return Some(false);
                    }
                    if button::primary(ui, "Import").clicked() {
                        return Some(true);
                    }
                    None
                })
                .inner
            });
            if modal.inner == Some(true) {
                if let Some(value) = self.pending.take() {
                    *s = value;
                    toast::notify(ctx, "Settings imported");
                }
            } else if modal.should_close() || modal.inner == Some(false) {
                self.pending = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::record_summary;

    #[test]
    fn import_counts_are_independent() {
        assert_eq!(
            record_summary(1, 1, 1),
            "1 alarm, 1 countdown and 1 day of focus history"
        );
        assert_eq!(
            record_summary(0, 1, 3),
            "0 alarms, 1 countdown and 3 days of focus history"
        );
    }
}
