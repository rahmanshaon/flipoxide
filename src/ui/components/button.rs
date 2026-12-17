//! High-contrast action buttons.
use crate::theme::style::ink;
use eframe::egui::{self, Response, Ui};

/// Render a primary action in the current accent color.
pub fn primary(ui: &mut Ui, label: &str) -> Response {
    let color = ui.visuals().hyperlink_color;
    ui.add(
        egui::Button::new(egui::RichText::new(label).strong().color(ink(color)))
            .fill(color)
            .corner_radius(8.)
            .min_size(egui::vec2(96., 36.)),
    )
}

/// Center a row of controls of approximately the given width.
pub fn row(ui: &mut Ui, width: f32, content: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - width) * 0.5).max(0.));
        content(ui);
    });
}
