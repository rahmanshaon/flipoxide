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
    prefs: tabs::settings_tab::Preferences,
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
            prefs: Default::default(),
            tab: settings.behavior.start,
            saved: settings.clone(),
            settings,
        }
    }
}

impl eframe::App for Flipoxide {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        crate::ui::components::card_panel::background(ctx, &self.settings);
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
        egui::TopBottomPanel::top("navigation")
            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 0)))
            .show(ctx, |ui| {
                ui.set_opacity(self.settings.appearance.opacity);
                if let Some(tab) = tab_bar::show(ui, self.tab) {
                    self.tab = tab;
                }
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 12)))
            .show(ctx, |ui| {
                ui.set_opacity(self.settings.appearance.opacity);
                match self.tab {
                    Tab::Clock => {
                        tabs::clock_tab::show(ui, &mut self.settings, wall, false);
                    }
                    Tab::Stopwatch => {
                        tabs::stopwatch_tab::show(ui, &mut self.watch, &self.settings, now)
                    }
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
                        self.prefs.show(ui, &mut self.settings, &mut self.audio);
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
        } else {
            self.prefs.overlays(ctx, &mut self.settings);
        }
        if self.settings.behavior.top != self.saved.behavior.top {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                if self.settings.behavior.top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                },
            ));
        }
        if self.settings.behavior.remember {
            if let Some(bounds) = ctx.input(|i| {
                let v = i.viewport();
                if v.fullscreen == Some(true)
                    || v.minimized == Some(true)
                    || v.maximized == Some(true)
                {
                    return None;
                }
                let pos = v.outer_rect?.min;
                let size = v.inner_rect?.size();
                Some([pos.x, pos.y, size.x, size.y])
            }) {
                self.settings.bounds = Some(bounds);
            }
        } else {
            self.settings.bounds = None;
        }
        if self.settings != self.saved {
            if self.settings.theme != self.saved.theme {
                self.settings.palette().apply(ctx);
            }
            if let Err(err) =
                persistence::path().and_then(|p| persistence::write(&p, &self.settings))
            {
                eprintln!("Unable to save preferences: {err}");
            }
            self.saved = self.settings.clone();
        }
    }
}
