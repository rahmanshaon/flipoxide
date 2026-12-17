//! Temporary feedback with optional action.
use eframe::egui;

/// Show a compact message above the bottom edge.
pub fn show(ctx: &egui::Context, message: &str, action: &str) -> bool {
    egui::Area::new(egui::Id::new(("toast", action)))
        .anchor(egui::Align2::CENTER_BOTTOM, [0., -20.])
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .corner_radius(12.)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.set_max_width((ctx.screen_rect().width() - 64.).clamp(180., 520.));
                        ui.label(message);
                        ui.button(action).clicked()
                    })
                    .inner
                })
                .inner
        })
        .inner
}
