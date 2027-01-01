//! Times are UTC milliseconds since 1970. The host supplies "now".

use learning_studio_proto::{Timestamp, v1::Event};

use crate::error::{Result, refused};
use crate::events::date;

pub type Millis = i64;
pub const DAY: Millis = 86_400_000;

/// The UTC day number, for "on a later day" rules.
pub fn day(at: Millis) -> i64 {
    at.div_euclid(DAY)
}

pub fn days_between(from: Millis, to: Millis) -> f64 {
    (to - from).max(0) as f64 / DAY as f64
}

pub fn millis(at: &Timestamp) -> Option<Millis> {
    at.seconds
        .checked_mul(1000)?
        .checked_add(i64::from(at.nanos) / 1_000_000)
}

pub fn timestamp(at: Millis) -> Timestamp {
    Timestamp {
        seconds: at.div_euclid(1000),
        nanos: (at.rem_euclid(1000) * 1_000_000) as i32,
    }
}

/// `None` when the event has no usable time.
pub fn event_time(event: &Event) -> Option<Millis> {
    millis(event.at.as_ref()?)
}

/// The day number where the learner was. Without an offset it is the UTC day.
pub fn local_day(at: Millis, utc_offset_minutes: Option<i32>) -> i64 {
    day(local(at, utc_offset_minutes))
}

/// `at` moved so that UTC date arithmetic on it gives the learner's own date.
pub fn local(at: Millis, utc_offset_minutes: Option<i32>) -> Millis {
    // No place is further from UTC than 14 hours.
    let minutes = utc_offset_minutes.unwrap_or(0).clamp(-14 * 60, 14 * 60);
    at.saturating_add(i64::from(minutes) * 60_000)
}

/// Refuses an offset no place has.
pub fn check_offset(utc_offset_minutes: Option<i32>) -> Result<()> {
    if utc_offset_minutes.is_some_and(|m| m.unsigned_abs() > 14 * 60) {
        return refused("the UTC offset is out of range");
    }
    Ok(())
}

/// The full local time with its offset, as stored: `2027-01-05T09:00:00.000-05:00`.
/// Without an offset it is the UTC time, marked `Z`.
pub fn rfc3339(at: Millis, utc_offset_minutes: Option<i32>) -> String {
    let there = local(at, utc_offset_minutes);
    let (year, month, day) = date(there);
    let ms = there.rem_euclid(DAY);
    let (hour, minute) = (ms / 3_600_000, ms / 60_000 % 60);
    let (second, milli) = (ms / 1000 % 60, ms % 1000);
    let zone = match utc_offset_minutes {
        None => "Z".to_string(),
        Some(offset) => {
            let sign = if offset < 0 { '-' } else { '+' };
            let offset = offset.unsigned_abs();
            format!("{sign}{:02}:{:02}", offset / 60, offset % 60)
        }
    };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milli:03}{zone}")
}
