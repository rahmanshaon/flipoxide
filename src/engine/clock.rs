//! Local time decomposition and formatting.
use chrono::{NaiveTime, Timelike};

/// Hour, minute, second and optional meridiem marker.
pub fn dial(time: NaiveTime, h24: bool) -> ([u64; 3], &'static str) {
    let (pm, hour) = time.hour12();
    let h = if h24 { time.hour() } else { hour };
    let marker = if h24 {
        ""
    } else if pm {
        "PM"
    } else {
        "AM"
    };
    (
        [h as u64, time.minute() as u64, time.second() as u64],
        marker,
    )
}

/// Available calendar formats.
pub const DATES: [&str; 4] = ["%A, %B %-d, %Y", "%a, %-d %b %Y", "%Y-%m-%d", "%d/%m/%Y"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn midnight_and_noon() {
        let end = NaiveTime::from_hms_opt(23, 59, 59).expect("valid time");
        let next = end + chrono::Duration::seconds(1);
        assert_eq!(dial(end, true), ([23, 59, 59], ""));
        assert_eq!(dial(next, false), ([12, 0, 0], "AM"));
        assert_eq!(
            dial(next + chrono::Duration::hours(12), false),
            ([12, 0, 0], "PM")
        );
    }
}
