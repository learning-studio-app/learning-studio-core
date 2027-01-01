//! Coming back to a topic.

use serde::Serialize;

use super::history::{History, Step, Track};
use super::memory;
use super::{Params, reason};
use crate::proto::{Event, Reason, Topic};
use crate::time::{Millis, day, days_between};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Verdict {
    /// "Ask one quick check first."
    CheckFirst,
    StillThere,
    Faded,
    Lost,
    NeverSettled,
    Weak,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Returning {
    pub verdict: Verdict,
    pub reasons: Vec<Reason>,
}

/// `None` when the topic has not returned, or did and no row of the table fits.
pub fn returning(
    events: &[Event],
    topics: &[Topic],
    topic_id: &str,
    now: Millis,
    params: &Params,
) -> Option<Returning> {
    History::new(events, topics, params).returning(topic_id, now)
}

impl History<'_> {
    pub fn returning(&self, topic_id: &str, now: Millis) -> Option<Returning> {
        let track = self.tracks.get(topic_id)?;
        verdict(track, self.pace_of(topic_id), now, &self.params)
    }
}

/// Judges the latest return, which stays on record for as long as an absence takes.
pub(super) fn verdict(track: &Track, pace: f64, now: Millis, params: &Params) -> Option<Returning> {
    let gone = |last: &Step, at: Millis| {
        let days = days_between(last.at, at);
        let recall = memory::recall(days, last.card.stability * pace);
        days >= params.return_days || recall < params.return_recall
    };
    let say = |verdict, text: &str, ids: Vec<&str>| {
        Some(Returning {
            verdict,
            reasons: vec![reason(text, ids)],
        })
    };

    let mut last: Option<&Step> = None;
    // Where the latest return began, and whether it still waits for an answer.
    let (mut start, mut waiting) = (None, false);
    for (i, used) in track.uses.iter().enumerate() {
        if !waiting && last.is_some_and(|l| gone(l, used.at)) {
            (start, waiting) = (Some(i), true);
        }
        if let Some(answer) = used.answer {
            (last, waiting) = (Some(&track.answers[answer]), false);
        }
    }
    let last = last?;
    let check = "ask one quick check first";
    if waiting || gone(last, now) {
        return say(Verdict::CheckFirst, check, vec![last.id]);
    }
    let start = start?;
    if days_between(track.uses[start].at, now) >= params.return_days {
        return None;
    }

    // The first answer since the return that says something about memory.
    let after = &track.uses[start..];
    let Some((position, first)) = after.iter().enumerate().find_map(|(i, u)| {
        let step = &track.answers[u.answer?];
        (step.first_try && !step.cued).then_some((i, step))
    }) else {
        return say(Verdict::CheckFirst, check, vec![last.id]);
    };
    let before = after.iter().find_map(|u| u.answer).unwrap_or_default();
    let strong = track.answers[..before].iter().rfind(|s| s.strong);

    if let Some(strong) = strong {
        let helped = after[..position]
            .iter()
            .any(|u| u.help.is_some() || u.answer.is_some());
        if first.correct && !helped {
            let ids = vec![strong.id, first.id];
            return say(Verdict::StillThere, "right at once after a break", ids);
        }
        if first.correct {
            let ids = vec![strong.id, first.id];
            return say(Verdict::Faded, "came back with a little help", ids);
        }
        // The next answer that day which is either right, or wrong despite help or retry.
        let mut helped = false;
        for used in after[position + 1..]
            .iter()
            .take_while(|u| day(u.at) == day(first.at))
        {
            helped |= used.help.is_some();
            let Some(step) = used.answer.map(|a| &track.answers[a]) else {
                continue;
            };
            let ids = vec![strong.id, first.id, step.id];
            if step.correct {
                return say(Verdict::Faded, "wrong at first, then right again", ids);
            }
            if helped || !step.first_try {
                return say(Verdict::Lost, "wrong again after help or a retry", ids);
            }
        }
        // One miss with no second go is not enough to call it lost.
        let ids = vec![strong.id, first.id];
        return say(Verdict::Faded, "known before, missed this time", ids);
    }
    if let Some(ids) = track.never_settled() {
        return say(
            Verdict::NeverSettled,
            "rarely recalled after the first day",
            ids,
        );
    }
    let ids = track.weak(params, now)?;
    say(Verdict::Weak, "wrong on several days, and lately", ids)
}
