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
    help: bool,
    activity: Instant,
    settings: Settings,
    saved: Settings,
    #[cfg(windows)]
    window_opacity: crate::windows::Opacity,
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
            help: false,
            activity: Instant::now(),
            tab: settings.behavior.start,
            saved: settings.clone(),
            #[cfg(windows)]
            window_opacity: Default::default(),
            settings,
        }
    }
}

impl Flipoxide {
    fn shortcuts(&mut self, ctx: &egui::Context, now: Instant, full: bool) {
        use egui::Key::{
            Comma, Escape, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Questionmark, Slash, Space, F,
            L, R,
        };
        if self.ringing.is_some() || self.prefs.confirming() {
            return;
        }
        // A full key chord can arrive in one frame. Use its original modifiers,
        // even if the user has already released Ctrl or Shift by repaint time.
        let modifiers_for = |wanted| {
            ctx.input(|i| {
                i.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } if *key == wanted => Some(*modifiers),
                    _ => None,
                })
            })
        };
        if modifiers_for(Escape).is_some() {
            if self.help {
                self.help = false;
            } else if full {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            }
            return;
        }
        if ctx.wants_keyboard_input() {
            return;
        }
        let pressed = |key| modifiers_for(key).is_some_and(|m| !m.command && !m.ctrl && !m.alt);
        if pressed(Questionmark)
            || modifiers_for(Slash).is_some_and(|m| m.shift && !m.ctrl && !m.alt && !m.command)
        {
            self.help = !self.help;
        }
        if self.help {
            return;
        }
        if modifiers_for(Comma).is_some_and(|m| (m.command || m.ctrl) && !m.alt) {
            self.tab = Tab::Settings;
            return;
        }
        if pressed(F) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
        }
        for (key, tab) in [Num1, Num2, Num3, Num4, Num5, Num6, Num7]
            .into_iter()
            .zip(Tab::ALL)
        {
            if pressed(key) {
                self.tab = tab;
            }
        }
        match self.tab {
            Tab::Stopwatch => {
                if pressed(Space) {
                    self.watch.toggle(now);
                }
                if pressed(R) {
                    self.watch = Stopwatch::default();
                }
                if pressed(L) {
                    self.watch.lap(now);
                }
            }
            Tab::Timer => {
                let t = &mut self.timers.items[self.timers.selected];
                if pressed(Space) {
                    t.toggle(now);
                }
                if pressed(R) {
                    t.reset();
                }
            }
            Tab::Study => {
                if pressed(Space) {
                    self.study.toggle(now);
                }
                if pressed(R) {
                    self.study.reset();
                }
            }
            _ => {}
        }
    }
    fn help_overlay(&mut self, ctx: &egui::Context) {
        if self.help {
            let modal = egui::Modal::new(egui::Id::new("shortcuts")).show(ctx, |ui| {
                ui.heading("Keyboard shortcuts");
                ui.add_space(8.);
                egui::Grid::new("keys").spacing([24., 10.]).show(ui, |ui| {
                    for (key, label) in [
                        ("1 – 7", "Switch tabs"),
                        ("Space", "Start or pause"),
                        ("R", "Reset"),
                        ("L", "Record a lap"),
                        ("F", "Toggle fullscreen"),
                        ("Esc", "Leave fullscreen"),
                        ("Ctrl + ,", "Open settings"),
                        ("?", "Show shortcuts"),
                    ] {
                        ui.monospace(key);
                        ui.label(label);
                        ui.end_row();
                    }
                });
                ui.add_space(12.);
                ui.button("Close").clicked()
            });
            if modal.should_close() || modal.inner {
                self.help = false;
            }
        }
    }
}
impl eframe::App for Flipoxide {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        self.window_opacity
            .apply(_frame, self.settings.appearance.opacity);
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
            crate::notifications::send(&self.settings.sound, &self.notice);
        }
        for t in &mut self.timers.items {
            if t.tick(now) {
                self.audio
                    .play(Some(self.settings.sound.timer), self.settings.sound.volume);
                self.notice = format!("{} finished", t.name);
                crate::notifications::send(&self.settings.sound, &self.notice);
            }
        }
        if !self.notice.is_empty() {
            crate::ui::components::toast::notify(ctx, std::mem::take(&mut self.notice));
        }
        self.countdown.tick(wall);
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        if ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::PointerMoved(_)
                        | egui::Event::PointerButton { .. }
                        | egui::Event::Key { .. }
                        | egui::Event::MouseWheel { .. }
                )
            })
        }) {
            self.activity = now;
        }
        self.shortcuts(ctx, now, full);
        let hidden = full
            && self.settings.behavior.hide
            && !self.help
            && self.ringing.is_none()
            && !matches!(self.tab, Tab::Alarm | Tab::Settings)
            && now.duration_since(self.activity) >= Duration::from_secs(3);
        if hidden {
            ctx.set_cursor_icon(egui::CursorIcon::None);
        }
        if !hidden {
            egui::TopBottomPanel::top("navigation")
                .exact_height(64.)
                .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 0)))
                .show(ctx, |ui| {
                    #[cfg(not(windows))]
                    ui.set_opacity(self.settings.appearance.opacity);
                    if let Some(tab) = tab_bar::show(ui, self.tab, &mut self.help) {
                        self.tab = tab;
                    }
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 12)))
            .show(ctx, |ui| {
                #[cfg(not(windows))]
                ui.set_opacity(self.settings.appearance.opacity);
                match self.tab {
                    Tab::Clock => {
                        tabs::clock_tab::show(ui, &mut self.settings, wall, hidden);
                    }
                    Tab::Stopwatch => {
                        tabs::stopwatch_tab::show(ui, &mut self.watch, &self.settings, now, hidden)
                    }
                    Tab::Timer => {
                        tabs::timer_tab::show(ui, &mut self.timers, &self.settings, now, hidden)
                    }
                    Tab::Countdown => tabs::countdown_tab::show(
                        ui,
                        &mut self.countdown,
                        &mut self.settings,
                        wall,
                        hidden,
                    ),
                    Tab::Study => tabs::study_tab::show(
                        ui,
                        &mut self.study,
                        &mut self.settings,
                        now,
                        wall.date_naive(),
                        hidden,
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
                crate::notifications::send(&self.settings.sound, &a.label);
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
            crate::ui::components::toast::feedback(ctx);
            self.help_overlay(ctx);
            self.prefs.overlays(ctx, &mut self.settings);
            // An imported list may replace the event at the same index.
            if self.tab != Tab::Countdown && self.settings.targets != self.saved.targets {
                self.countdown.select(0, &self.settings.targets);
            }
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
                crate::ui::components::toast::notify(
                    ctx,
                    format!("Unable to save preferences · {err}"),
                );
            }
            self.saved = self.settings.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_uses_modifiers_at_key_down() {
        let ctx = egui::Context::default();
        let mut app = Flipoxide::new(&ctx, Settings::default());
        for (key, expected) in [
            (egui::Key::Num2, Tab::Clock),
            (egui::Key::Comma, Tab::Settings),
        ] {
            let input = egui::RawInput {
                modifiers: egui::Modifiers::NONE,
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::CTRL,
                }],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.shortcuts(ctx, Instant::now(), false));
            assert_eq!(app.tab, expected);
        }
    }
}
