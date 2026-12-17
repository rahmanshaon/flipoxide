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

/// Sunday-first calendar for users who prefer a weekend start.
pub fn sunday_calendar(ui: &mut Ui, date: &mut chrono::NaiveDate) {
    use chrono::{Datelike, Days, Months};
    let key = ui.make_persistent_id(("display-month", *date));
    ui.menu_button(date.format("%Y-%m-%d").to_string(), |ui| {
        let mut month = ui
            .data(|d| d.get_temp::<chrono::NaiveDate>(key))
            .unwrap_or(*date);
        ui.horizontal(|ui| {
            if ui.button("<").on_hover_text("Previous month").clicked() {
                month = month.checked_sub_months(Months::new(1)).unwrap_or(month);
            }
            ui.strong(month.format("%B %Y").to_string());
            if ui.button(">").on_hover_text("Next month").clicked() {
                month = month.checked_add_months(Months::new(1)).unwrap_or(month);
            }
        });
        ui.data_mut(|d| d.insert_temp(key, month));
        let Some(first) = month.with_day(1) else {
            return;
        };
        let offset = first.weekday().num_days_from_sunday() as usize;
        ui.spacing_mut().button_padding.x = 3.;
        ui.spacing_mut().item_spacing = egui::vec2(3., 3.);
        egui::Grid::new("sunday").min_col_width(29.).show(ui, |ui| {
            for name in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"] {
                ui.strong(name);
            }
            ui.end_row();
            for slot in 0usize..42 {
                if let Some(day) = slot
                    .checked_sub(offset)
                    .and_then(|n| first.checked_add_days(Days::new(n as u64)))
                    .filter(|d| d.month() == first.month())
                {
                    if ui
                        .selectable_value(date, day, day.day().to_string())
                        .clicked()
                    {
                        ui.close_menu();
                    }
                } else {
                    ui.label("");
                }
                if slot % 7 == 6 {
                    ui.end_row();
                }
            }
        });
    });
}
