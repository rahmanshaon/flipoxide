//! Consistent surfaces and transparent window background.
use crate::{state::settings::Settings, theme::style::rgb};
use eframe::egui::{self, Ui};

/// Fill the viewport, optionally shading toward the accent.
pub fn background(ctx: &egui::Context, s: &Settings) {
    let p = ctx.layer_painter(egui::LayerId::background());
    let r = ctx.screen_rect();
    let c = rgb(s.palette().background);
    let top = if s.appearance.gradient {
        c.lerp_to_gamma(rgb(s.palette().accent), 0.13)
    } else {
        c
    };
    let mut mesh = egui::Mesh::default();
    for (pt, color) in [
        (r.left_top(), top),
        (r.right_top(), top),
        (r.right_bottom(), c),
        (r.left_bottom(), c),
    ] {
        #[cfg(not(windows))]
        let color = color.gamma_multiply(s.appearance.opacity);
        mesh.colored_vertex(pt, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}

/// Lay out a labelled settings surface.
pub fn show(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(16)
        .corner_radius(12.)
        .fill(ui.visuals().faint_bg_color)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).size(18.).strong());
            ui.add_space(4.);
            content(ui);
        });
}
