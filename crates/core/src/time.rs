//! Times are UTC milliseconds since 1970. The host supplies "now".

use learning_studio_proto::v1::Event;

pub type Millis = i64;
pub const DAY: Millis = 86_400_000;

/// The UTC day number, for "on a later day" rules.
pub fn day(at: Millis) -> i64 {
    at.div_euclid(DAY)
}

pub fn days_between(from: Millis, to: Millis) -> f64 {
    (to - from).max(0) as f64 / DAY as f64
}

/// `None` when the event has no usable time.
pub fn event_time(event: &Event) -> Option<Millis> {
    let at = event.at.as_ref()?;
    at.seconds
        .checked_mul(1000)?
        .checked_add(i64::from(at.nanos) / 1_000_000)
}
