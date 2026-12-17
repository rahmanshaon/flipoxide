//! A single mechanical leaf pair, with the glyph pivoting about the seam.
use crate::{state::settings::Settings, theme::style::rgb};
use eframe::egui::{self, vec2, Color32, Id, Rect, Ui};
use std::{sync::Arc, time::Duration};

/// Register the embedded OFL display face.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Barlow".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../../../assets/BarlowCondensed-SemiBold.ttf"
        ))),
    );
    fonts.families.insert(
        egui::FontFamily::Name("Barlow".into()),
        vec!["Barlow".into()],
    );
    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy)]
struct Flip {
    old: u8,
    new: u8,
    start: f64,
}

fn fold(t: f32, linear: bool) -> (bool, f32) {
    let x = (2. * t - 1.).abs();
    (t < 0.5, if linear { x } else { x * (2. - x) })
}

/// Paint a digit, returning true on the frame a flip begins.
pub fn paint(ui: &Ui, id: Id, r: Rect, value: u8, s: &Settings, instant: bool) -> bool {
    let a = &s.appearance;
    let now = ui.input(|i| i.time);
    let (state, changed) = ui.ctx().data_mut(|data| {
        let flip = data.get_temp_mut_or_insert_with(id, || Flip {
            old: value,
            new: value,
            start: now,
        });
        let changed = value != flip.new;
        if changed {
            *flip = Flip {
                old: flip.new,
                new: value,
                start: now,
            };
        }
        (*flip, changed)
    });
    let progress = ((now - state.start) * 1000. / a.speed as f64) as f32;
    let active =
        !instant && state.old != value && progress < 1. && !s.behavior.reduced && a.style != 2;
    let p = ui.painter();
    let palette = s.palette();
    let bg = rgb(palette.card);
    let digit = rgb(if a.layout == 3 {
        crate::theme::style::Palette {
            card: palette.background,
            ..palette
        }
        .readable()
        .digit
    } else {
        palette.digit
    });
    let rad = (a.radius * r.width() / 124.).min(r.width() * 0.34);
    let mid = r.center();
    if a.shadows && a.layout != 3 {
        let shadow = egui::epaint::Shadow {
            offset: [0, 5],
            blur: 14,
            spread: 0,
            color: Color32::from_black_alpha(64),
        };
        p.add(shadow.as_shape(r, rad));
    }
    let family = if a.font == 0 {
        egui::FontFamily::Name("Barlow".into())
    } else {
        egui::FontFamily::Monospace
    };
    // Limit rasterization cost on large, high-DPI displays.
    let target_size = r.height() * 1.02;
    let font = egui::FontId::new(target_size.min(340. / ui.ctx().pixels_per_point()), family);
    let zoom = target_size / font.size;
    let draw = |n: u8, top: bool, scale: f32, shade: f32| {
        if scale < 0.005 {
            return;
        }
        let mut half = r;
        if top {
            half.max.y = mid.y;
            half.min.y = mid.y - r.height() * 0.5 * scale;
        } else {
            half.min.y = mid.y;
            half.max.y = mid.y + r.height() * 0.5 * scale;
        }
        let painter = p.with_clip_rect(p.clip_rect().intersect(half));
        if a.layout != 3 {
            let fill = if top {
                bg.lerp_to_gamma(Color32::WHITE, 0.045)
            } else {
                bg
            };
            painter.rect_filled(
                Rect::from_center_size(mid, r.size() * vec2(1., scale)),
                rad * scale,
                fill,
            );
        }
        let mut g = p.layout_no_wrap(n.to_string(), font.clone(), digit);
        let center = g.mesh_bounds.center();
        if scale < 1. || zoom > 1. {
            for row in &mut Arc::make_mut(&mut g).rows {
                for v in &mut row.visuals.mesh.vertices {
                    v.pos = center + (v.pos - center) * vec2(zoom, zoom * scale);
                }
            }
        }
        painter.galley(mid - center.to_vec2(), g, digit);
        if a.layout != 3 {
            let mut mesh = egui::Mesh::default();
            let near = Color32::from_black_alpha((12. + shade * 125.) as u8);
            let far = Color32::from_black_alpha((shade * 60.) as u8);
            let (hi, lo) = if top { (far, near) } else { (near, far) };
            for (pt, c) in [
                (half.left_top(), hi),
                (half.right_top(), hi),
                (half.right_bottom(), lo),
                (half.left_bottom(), lo),
            ] {
                mesh.colored_vertex(pt, c);
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            painter.add(mesh);
        }
    };
    draw(value, true, 1., 0.);
    draw(if active { state.old } else { value }, false, 1., 0.);
    if active {
        let (top, scale) = fold(progress, a.style == 1);
        draw(if top { state.old } else { value }, top, scale, 1. - scale);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
    if a.hinge && a.layout != 3 {
        let color = rgb(palette.hinge);
        let h = (r.height() * 0.014).max(1.);
        p.rect_filled(Rect::from_center_size(mid, vec2(r.width(), h)), 0., color);
        for x in [r.left() + h * 0.8, r.right() - h * 0.8] {
            p.rect_filled(
                Rect::from_center_size(egui::pos2(x, mid.y), vec2(h * 1.6, h * 4.)),
                1.5,
                color,
            );
        }
    }
    if changed && !instant && s.sound.tick {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new("flip-click"), true));
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pivot_is_continuous() {
        assert_eq!(fold(0., false), (true, 1.));
        assert_eq!(fold(0.5, false), (false, 0.));
        assert_eq!(fold(1., false), (false, 1.));
        assert_eq!(fold(0.25, false).1, 0.75);
    }
}
