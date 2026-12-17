//! Responsive navigation with hand-drawn line icons.
use eframe::egui::{self, vec2, Color32, Pos2, Stroke, Ui};

/// Available destinations, in keyboard order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tab {
    /// Local wall clock.
    #[default]
    Clock,
    /// Focus sessions.
    Study,
    /// Duration timers.
    Timer,
    /// Elapsed time and laps.
    Stopwatch,
    /// Calendar targets.
    Countdown,
    /// Scheduled reminders.
    Alarm,
    /// App preferences.
    Settings,
}

impl Tab {
    /// Navigation order.
    pub const ALL: [Self; 7] = [
        Self::Clock,
        Self::Study,
        Self::Timer,
        Self::Stopwatch,
        Self::Countdown,
        Self::Alarm,
        Self::Settings,
    ];

    /// Visible title.
    pub fn name(self) -> &'static str {
        match self {
            Self::Clock => "Clock",
            Self::Study => "Study",
            Self::Timer => "Timer",
            Self::Stopwatch => "Stopwatch",
            Self::Countdown => "Countdown",
            Self::Alarm => "Alarm",
            Self::Settings => "Settings",
        }
    }
}

fn icon(ui: &Ui, tab: Tab, c: Pos2, color: Color32) {
    let p = ui.painter();
    let pen = Stroke::new(1.6_f32, color);
    let line = |x, y, a, b| {
        p.line_segment([c + vec2(x, y), c + vec2(a, b)], pen);
    };
    match tab {
        Tab::Study => {
            for s in [-1., 1.] {
                line(0., -4., s * 8., -6.);
                line(s * 8., -6., s * 8., 5.);
                line(s * 8., 5., 0., 7.);
            }
            line(0., -4., 0., 7.);
        }
        Tab::Timer => {
            for s in [-1., 1.] {
                line(-6., 7. * s, 6., 7. * s);
                line(-5., 7. * s, -5., 4. * s);
                line(5., 7. * s, 5., 4. * s);
                line(-5., 4. * s, 5., -4. * s);
            }
        }
        Tab::Countdown => {
            p.rect_stroke(
                egui::Rect::from_center_size(c, vec2(15., 14.)),
                3.,
                pen,
                egui::StrokeKind::Middle,
            );
            line(-7., -2., 7., -2.);
            line(-4., -9., -4., -5.);
            line(4., -9., 4., -5.);
            line(-3., 2., 0., 2.);
        }
        Tab::Settings => {
            for (y, x) in [(-5., -3.), (0., 4.), (5., -1.)] {
                line(-8., y, x - 2., y);
                line(x + 2., y, 8., y);
                p.circle_stroke(c + vec2(x, y), 2., pen);
            }
        }
        _ => {
            p.circle_stroke(c, if tab == Tab::Clock { 8. } else { 6.3 }, pen);
            line(0., 0., 0., -4.);
            if tab == Tab::Stopwatch {
                line(-2., -9., 2., -9.);
                line(6., -5., 7., -6.);
            } else {
                line(0., 0., 3., 2.);
            }
            if tab == Tab::Alarm {
                for s in [-1., 1.] {
                    line(s * 5., -8., s * 8., -5.);
                    line(s * 4., 5., s * 6., 8.);
                }
            }
        }
    }
}

/// Return the clicked destination. Narrow windows use a scrollable strip.
pub fn show(ui: &mut Ui, selected: Tab) -> Option<Tab> {
    let mut chosen = None;
    let accent = ui.visuals().hyperlink_color;
    ui.horizontal(|ui| {
        ui.set_height(64.);
        ui.spacing_mut().item_spacing.x = 4.;
        if ui.available_width() > 940. {
            ui.add_space(12.);
            let (r, _) = ui.allocate_exact_size(vec2(28., 28.), egui::Sense::hover());
            let p = ui.painter();
            for d in [-7., 7.] {
                p.rect_filled(
                    egui::Rect::from_center_size(r.center() + vec2(0., d), vec2(26., 12.)),
                    3.,
                    accent,
                );
            }
            ui.add_space(4.);
            ui.label(egui::RichText::new("Flipoxide").size(20.).strong());
            ui.add_space((ui.available_width() - 790.).max(12.));
        }
        egui::ScrollArea::horizontal()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(56.);
                    for (i, t) in Tab::ALL.into_iter().enumerate() {
                        let active = t == selected;
                        let width = 49. + t.name().len() as f32 * 7.2;
                        let (r, res) =
                            ui.allocate_exact_size(vec2(width, 38.), egui::Sense::click());
                        let color = if active {
                            accent
                        } else if res.hovered() {
                            ui.visuals().strong_text_color()
                        } else {
                            ui.visuals().text_color()
                        };
                        let f = ui.ctx().animate_bool(res.id, active || res.hovered());
                        ui.painter().rect_filled(
                            r,
                            9.,
                            accent.gamma_multiply(f * if active { 0.14 } else { 0.07 }),
                        );
                        icon(ui, t, r.left_center() + vec2(20., 0.), color);
                        ui.painter().text(
                            r.left_center() + vec2(36., 0.),
                            egui::Align2::LEFT_CENTER,
                            t.name(),
                            egui::FontId::proportional(14.),
                            color,
                        );
                        res.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::WidgetType::SelectableLabel,
                                true,
                                active,
                                t.name(),
                            )
                        });
                        if res.clicked() {
                            chosen = Some(t);
                        }
                        res.on_hover_text(format!("{}  ·  {}", t.name(), i + 1));
                    }
                });
            });
    });
    chosen
}
