//! Cross-platform rendering smoke tests without a window server or audio device.
use crate::{
    audio::Audio,
    engine::{
        alarm::Alarm, countdown::Countdown, stopwatch::Stopwatch, study::Study, timer::Timers,
    },
    state::settings::Settings,
    ui::{
        components::{
            flip_digit,
            tab_bar::{self, Tab},
        },
        tabs::*,
    },
};
use chrono::Local;
use eframe::egui;
use std::time::Instant;

#[test]
fn window_icon_uses_the_full_size_transparent_frame() -> image::ImageResult<()> {
    let icon = crate::app_icon()?;
    assert_eq!((icon.width, icon.height), (256, 256));
    assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    assert_eq!(icon.rgba[3], 0);
    assert!(icon
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] == 255));
    Ok(())
}

#[test]
fn render_all_views_at_small_and_4k_sizes() {
    let ctx = egui::Context::default();
    flip_digit::install(&ctx);
    let mut settings = Settings::default();
    settings.palette().apply(&ctx);
    let wall = Local::now();
    let now = Instant::now();
    settings.alarms.push(Alarm::upcoming(wall, 0));
    let mut countdown = Countdown::new(wall);
    let mut prefs = settings_tab::Preferences::default();
    let mut study = Study::default();
    let mut watch = Stopwatch::default();
    let mut timers = Timers::default();
    let mut audio = Audio::default();
    for size in [egui::vec2(350., 420.), egui::vec2(3840., 2160.)] {
        for layout in 0..4 {
            settings.appearance.layout = layout;
            for tab in Tab::ALL {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| {
                    egui::TopBottomPanel::top("bar")
                        .exact_height(64.)
                        .show(ctx, |ui| {
                            tab_bar::show(ui, tab, &mut false);
                        });
                    egui::CentralPanel::default().show(ctx, |ui| match tab {
                        Tab::Clock => {
                            clock_tab::show(ui, &mut settings, wall, false);
                        }
                        Tab::Countdown => {
                            countdown_tab::show(ui, &mut countdown, &mut settings, wall, false)
                        }
                        Tab::Alarm => alarm_tab::show(ui, &mut settings, wall),
                        Tab::Settings => prefs.show(ui, &mut settings, &mut audio),
                        Tab::Stopwatch => {
                            stopwatch_tab::show(ui, &mut watch, &settings, now, false)
                        }
                        Tab::Timer => timer_tab::show(ui, &mut timers, &settings, now, false),
                        Tab::Study => study_tab::show(
                            ui,
                            &mut study,
                            &mut settings,
                            now,
                            wall.date_naive(),
                            false,
                        ),
                    });
                });
                let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
                assert!(!primitives.is_empty(), "{tab:?} at {size:?}");
                for primitive in primitives {
                    if let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive {
                        assert!(mesh.is_valid());
                        assert!(mesh.vertices.iter().all(|v| v.pos.is_finite()));
                    }
                }
            }
        }
    }
}
