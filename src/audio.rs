//! Locally synthesized, softly enveloped notification sounds.
use rodio::{buffer::SamplesBuffer, OutputStream, OutputStreamHandle, Source};
use std::{
    f32::consts::TAU,
    time::{Duration, Instant},
};

const RATE: u32 = 44100;
/// Alarm and timer sound names.
pub const TONES: [&str; 3] = ["Chime", "Ripple", "Beacon"];

/// Audio output is optional on computers without an available device.
#[derive(Default)]
pub struct Audio {
    device: Option<(OutputStream, OutputStreamHandle)>,
    retry_at: Option<Instant>,
    ringing: Option<rodio::Sink>,
}

fn samples(tone: Option<usize>) -> SamplesBuffer<f32> {
    let len = if tone.is_some() { RATE * 2 } else { RATE / 25 };
    let wave = (0..len)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            if let Some(index) = tone {
                let notes = match index {
                    1 => [523.25, 659.25, 784.],
                    2 => [880., 660., 880.],
                    _ => [659.25, 987.77, 1318.51],
                };
                notes
                    .into_iter()
                    .enumerate()
                    .map(|(n, hz)| {
                        let x = (t - n as f32 * 0.22).max(0.);
                        let phase = TAU * x * hz;
                        (phase.sin() + 0.16 * (phase * 2.01).sin())
                            * (x * 140.).min(1.)
                            * (-3.9 * x).exp()
                            * 0.42
                    })
                    .sum::<f32>()
            } else {
                let click = (t * TAU * (1350. - 9800. * t)).sin() + 0.46 * (t * TAU * 350.).sin();
                0.20 * click * (-155. * t).exp()
            }
        })
        .collect::<Vec<_>>();
    SamplesBuffer::new(1, RATE, wave)
}

impl Audio {
    /// Play a tone, or the short mechanical click when no tone is given.
    pub fn play(&mut self, tone: Option<usize>, gain: f32) {
        if gain <= 0. {
            return;
        }
        self.connect();
        if let Some((_, handle)) = &self.device {
            if let Err(err) = handle.play_raw(samples(tone).amplify(gain)) {
                eprintln!("Playback failed: {err}");
                self.disconnect(Instant::now());
            }
        }
    }
    fn connect(&mut self) {
        self.connect_with(Instant::now(), OutputStream::try_default);
    }

    fn disconnect(&mut self, now: Instant) {
        self.silence();
        self.device = None;
        // A missing endpoint may come back after resume or a headset change.
        // Limit retries even when the ringing overlay repaints every frame.
        self.retry_at = Some(now + Duration::from_secs(2));
    }

    fn connect_with(
        &mut self,
        now: Instant,
        open: impl FnOnce() -> Result<(OutputStream, OutputStreamHandle), rodio::StreamError>,
    ) {
        if self.device.is_some() || self.retry_at.is_some_and(|until| now < until) {
            return;
        }
        match open() {
            Ok(device) => {
                self.device = Some(device);
                self.retry_at = None;
            }
            Err(err) => {
                if self.retry_at.is_none() {
                    eprintln!("Sound unavailable: {err}");
                }
                self.disconnect(now);
            }
        }
    }
    /// Start or adjust a looping alarm.
    pub fn ring(&mut self, tone: usize, gain: f32) {
        if gain <= 0. {
            self.silence();
            return;
        }
        self.connect();
        if self.ringing.is_none() {
            if let Some((_, handle)) = &self.device {
                let Ok(sink) = rodio::Sink::try_new(handle) else {
                    self.disconnect(Instant::now());
                    return;
                };
                sink.set_volume(gain);
                sink.append(samples(Some(tone)).repeat_infinite());
                self.ringing = Some(sink);
            }
        }
        if let Some(sink) = &self.ringing {
            sink.set_volume(gain);
        }
    }
    /// Stop the current alarm immediately.
    pub fn silence(&mut self) {
        self.ringing = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_output_is_retried_after_a_bounded_delay() {
        let now = Instant::now();
        let mut audio = Audio::default();
        let mut attempts = 0;
        for ms in [0, 16, 500, 1999, 2000, 2016] {
            audio.connect_with(now + Duration::from_millis(ms), || {
                attempts += 1;
                Err(rodio::StreamError::NoDevice)
            });
        }
        assert_eq!(attempts, 2);
    }

    #[test]
    fn sounds_have_headroom() {
        for t in [None, Some(0), Some(1), Some(2)] {
            let peak = samples(t).map(f32::abs).fold(0., f32::max);
            assert!((0.01..1.).contains(&peak));
        }
    }
}
