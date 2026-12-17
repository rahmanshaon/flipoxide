//! Monotonic elapsed time and cumulative split records.
use std::time::{Duration, Instant};

/// Stopwatch with an accumulated duration across pauses.
#[derive(Default)]
pub struct Stopwatch {
    since: Option<Instant>,
    bank: Duration,
    /// Elapsed time at each lap boundary.
    pub splits: Vec<Duration>,
}
impl Stopwatch {
    /// Whether time is advancing.
    pub fn running(&self) -> bool {
        self.since.is_some()
    }
    /// Sample elapsed time without relying on frame frequency.
    pub fn elapsed(&self, now: Instant) -> Duration {
        self.bank
            + self
                .since
                .map_or(Duration::ZERO, |t| now.saturating_duration_since(t))
    }
    /// Start or pause.
    pub fn toggle(&mut self, now: Instant) {
        self.bank = self.elapsed(now);
        self.since = if self.running() { None } else { Some(now) };
    }
    /// Record a split while running.
    pub fn lap(&mut self, now: Instant) {
        if self.running() {
            self.splits.push(self.elapsed(now));
        }
    }
    /// Lap length given its zero-based ordinal.
    pub fn length(&self, i: usize) -> Duration {
        self.splits[i]
            - if i == 0 {
                Duration::ZERO
            } else {
                self.splits[i - 1]
            }
    }
    /// Tab-separated spreadsheet data.
    pub fn export(&self) -> String {
        use std::fmt::Write;
        let mut out = "Lap\tDuration\tSplit\n".to_owned();
        for (i, d) in self.splits.iter().enumerate() {
            let _ = writeln!(out, "{}\t{}\t{}", i + 1, format(self.length(i)), format(*d));
        }
        out
    }
}

/// Format total minutes, seconds and hundredths.
pub fn format(d: Duration) -> String {
    format!(
        "{:02}:{:02}.{:02}",
        d.as_secs() / 60,
        d.as_secs() % 60,
        d.subsec_millis() / 10
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_resume_and_split() {
        let t = Instant::now();
        let mut w = Stopwatch::default();
        w.toggle(t);
        w.lap(t + Duration::from_secs(2));
        w.toggle(t + Duration::from_secs(3));
        w.toggle(t + Duration::from_secs(8));
        w.lap(t + Duration::from_secs(10));
        assert_eq!(w.length(1), Duration::from_secs(3));
        assert!(w.export().contains("2\t00:03.00\t00:05.00"));
    }
}
