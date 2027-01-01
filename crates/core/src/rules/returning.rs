//! Coming back to a topic.

use serde::Serialize;

use super::history::{History, Step, Track, Use};
use super::memory;
use super::{Params, reason};
use crate::proto::{Event, Reason, Topic, TopicState};
use crate::time::{Millis, days_between};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Verdict {
    /// "Ask one quick check first."
    CheckFirst,
    StillThere,
    Faded,
    Lost,
    NeverSettled,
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

/// The latest return, unless what is known by now says otherwise: a weak topic is reported
/// as weak, not as a return, and a verdict never contradicts the topic's state.
pub(super) fn verdict(track: &Track, pace: f64, now: Millis, params: &Params) -> Option<Returning> {
    if track.weak(params, now).is_some() {
        return None;
    }
    let found = judge(track, &track.uses, pace, now, params)?;
    let (state, _) = track.state(params, pace, now);
    let fits = match found.verdict {
        Verdict::CheckFirst => true,
        Verdict::StillThere => matches!(state, TopicState::Strong | TopicState::Developing),
        Verdict::Faded | Verdict::Lost | Verdict::NeverSettled => state != TopicState::Strong,
    };
    fits.then_some(found)
}

/// A topic once found lost stays lost until it is answered right unaided, however long ago
/// that was and whatever came after.
pub(super) fn lost(track: &Track, pace: f64, params: &Params) -> Option<Vec<Reason>> {
    if !track.answers.iter().any(|s| s.strong) {
        return None;
    }
    for (i, used) in track.uses.iter().enumerate().rev() {
        let Some(step) = used.answer.map(|a| &track.answers[a]) else {
            continue;
        };
        if step.correct {
            if step.unaided {
                break;
            }
            continue;
        }
        let found = judge(track, &track.uses[..=i], pace, used.at, params);
        if let Some(found) = found.filter(|f| f.verdict == Verdict::Lost) {
            return Some(found.reasons);
        }
    }
    None
}

/// Judges the latest return among `uses`, which stays on record for a while.
fn judge(
    track: &Track,
    uses: &[Use],
    pace: f64,
    now: Millis,
    params: &Params,
) -> Option<Returning> {
    let gone = |last: &Step, at: Millis| {
        let days = days_between(last.at, at);
        let recall = memory::recall(days, last.card.stability * pace);
        days >= params.return_days && recall < params.return_recall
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
    for (i, used) in uses.iter().enumerate() {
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
    if days_between(uses[start].at, now) >= params.verdict_days {
        return None;
    }

    // The first answer since the return that says something about memory.
    let after = &uses[start..];
    let Some((position, first)) = after.iter().enumerate().find_map(|(i, u)| {
        let step = &track.answers[u.answer?];
        (step.first_try && !step.cued).then_some((i, step))
    }) else {
        return say(Verdict::CheckFirst, check, vec![last.id]);
    };
    let before = after.iter().find_map(|u| u.answer).unwrap_or_default();
    let strong = track.answers[..before].iter().rfind(|s| s.strong);

    // A right answer unaided on a later day puts the return behind them.
    let recovered = track
        .answers
        .iter()
        .any(|s| s.unaided && s.correct && s.day > first.day);

    if let Some(strong) = strong {
        let helped = !first.unaided
            || after[..position]
                .iter()
                .any(|u| u.help.is_some() || u.answer.is_some());
        // The other checks asked that day; the same one again says nothing.
        let mut others = after[position + 1..]
            .iter()
            .take_while(|u| u.day == first.day)
            .filter_map(|u| u.answer.map(|a| &track.answers[a]))
            .filter(|s| !s.repeat);
        if first.correct && !helped {
            let ids = vec![strong.id, first.id];
            return match others.find(|s| !s.correct) {
                Some(miss) => {
                    let ids = vec![strong.id, first.id, miss.id];
                    say(Verdict::Faded, "missed one of the checks", ids)
                }
                None => say(Verdict::StillThere, "right at once after a break", ids),
            };
        }
        if recovered {
            return None;
        }
        if first.correct {
            let ids = vec![strong.id, first.id];
            return say(Verdict::Faded, "came back with a little help", ids);
        }
        if let Some(step) = others.next() {
            let ids = vec![strong.id, first.id, step.id];
            return if step.correct {
                say(Verdict::Faded, "wrong at first, then right again", ids)
            } else {
                say(Verdict::Lost, "wrong again on another check", ids)
            };
        }
        // One miss with no second go is not enough to call it lost.
        let ids = vec![strong.id, first.id];
        return say(Verdict::Faded, "known before, missed this time", ids);
    }
    let ids = track.never_settled(params).filter(|_| !recovered)?;
    say(
        Verdict::NeverSettled,
        "rarely recalled after the first day",
        ids,
    )
}
