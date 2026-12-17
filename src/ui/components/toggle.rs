//! Accessible compact options with a visible selected state.
use eframe::egui::{self, Ui};

/// Toggle a boolean with an explanatory tooltip.
pub fn show(ui: &mut Ui, value: &mut bool, label: &str, hint: &str) {
    let fill = if *value {
        ui.visuals().hyperlink_color.gamma_multiply(0.14)
    } else {
        ui.visuals().faint_bg_color
    };
    let color = if *value {
        ui.visuals().hyperlink_color
    } else {
        ui.visuals().text_color()
    };
    let res = ui.add(
        egui::Button::new(egui::RichText::new(label).color(color))
            .fill(fill)
            .corner_radius(8.),
    );
    res.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *value, label));
    if res.on_hover_text(hint).clicked() {
        *value = !*value;
    }
}
