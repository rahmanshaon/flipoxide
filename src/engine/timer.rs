//! Independent monotonic countdowns.
use std::time::{Duration, Instant};

/// Duration timer with a reusable original interval.
pub struct Timer {
    /// Editable timer name.
    pub name: String,
    /// Configured interval in seconds.
    pub seconds: u64,
    remaining: Duration,
    end: Option<Instant>,
}

impl Timer {
    /// Create a five-minute timer.
    pub fn new(number: usize) -> Self {
        Self {
            name: format!("Timer {number}"),
            seconds: 300,
            remaining: Duration::from_secs(300),
            end: None,
        }
    }
    /// Remaining duration, including fractions across pauses.
    pub fn left(&self, now: Instant) -> Duration {
        self.end
            .map_or(self.remaining, |end| end.saturating_duration_since(now))
    }
    /// Whether the timer is advancing.
    pub fn running(&self) -> bool {
        self.end.is_some()
    }
    /// Stop and restore the configured time.
    pub fn reset(&mut self) {
        self.end = None;
        self.remaining = Duration::from_secs(self.seconds);
    }
    /// Pause, resume or restart a finished timer.
    pub fn toggle(&mut self, now: Instant) {
        if self.running() {
            self.remaining = self.left(now);
            self.end = None;
        } else if self.seconds != 0 {
            if self.remaining.is_zero() {
                self.reset();
            }
            self.end = now.checked_add(self.remaining);
        }
    }
    /// Deliver one completion event even if several frames were missed.
    pub fn tick(&mut self, now: Instant) -> bool {
        if self.running() && self.left(now).is_zero() {
            self.end = None;
            self.remaining = Duration::ZERO;
            true
        } else {
            false
        }
    }
}

/// Always keep one editable timer.
pub struct Timers {
    /// Active and paused durations.
    pub items: Vec<Timer>,
    /// Displayed index.
    pub selected: usize,
}

impl Default for Timers {
    fn default() -> Self {
        Self {
            items: vec![Timer::new(1)],
            selected: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_preserves_fraction_and_finish_fires_once() {
        let t = Instant::now();
        let mut timer = Timer::new(1);
        timer.toggle(t);
        timer.toggle(t + Duration::from_millis(500));
        timer.toggle(t + Duration::from_secs(10));
        assert!(!timer.tick(t + Duration::from_secs(309)));
        assert!(timer.tick(t + Duration::from_millis(309500)));
        assert!(!timer.tick(t + Duration::from_secs(320)));
        timer.reset();
        assert_eq!(timer.left(t).as_secs(), 300);
    }
}
