//! Desktop shell and navigation.
use crate::engine::countdown::Countdown;
use crate::engine::stopwatch::Stopwatch;
use crate::engine::study::Study;
use crate::engine::timer::Timers;
use crate::ui::tabs;
use crate::{
    state::{persistence, settings::Settings},
    ui::components::tab_bar::{self, Tab},
};
use chrono::Local;
use eframe::egui;
use std::time::Duration;
use std::time::Instant;

/// State shared by all seven views.
pub struct Flipoxide {
    tab: Tab,
    watch: Stopwatch,
    timers: Timers,
    notice: String,
    countdown: Countdown,
    study: Study,
    audio: crate::audio::Audio,
    ringing: Option<(Instant, bool)>,
    settings: Settings,
    saved: Settings,
}

impl Flipoxide {
    /// Set up the UI with the last saved preferences.
    pub fn new(ctx: &egui::Context, settings: Settings) -> Self {
        crate::ui::components::flip_digit::install(ctx);
        settings.palette().apply(ctx);

        Self {
            watch: Stopwatch::default(),
            timers: Timers::default(),
            notice: String::new(),
            countdown: Countdown::new(Local::now()),
            study: Study::default(),
            audio: Default::default(),
            ringing: None,
            tab: settings.behavior.start,
            saved: settings.clone(),
            settings,
        }
    }
}

impl eframe::App for Flipoxide {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let now = Instant::now();
        let wall = Local::now();
        ctx.request_repaint_after(Duration::from_millis(
            1000 - wall.timestamp_subsec_millis() as u64,
        ));
        if self.study.tick(&mut self.settings.study, now, wall) {
            self.audio
                .play(Some(self.settings.sound.timer), self.settings.sound.volume);
            self.notice = format!("Phase complete · {} next", self.study.label());
        }
        for t in &mut self.timers.items {
            if t.tick(now) {
                self.audio
                    .play(Some(self.settings.sound.timer), self.settings.sound.volume);
                self.notice = format!("{} finished", t.name);
            }
        }
        if !self.notice.is_empty() {
            egui::TopBottomPanel::bottom("notice").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.notice);
                    if ui.button("Dismiss").clicked() {
                        self.notice.clear();
                    }
                });
            });
        }
        self.countdown.tick(wall);
        egui::TopBottomPanel::top("navigation").show(ctx, |ui| {
            if let Some(tab) = tab_bar::show(ui, self.tab) {
                self.tab = tab;
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Clock => {
                tabs::clock_tab::show(ui, &mut self.settings, wall, false);
            }
            Tab::Stopwatch => tabs::stopwatch_tab::show(ui, &mut self.watch, &self.settings, now),
            Tab::Timer => tabs::timer_tab::show(ui, &mut self.timers, &self.settings, now),
            Tab::Countdown => {
                tabs::countdown_tab::show(ui, &mut self.countdown, &mut self.settings, wall)
            }
            Tab::Study => tabs::study_tab::show(
                ui,
                &mut self.study,
                &mut self.settings,
                now,
                wall.date_naive(),
            ),
            Tab::Alarm => tabs::alarm_tab::show(ui, &mut self.settings, wall),
            Tab::Settings => {
                for (i, name) in crate::theme::presets::NAMES.iter().enumerate() {
                    if ui
                        .selectable_label(self.settings.theme.index == i, *name)
                        .on_hover_text(format!(
                            "Digit contrast {:.1} to 1",
                            self.settings.palette().contrast()
                        ))
                        .clicked()
                    {
                        self.settings.theme.index = i;
                    }
                }
                ui.checkbox(&mut self.settings.sound.tick, "Flip tick");
                for (i, name) in crate::audio::TONES.iter().enumerate() {
                    if ui.button(*name).clicked() {
                        self.audio.play(Some(i), self.settings.sound.volume);
                    }
                }
            }
        });
        if ctx
            .data_mut(|d| d.remove_temp::<bool>(egui::Id::new("flip-click")))
            .is_some()
        {
            self.audio.play(None, self.settings.sound.volume);
        }
        if let Some(index) = self.settings.alarms.iter_mut().position(|a| a.ready(wall)) {
            let a = &mut self.settings.alarms[index];
            let (started, missed) = *self.ringing.get_or_insert_with(|| {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                    egui::UserAttentionType::Critical,
                ));
                (now, a.due.is_some_and(|t| (wall - t).num_seconds() > 60))
            });
            let gain = if a.fade {
                (now.duration_since(started).as_secs_f32() / 30.).clamp(0.08, 1.)
            } else {
                1.
            };
            self.audio
                .ring(a.tone, a.volume * self.settings.sound.volume * gain);
            if let Some(snooze) = tabs::alarm_tab::ringing(ctx, a, missed) {
                self.audio.silence();
                a.dismiss(wall, snooze);
                self.ringing = None;
                self.notice = if snooze {
                    "Alarm snoozed"
                } else {
                    "Alarm dismissed"
                }
                .into();
            }
        }
        if self.settings != self.saved {
            self.settings.palette().apply(ctx);
            if let Err(err) =
                persistence::path().and_then(|p| persistence::write(&p, &self.settings))
            {
                eprintln!("Unable to save preferences: {err}");
            }
            self.saved = self.settings.clone();
        }
    }
}
