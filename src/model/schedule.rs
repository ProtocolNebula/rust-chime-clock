//! Pure scheduling logic: when does the clock chime and how many times.

use super::settings::Settings;
use chrono::{Datelike, Duration, NaiveDateTime, Timelike};

/// The next quarter-hour boundary strictly after `now` (seconds and below zeroed).
pub fn next_boundary(now: NaiveDateTime) -> NaiveDateTime {
    let base = now
        .with_second(0)
        .and_then(|d| d.with_nanosecond(0))
        .unwrap_or(now);
    let minute = base.minute();
    let to_add = 15 - (minute % 15);
    base + Duration::minutes(i64::from(to_add))
}

/// Is `hour:minute` inside the configured window? End hour only allows its `:00` chime.
/// A start greater than the end wraps over midnight.
fn in_window(start: u8, end: u8, hour: u32, minute: u32) -> bool {
    let (start, end) = (u32::from(start), u32::from(end));
    if hour == end {
        return minute == 0;
    }
    if start <= end {
        hour >= start && hour < end
    } else {
        hour >= start || hour < end
    }
}

/// How many chimes should sound at `at` (a quarter boundary), or `None` for silence.
pub fn chimes_at(settings: &Settings, at: NaiveDateTime) -> Option<u8> {
    if settings.muted {
        return None;
    }
    let minute = at.minute();
    if !settings.frequency.matches_minute(minute) {
        return None;
    }
    let day = at.weekday().num_days_from_monday() as usize;
    if !settings.weekdays[day] {
        return None;
    }
    if !in_window(settings.start_hour, settings.end_hour, at.hour(), minute) {
        return None;
    }
    Some(settings.chimes[(minute / 15) as usize % 4])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::settings::Frequency;
    use chrono::NaiveDate;

    fn dt(d: u32, h: u32, m: u32, s: u32) -> NaiveDateTime {
        // 2026-11-23 is a Monday.
        NaiveDate::from_ymd_opt(2026, 11, d)
            .unwrap()
            .and_hms_opt(h, m, s)
            .unwrap()
    }

    #[test]
    fn next_boundary_rounds_up() {
        assert_eq!(next_boundary(dt(23, 10, 0, 0)), dt(23, 10, 15, 0));
        assert_eq!(next_boundary(dt(23, 10, 14, 59)), dt(23, 10, 15, 0));
        assert_eq!(next_boundary(dt(23, 10, 44, 1)), dt(23, 10, 45, 0));
        assert_eq!(next_boundary(dt(23, 23, 50, 0)), dt(24, 0, 0, 0));
    }

    #[test]
    fn frequency_filters_minutes() {
        let mut s = Settings::default();
        s.start_hour = 0;
        s.end_hour = 23;
        s.frequency = Frequency::Hour;
        assert!(chimes_at(&s, dt(23, 10, 0, 0)).is_some());
        assert!(chimes_at(&s, dt(23, 10, 15, 0)).is_none());
        s.frequency = Frequency::HalfHour;
        assert!(chimes_at(&s, dt(23, 10, 30, 0)).is_some());
        assert!(chimes_at(&s, dt(23, 10, 45, 0)).is_none());
        s.frequency = Frequency::Quarter;
        assert!(chimes_at(&s, dt(23, 10, 45, 0)).is_some());
    }

    #[test]
    fn muted_is_silent() {
        let mut s = Settings::default();
        s.muted = true;
        assert!(chimes_at(&s, dt(23, 12, 0, 0)).is_none());
    }

    #[test]
    fn window_end_is_inclusive_on_the_hour_only() {
        let mut s = Settings::default();
        s.start_hour = 9;
        s.end_hour = 21;
        assert!(chimes_at(&s, dt(23, 8, 45, 0)).is_none());
        assert!(chimes_at(&s, dt(23, 9, 0, 0)).is_some());
        assert!(chimes_at(&s, dt(23, 20, 45, 0)).is_some());
        assert!(chimes_at(&s, dt(23, 21, 0, 0)).is_some());
        assert!(chimes_at(&s, dt(23, 21, 15, 0)).is_none());
    }

    #[test]
    fn window_wraps_over_midnight() {
        let mut s = Settings::default();
        s.start_hour = 22;
        s.end_hour = 6;
        assert!(chimes_at(&s, dt(23, 22, 0, 0)).is_some());
        assert!(chimes_at(&s, dt(23, 23, 30, 0)).is_some());
        assert!(chimes_at(&s, dt(24, 3, 15, 0)).is_some());
        assert!(chimes_at(&s, dt(24, 6, 0, 0)).is_some());
        assert!(chimes_at(&s, dt(24, 6, 15, 0)).is_none());
        assert!(chimes_at(&s, dt(24, 12, 0, 0)).is_none());
    }

    #[test]
    fn weekday_filter() {
        let mut s = Settings::default();
        s.start_hour = 0;
        s.end_hour = 23;
        s.weekdays[0] = false; // Monday
        assert!(chimes_at(&s, dt(23, 12, 0, 0)).is_none());
        assert!(chimes_at(&s, dt(24, 12, 0, 0)).is_some());
    }

    #[test]
    fn chime_count_per_slot() {
        let mut s = Settings::default();
        s.start_hour = 0;
        s.end_hour = 23;
        s.chimes = [4, 1, 2, 3];
        assert_eq!(chimes_at(&s, dt(23, 12, 0, 0)), Some(4));
        assert_eq!(chimes_at(&s, dt(23, 12, 15, 0)), Some(1));
        assert_eq!(chimes_at(&s, dt(23, 12, 30, 0)), Some(2));
        assert_eq!(chimes_at(&s, dt(23, 12, 45, 0)), Some(3));
    }
}
