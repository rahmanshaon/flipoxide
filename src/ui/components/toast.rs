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

/// Queue a single message without coupling controls to application state.
pub fn notify(ctx: &egui::Context, text: impl Into<String>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("feedback"), text.into()));
}

/// Deliver messages from any view, then remove them automatically.
pub fn feedback(ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    let id = egui::Id::new("toast-time");
    let data = ctx.data_mut(|d| {
        if let Some(text) = d.remove_temp::<String>(egui::Id::new("feedback")) {
            d.insert_temp(id, (text, now + 4.));
        }
        d.get_temp::<(String, f64)>(id)
    });
    if let Some((text, until)) = data {
        if now >= until || show(ctx, &text, "Dismiss") {
            ctx.data_mut(|d| d.remove::<(String, f64)>(id));
        }
    }
}
