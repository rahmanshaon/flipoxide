//! Bounded duration and time entry.
use eframe::egui::{self, Ui};

/// Edit an interval in whole seconds with a configurable maximum hour.
pub fn show(ui: &mut Ui, seconds: &mut u64, max_hour: u64) -> bool {
    let mut fields = [*seconds / 3600, *seconds / 60 % 60, *seconds % 60];
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        for (i, suffix) in [" h", " m", " s"].into_iter().enumerate() {
            let max = if i == 0 { max_hour } else { 59 };
            changed |= ui
                .add(
                    egui::DragValue::new(&mut fields[i])
                        .range(0..=max)
                        .suffix(suffix),
                )
                .changed();
        }
    });
    if changed {
        *seconds = fields[0] * 3600 + fields[1] * 60 + fields[2];
    }
    changed
}
