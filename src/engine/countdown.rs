//! Calendar-based countdowns and local year boundaries.
use chrono::{DateTime, Datelike, Local, NaiveDate, TimeZone};
use serde::{Deserialize, Serialize};

/// A user-defined local calendar target.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Target {
    /// Countdown title.
    pub name: String,
    /// Local calendar date.
    pub date: NaiveDate,
    /// Seconds since midnight.
    pub seconds: u64,
}

impl Target {
    /// Construct the upcoming January first.
    pub fn new_year(now: DateTime<Local>) -> Self {
        let date = NaiveDate::from_ymd_opt(now.year() + 1, 1, 1).unwrap_or(now.date_naive());
        Self {
            name: format!("New Year {}", date.year()),
            date,
            seconds: 0,
        }
    }
    /// Resolve ambiguous times to the earlier instant, rejecting gaps.
    pub fn instant(&self) -> Option<DateTime<Local>> {
        if self.seconds >= 86400 {
            return None;
        }
        let dt = self.date.and_hms_opt(
            (self.seconds / 3600) as u32,
            (self.seconds / 60 % 60) as u32,
            (self.seconds % 60) as u32,
        )?;
        Local.from_local_datetime(&dt).earliest()
    }
    /// Remaining seconds, rounded up and clamped at zero.
    pub fn remaining(&self, now: DateTime<Local>) -> Option<u64> {
        let ms = (self.instant()? - now).num_milliseconds();
        Some((ms.max(0) as u64).div_ceil(1000))
    }
}

/// Fraction elapsed using actual local year boundaries.
pub fn progress(now: DateTime<Local>) -> f32 {
    let Some(end) = Target::new_year(now).instant() else {
        return 0.;
    };
    let Some(start) = Local.with_ymd_and_hms(now.year(), 1, 1, 0, 0, 0).earliest() else {
        return 0.;
    };
    (now - start).num_seconds() as f32 / (end - start).num_seconds().max(1) as f32
}

/// Selection and automatic rollover for the built-in target.
pub struct Countdown {
    /// A zero index selects New Year.
    pub selected: usize,
    /// Calendar entry currently being edited.
    pub draft: Target,
    /// Auto-rolling target.
    pub year: Target,
    /// Brief success message at midnight.
    pub celebration: Option<DateTime<Local>>,
}

impl Countdown {
    /// Start with the next New Year.
    pub fn new(now: DateTime<Local>) -> Self {
        let year = Target::new_year(now);
        Self {
            selected: 0,
            draft: year.clone(),
            year,
            celebration: None,
        }
    }
    /// Keep the editable name and local date tied to the selected target.
    pub fn select(&mut self, index: usize, saved: &[Target]) {
        if let Some(target) = index.checked_sub(1).and_then(|i| saved.get(i)) {
            self.selected = index;
            self.draft = target.clone();
        } else {
            self.selected = 0;
            self.draft = self.year.clone();
        }
    }
    /// Advance on year rollover, even when a different tab is open.
    pub fn tick(&mut self, now: DateTime<Local>) {
        if self.year.date.year() != now.year() + 1 {
            let pristine = self.selected == 0 && self.draft == self.year;
            self.year = Target::new_year(now);
            if pristine {
                self.draft = self.year.clone();
            }
            self.celebration = Some(now + chrono::Duration::seconds(12));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roll_at_local_midnight() {
        let midnight = Local
            .with_ymd_and_hms(2028, 1, 1, 0, 0, 0)
            .earliest()
            .expect("local midnight");
        let before = midnight - chrono::Duration::seconds(1);
        let mut c = Countdown::new(before);
        assert_eq!(c.year.remaining(before), Some(1));
        assert!(progress(before) > 0.999);
        c.tick(midnight);
        assert_eq!(c.year.date.year(), 2029);
        assert_eq!(c.draft, c.year);
        assert_eq!(progress(midnight), 0.);
        assert!(c.celebration.is_some());
    }

    #[test]
    fn editor_follows_selection_and_recovers_from_a_removed_target() {
        let mut c = Countdown::new(Local::now());
        let saved = [Target {
            name: "Afternoon".into(),
            seconds: 15 * 3600,
            ..c.year.clone()
        }];
        c.select(1, &saved);
        assert_eq!(c.draft, saved[0]);
        c.select(0, &saved);
        assert_eq!(c.draft, c.year);
        c.select(1, &[]);
        assert_eq!(c.selected, 0);
        assert_eq!(c.draft, c.year);
    }
}
