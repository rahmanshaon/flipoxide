//! Version-tolerant settings schema.
use crate::{
    theme::{presets, style::Palette},
    ui::components::tab_bar::Tab,
};
use serde::{Deserialize, Serialize};

/// User preferences and saved schedules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    /// Restored outer position and inner window dimensions in points.
    pub bounds: Option<[f32; 4]>,
    /// Durable reminders and their next occurrences.
    pub alarms: Vec<crate::engine::alarm::Alarm>,
    /// Pomodoro preferences and history.
    pub study: crate::engine::study::Plan,
    /// Saved local calendar targets.
    pub targets: Vec<crate::engine::countdown::Target>,
    /// Palette selection.
    pub theme: Theme,
    /// Display geometry.
    pub appearance: Appearance,
    /// Window and calendar options.
    pub behavior: Behavior,
    /// Playback options.
    pub sound: Sound,
}

/// Palette preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    /// Built-in palette or custom slot.
    pub index: usize,
    /// User-edited colors.
    pub custom: Palette,
}

/// Split-flap presentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    /// Horizontal, stacked, compact or minimal.
    pub layout: usize,
    /// Relative card size.
    pub scale: f32,
    /// Corner radius at standard size.
    pub radius: f32,
    /// Spacing between adjacent digits.
    pub gap: f32,
    /// Show divider and pivots.
    pub hinge: bool,
    /// Draw card shadows.
    pub shadows: bool,
    /// Numeral typeface.
    pub font: usize,
    /// Fold duration in milliseconds.
    pub speed: u32,
    /// Fold, linear or instant.
    pub style: usize,
    /// Shade the backdrop.
    pub gradient: bool,
    /// Window opacity.
    pub opacity: f32,
}

/// Clock and window preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
    /// Initial view.
    pub start: Tab,
    /// Use a 24-hour dial.
    pub h24: bool,
    /// Include seconds.
    pub seconds: bool,
    /// Include calendar line.
    pub date: bool,
    /// Include zone offset.
    pub zone: bool,
    /// Date format selection.
    pub format: usize,
    /// Sunday starts the week.
    pub sunday: bool,
    /// Pin above other windows.
    pub top: bool,
    /// Launch in fullscreen.
    pub fullscreen: bool,
    /// Restore window bounds.
    pub remember: bool,
    /// Hide controls after inactivity.
    pub hide: bool,
    /// Shift the display periodically.
    pub drift: bool,
    /// Skip animation.
    pub reduced: bool,
}

/// Audio and notification preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sound {
    /// Global gain.
    pub volume: f32,
    /// Tick on a visible flip.
    pub tick: bool,
    /// Default alarm tone.
    pub alarm: usize,
    /// Timer and study tone.
    pub timer: usize,
    /// Enable desktop alerts.
    pub notify: bool,
}

impl Settings {
    /// Resolve the selected colors.
    pub fn palette(&self) -> Palette {
        if self.theme.index == 8 {
            self.theme.custom.readable()
        } else {
            presets::preset(self.theme.index)
        }
    }

    /// Bound values read from editable files.
    pub fn normalize(&mut self) {
        for a in &mut self.alarms {
            a.tone = a.tone.min(2);
            a.seconds = a.seconds.min(86399);
            a.volume = a.volume.clamp(0., 1.);
            a.snooze = a.snooze.clamp(1, 60);
        }
        self.study.goal = self.study.goal.clamp(1, 1440);
        self.study.every = self.study.every.clamp(1, 20);
        for n in &mut self.study.minutes {
            *n = (*n).clamp(1, 240);
        }
        self.theme.index = self.theme.index.min(8);
        let a = &mut self.appearance;
        a.scale = a.scale.clamp(0.4, 1.5);
        a.radius = a.radius.clamp(0., 32.);
        a.gap = a.gap.clamp(2., 32.);
        a.speed = a.speed.clamp(100, 950);
        a.opacity = a.opacity.clamp(0.3, 1.);
        a.font = a.font.min(1);
        a.layout = a.layout.min(3);
        a.style = a.style.min(2);
        self.behavior.format = self.behavior.format.min(3);
        self.sound.volume = self.sound.volume.clamp(0., 1.);
        self.sound.alarm = self.sound.alarm.min(2);
        self.sound.timer = self.sound.timer.min(2);
    }
}
