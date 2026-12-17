//! Width-aware groups of mechanical digits.
use super::flip_digit;
use crate::{state::settings::Settings, theme::style::rgb};
use eframe::egui::{self, vec2, Align2, FontId, Rect, Ui};

/// One numeric unit with a minimum width and an optional caption.
#[derive(Clone, Copy)]
pub struct Part {
    /// Unsigned value to display.
    pub value: u64,
    /// Label under this group.
    pub label: &'static str,
    /// A decimal separator before this group.
    pub decimal: bool,
}

impl Part {
    /// Pad a value to at least two digits.
    pub fn pair(value: u64) -> Self {
        Self {
            value,
            label: "",
            decimal: false,
        }
    }
    fn digits(self) -> u32 {
        (self.value.checked_ilog10().unwrap_or(0) + 1).max(2)
    }
}

/// Center a responsive display in a height budget and report visible changes.
pub fn show(
    ui: &mut Ui,
    key: impl std::hash::Hash,
    parts: &[Part],
    s: &Settings,
    height: f32,
) -> bool {
    if parts.is_empty() {
        return false;
    }
    let id = ui.make_persistent_id(key);
    let a = &s.appearance;
    let stack = a.layout == 1;
    let compact = a.layout == 2;
    let gap = a.gap / 124. * if compact { 0.55 } else { 1. };
    let sep = if compact { 0.28 } else { 0.40 };
    let ratio = if compact { 1.25 } else { 1.44 };
    let units = |p: Part| p.digits() as f32 * (1. + gap) - gap;
    let width = if stack {
        parts.iter().copied().map(units).fold(0., f32::max)
    } else {
        parts.iter().copied().map(units).sum::<f32>() + sep * (parts.len() - 1) as f32
    };
    let rows = if stack { parts.len() as f32 } else { 1. };
    let labels = parts.iter().any(|p| !p.label.is_empty());
    let caption = if labels { 21. } else { 0. };
    let h = height.max(1.);
    let available = ui.available_width();
    let (area, response) = ui.allocate_exact_size(vec2(available, h), egui::Sense::hover());
    let area = if s.behavior.drift && !s.behavior.reduced {
        let t = ui.input(|i| i.time) as f32;
        area.translate(vec2((t / 70.).sin(), (t / 53.).cos()) * 4.)
    } else {
        area
    };
    let max = (available * 0.98 / width).min((h / rows - caption).max(1.) / (ratio + gap));
    let w = (max * 0.87 * a.scale).min(max);
    let row_h = w * (ratio + gap) + caption;
    let mut x = area.center().x - width * w * 0.5;
    let mut y = area.center().y - row_h * rows * 0.5 + gap * w * 0.5;
    let mut changed = false;
    let color = rgb(s.palette().digit);
    for (i, part) in parts.iter().enumerate() {
        if stack {
            x = area.center().x - units(*part) * w * 0.5;
        } else if i > 0 {
            let center = egui::pos2(x + sep * w * 0.5, y + w * ratio * 0.5);
            let dot = |offset: f32| {
                ui.painter().circle_filled(
                    center + vec2(0., w * offset),
                    (w * 0.048).max(1.),
                    color.gamma_multiply(0.72),
                );
            };
            if part.decimal {
                dot(0.42);
            } else {
                dot(-0.18);
                dot(0.18);
            }
            x += sep * w;
        }
        let left = x;
        for power in (0..part.digits()).rev() {
            let digit = (part.value / 10u64.pow(power) % 10) as u8;
            let r = Rect::from_min_size(egui::pos2(x, y), vec2(w, w * ratio));
            changed |= flip_digit::paint(ui, id.with((i, power)), r, digit, s, part.decimal);
            x += w;
            if power != 0 {
                x += gap * w;
            }
        }
        if !part.label.is_empty() {
            ui.painter().text(
                egui::pos2((left + x) * 0.5, y + w * ratio + 13.),
                Align2::CENTER_CENTER,
                part.label,
                FontId::proportional(12.),
                ui.visuals().text_color(),
            );
        }
        if stack {
            y += row_h;
        }
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Label,
            true,
            parts
                .iter()
                .map(|p| format!("{:02} {}", p.value, p.label))
                .collect::<Vec<_>>()
                .join(" : "),
        )
    });
    changed
}
