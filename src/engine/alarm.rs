//! Local alarms with durable due times, snoozes and missed occurrences.
use chrono::{DateTime, Datelike, Duration, Local, Timelike};
use serde::{Deserialize, Serialize};

/// One persisted alarm. Repeat flags use Monday as index zero.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarm {
    /// User-defined title.
    pub label: String,
    /// Time of day in seconds.
    pub seconds: u64,
    /// Weekday selection, all false for once.
    pub days: [bool; 7],
    /// Scheduled for playback.
    pub enabled: bool,
    /// Snooze length in minutes.
    pub snooze: u32,
    /// Tone selection.
    pub tone: usize,
    /// Per-alarm gain.
    pub volume: f32,
    /// Ramp up over thirty seconds.
    pub fade: bool,
    /// Next persisted occurrence, including snooze.
    pub due: Option<DateTime<Local>>,
    /// Whether the next occurrence was set by the Snooze action.
    pub snoozed: bool,
}

impl Default for Alarm {
    fn default() -> Self {
        Self {
            label: "Wake up".into(),
            seconds: 7 * 3600,
            days: [false; 7],
            enabled: false,
            snooze: 5,
            tone: 0,
            volume: 0.8,
            fade: true,
            due: None,
            snoozed: false,
        }
    }
}

impl Alarm {
    /// Find the next valid local instant, skipping nonexistent civil times.
    pub fn schedule(&mut self, now: DateTime<Local>) {
        self.due = None;
        self.snoozed = false;
        if !self.enabled {
            return;
        }
        for n in 0..=14 {
            let Some(date) = now.date_naive().checked_add_signed(Duration::days(n)) else {
                break;
            };
            if self.days.contains(&true)
                && !self.days[date.weekday().num_days_from_monday() as usize]
            {
                continue;
            }
            let s = self.seconds;
            if let Some(dt) = date
                .and_hms_opt((s / 3600) as u32, (s / 60 % 60) as u32, (s % 60) as u32)
                .and_then(|d| d.and_local_timezone(Local).earliest())
                .filter(|x| *x > now)
            {
                self.due = Some(dt);
                return;
            }
        }
    }
    /// Resolve a ringing event and prepare the next one.
    pub fn dismiss(&mut self, now: DateTime<Local>, snooze: bool) {
        if snooze {
            self.due = Some(now + Duration::minutes(self.snooze as i64));
            self.snoozed = true;
        } else {
            self.enabled = self.days.contains(&true);
            self.schedule(now);
        }
    }
    /// Look for a due occurrence. An overdue alarm survives restarts.
    pub fn ready(&mut self, now: DateTime<Local>) -> bool {
        if self.enabled && self.due.is_none() {
            self.schedule(now);
        }
        self.enabled && self.due.is_some_and(|d| d <= now)
    }
    /// Scheduled local time as a fixed-width clock label.
    pub fn time(&self) -> String {
        let s = self.seconds;
        format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
    /// Time of the individual occurrence, which may differ after snoozing.
    pub fn ringing_time(&self) -> String {
        self.due
            .map_or_else(|| self.time(), |t| t.format("%H:%M:%S").to_string())
    }
    /// Create an alarm for one minute from now.
    pub fn upcoming(now: DateTime<Local>, tone: usize) -> Self {
        let mut a = Self {
            seconds: (now + Duration::minutes(1)).num_seconds_from_midnight() as u64,
            enabled: true,
            tone,
            ..Self::default()
        };
        a.schedule(now);
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    #[test]
    fn monday_repeats_after_snooze() {
        let t = Local
            .with_ymd_and_hms(2026, 12, 21, 6, 59, 0)
            .earliest()
            .expect("valid monday");
        let mut a = Alarm {
            enabled: true,
            ..Alarm::default()
        };
        a.days[0] = true;
        a.schedule(t);
        let later = t + Duration::minutes(6);
        assert!(a.ready(later));
        a.dismiss(later, true);
        assert!(!a.ready(later));
        assert!(a.ready(later + Duration::minutes(5)));
        a.dismiss(later + Duration::minutes(5), false);
        assert_eq!(
            a.due.map(|d| d.date_naive()),
            Some(t.date_naive() + Duration::days(7))
        );
    }
    #[test]
    fn missed_once_is_consumed_on_dismiss() {
        let now = Local::now();
        let mut a = Alarm::upcoming(now, 0);
        assert!(a.ready(now + Duration::hours(5)));
        a.dismiss(now + Duration::hours(5), false);
        assert!(!a.enabled);
    }

    #[test]
    fn snoozed_occurrence_survives_reload_without_changing_the_alarm() {
        let now = Local::now();
        let mut alarm = Alarm::upcoming(now, 0);
        let original = alarm.time();
        alarm.dismiss(now, true);
        let mut restored: Alarm =
            serde_json::from_str(&serde_json::to_string(&alarm).expect("alarm JSON"))
                .expect("saved alarm");
        let wake = now + Duration::minutes(5);
        assert!(restored.snoozed);
        assert_eq!(restored.time(), original);
        assert_eq!(restored.ringing_time(), wake.format("%H:%M:%S").to_string());
        assert!(restored.ready(wake));
        restored.dismiss(wake, false);
        assert!(!restored.enabled && !restored.snoozed && restored.due.is_none());
    }
}
