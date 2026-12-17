//! Factory preferences.
use super::settings::*;
use crate::theme::presets;
impl Default for Theme {
    fn default() -> Self {
        Self {
            index: 0,
            custom: presets::preset(0),
        }
    }
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            layout: 0,
            scale: 1.,
            radius: 14.,
            gap: 9.,
            hinge: true,
            shadows: true,
            font: 0,
            speed: 560,
            style: 0,
            gradient: false,
            opacity: 1.,
        }
    }
}
impl Default for Behavior {
    fn default() -> Self {
        Self {
            start: Default::default(),
            h24: true,
            seconds: true,
            date: true,
            zone: false,
            format: 0,
            sunday: false,
            top: false,
            fullscreen: false,
            remember: true,
            hide: true,
            drift: false,
            reduced: false,
        }
    }
}
impl Default for Sound {
    fn default() -> Self {
        Self {
            volume: 0.55,
            tick: false,
            alarm: 0,
            timer: 1,
            notify: true,
        }
    }
}
