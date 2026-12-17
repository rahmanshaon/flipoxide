//! Locally synthesized, softly enveloped notification sounds.
use rodio::{buffer::SamplesBuffer, OutputStream, OutputStreamHandle, Source};
use std::f32::consts::TAU;

const RATE: u32 = 44100;
/// Alarm and timer sound names.
pub const TONES: [&str; 3] = ["Chime", "Ripple", "Beacon"];

/// Audio output is optional on computers without an available device.
#[derive(Default)]
pub struct Audio {
    device: Option<(OutputStream, OutputStreamHandle)>,
    failed: bool,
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
        if gain <= 0. || self.failed {
            return;
        }
        self.connect();
        if let Some((_, handle)) = &self.device {
            if let Err(err) = handle.play_raw(samples(tone).amplify(gain)) {
                eprintln!("Playback failed: {err}");
                self.device = None;
            }
        }
    }
    fn connect(&mut self) {
        if self.device.is_none() && !self.failed {
            match OutputStream::try_default() {
                Ok(device) => self.device = Some(device),
                Err(err) => {
                    self.failed = true;
                    eprintln!("Sound unavailable: {err}");
                }
            }
        }
    }
    /// Start or adjust a looping alarm.
    pub fn ring(&mut self, tone: usize, gain: f32) {
        self.connect();
        if self.ringing.is_none() {
            if let Some((_, handle)) = &self.device {
                if let Ok(sink) = rodio::Sink::try_new(handle) {
                    sink.set_volume(gain);
                    sink.append(samples(Some(tone)).repeat_infinite());
                    self.ringing = Some(sink);
                }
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
    fn sounds_have_headroom() {
        for t in [None, Some(0), Some(1), Some(2)] {
            let peak = samples(t).map(f32::abs).fold(0., f32::max);
            assert!((0.01..1.).contains(&peak));
        }
    }
}
