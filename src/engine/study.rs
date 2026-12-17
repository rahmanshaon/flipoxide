//! Pomodoro phases and local daily totals.
use chrono::{DateTime, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

/// Focus seconds and completed sessions on one date.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Day {
    /// Focus time in seconds.
    pub seconds: u64,
    /// Completed sessions.
    pub sessions: u32,
}

/// Persisted study preferences and history.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    /// Focus, short and long durations in minutes.
    pub minutes: [u32; 3],
    /// Long break cadence.
    pub every: u32,
    /// Start the next phase immediately.
    pub auto: bool,
    /// Optional study label.
    pub subject: String,
    /// Daily goal in minutes.
    pub goal: u32,
    /// Local dated totals.
    pub days: BTreeMap<NaiveDate, Day>,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            minutes: [25, 5, 15],
            every: 4,
            auto: false,
            subject: String::new(),
            goal: 120,
            days: BTreeMap::new(),
        }
    }
}
impl Plan {
    /// Consecutive days of focus, including yesterday if today is still empty.
    pub fn streak(&self, today: NaiveDate) -> usize {
        let mut date = Some(today);
        if !self.days.contains_key(&today) {
            date = today.pred_opt();
        }
        let mut count = 0;
        while let Some(d) = date {
            if self.days.get(&d).is_none_or(|day| day.seconds == 0) {
                break;
            }
            count += 1;
            date = d.pred_opt();
        }
        count
    }
}

/// Current phase and monotonic progress.
#[derive(Default)]
pub struct Study {
    phase: usize,
    /// Completed sessions in this run.
    pub count: u64,
    since: Option<Instant>,
    elapsed: Duration,
}

impl Study {
    /// Name of the current phase.
    pub fn label(&self) -> &'static str {
        ["Focus", "Short break", "Long break"][self.phase]
    }
    /// Whether time is being counted.
    pub fn running(&self) -> bool {
        self.since.is_some()
    }
    /// Configured interval minus time already spent.
    pub fn left(&self, p: &Plan) -> Duration {
        Duration::from_secs(p.minutes[self.phase].clamp(1, 240) as u64 * 60)
            .saturating_sub(self.elapsed)
    }
    /// Pause or resume after updating progress.
    pub fn toggle(&mut self, now: Instant) {
        self.since = if self.running() { None } else { Some(now) };
    }
    /// Reset this interval while retaining session history.
    pub fn reset(&mut self) {
        self.since = None;
        self.elapsed = Duration::ZERO;
    }
    /// Advance through elapsed phases, carrying overshoot to the next interval.
    pub fn tick(&mut self, p: &mut Plan, now: Instant, wall: DateTime<Local>) -> bool {
        let Some(last) = self.since else {
            return false;
        };
        let mut delta = now.saturating_duration_since(last);
        self.since = Some(now);
        let mut completed = false;
        loop {
            let used = delta.min(self.left(p));
            let before = self.elapsed.as_secs();
            self.elapsed += used;
            delta -= used;
            let end = wall - chrono::Duration::milliseconds(delta.as_millis() as i64);
            if self.phase == 0 {
                let mut credit = self.elapsed.as_secs() - before;
                let mut cursor = end;
                while credit > 0 {
                    let date = (cursor - chrono::Duration::nanoseconds(1)).date_naive();
                    let midnight = date
                        .and_hms_opt(0, 0, 0)
                        .and_then(|dt| dt.and_local_timezone(Local).earliest());
                    let chunk = midnight
                        .map_or(credit, |t| (cursor - t).num_seconds().max(1) as u64)
                        .min(credit);
                    let day = p.days.entry(date).or_default();
                    day.seconds = day.seconds.saturating_add(chunk);
                    cursor -= chrono::Duration::seconds(chunk as i64);
                    credit -= chunk;
                }
            }
            if !self.left(p).is_zero() {
                break;
            }
            completed = true;
            if self.phase == 0 {
                let day = p
                    .days
                    .entry((end - chrono::Duration::nanoseconds(1)).date_naive())
                    .or_default();
                day.sessions = day.sessions.saturating_add(1);
                self.count += 1;
                self.phase = if self.count.is_multiple_of(p.every.max(1) as u64) {
                    2
                } else {
                    1
                };
            } else {
                self.phase = 0;
            }
            self.elapsed = Duration::ZERO;
            if !p.auto {
                self.since = None;
                break;
            }
            if delta.is_zero() {
                break;
            }
        }
        completed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cycle_with_overshoot() {
        let mut p = Plan {
            minutes: [1, 1, 2],
            auto: true,
            every: 2,
            ..Plan::default()
        };
        let mut s = Study::default();
        let t = Instant::now();
        s.toggle(t);
        assert!(s.tick(&mut p, t + Duration::from_secs(185), Local::now()));
        assert_eq!(s.label(), "Long break");
        assert_eq!(s.left(&p).as_secs(), 115);
        assert_eq!(p.days.values().map(|d| d.seconds).sum::<u64>(), 120);
        p.auto = false;
        s.tick(&mut p, t + Duration::from_secs(300), Local::now());
        assert!(!s.running());
        assert_eq!(s.label(), "Focus");
    }
}
