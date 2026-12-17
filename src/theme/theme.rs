//! Application colors and text hierarchy.
use eframe::egui::{self, Color32, Stroke};

/// Display colors as portable 24-bit RGB values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Palette {
    /// Window fill.
    pub background: u32,
    /// Split-flap surface.
    pub card: u32,
    /// Numerals.
    pub digit: u32,
    /// Selection and primary actions.
    pub accent: u32,
    /// Divider and pivots.
    pub hinge: u32,
}

/// Convert a packed RGB triple.
pub fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn luminance(c: Color32) -> f32 {
    let [r, g, b, _] = egui::Rgba::from(c).to_array();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Choose contrasting text over a solid fill.
pub fn ink(c: Color32) -> Color32 {
    if luminance(c) > 0.18 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

impl Palette {
    /// Use a contrasting fallback when a custom swatch becomes illegible.
    pub fn readable(mut self) -> Self {
        let safe = |background| {
            if ink(rgb(background)) == Color32::WHITE {
                0xffffff
            } else {
                0
            }
        };
        if self.contrast() < 4.5 {
            self.digit = safe(self.card);
        }
        if (Self {
            card: self.background,
            digit: self.accent,
            ..self
        })
        .contrast()
            < 4.5
        {
            self.accent = safe(self.background);
        }
        self
    }

    /// Relative contrast ratio of the digits and cards.
    pub fn contrast(self) -> f32 {
        let a = luminance(rgb(self.card)) + 0.05;
        let b = luminance(rgb(self.digit)) + 0.05;
        a.max(b) / a.min(b)
    }

    /// Apply palette and density to all standard controls.
    pub fn apply(self, ctx: &egui::Context) {
        let bg = rgb(self.background);
        let card = rgb(self.card);
        let accent = rgb(self.accent);
        let fg = ink(bg);
        let mut v = if fg == Color32::WHITE {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.panel_fill = bg;
        v.window_fill = bg;
        v.extreme_bg_color = bg.lerp_to_gamma(fg, 0.045);
        v.faint_bg_color = bg.lerp_to_gamma(fg, 0.04);
        v.selection.bg_fill = accent.gamma_multiply(0.32);
        v.selection.stroke = Stroke::new(1.5_f32, accent);
        v.hyperlink_color = accent;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, bg.lerp_to_gamma(fg, 0.10));
        v.widgets.noninteractive.fg_stroke.color = bg.lerp_to_gamma(fg, 0.77);
        v.widgets.inactive.weak_bg_fill = bg.lerp_to_gamma(fg, 0.085);
        v.widgets.inactive.bg_fill = card;
        v.widgets.hovered.weak_bg_fill = bg.lerp_to_gamma(fg, 0.15);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
        v.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.spacing.item_spacing = egui::vec2(8., 8.);
            s.spacing.button_padding = egui::vec2(14., 8.);
            s.spacing.interact_size.y = 32.;
            s.animation_time = 0.15;
            s.text_styles
                .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.));
            s.text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
        });
    }
}
