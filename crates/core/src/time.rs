//! Times are UTC milliseconds since 1970. The host supplies "now".

use learning_studio_proto::{Timestamp, v1::Event};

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
