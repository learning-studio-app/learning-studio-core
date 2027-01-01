//! The refresher backlog.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::history::History;
use super::returning::{Verdict, verdict};
use super::{Params, reason, same_lesson};
use crate::proto::{
    Context, Event, Reason, Refresher, RefresherReason, RefresherStatus, Topic, TopicState,
    event::What,
};
use crate::time::{Millis, days_between, millis};

/// A refresher the core suggests. The host gives it an id and appends the event.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Proposal {
    pub topic_id: String,
    pub reason: RefresherReason,
    pub minutes: i32,
    pub reasons: Vec<Reason>,
}

/// The latest state of every refresher, sorted by id.
pub fn backlog(events: &[Event]) -> Vec<Refresher> {
    History::new(events, &[], &Params::default()).backlog()
}

fn latest<'a>(events: &[(Millis, &'a Event)]) -> BTreeMap<&'a str, (Millis, &'a Refresher)> {
    events
        .iter()
        .filter_map(|&(at, e)| match &e.what {
            Some(What::Refresher(r)) => Some((r.refresher_id.as_str(), (at, r))),
            _ => None,
        })
        .collect()
}

fn open(r: &Refresher) -> bool {
    matches!(
        r.status(),
        RefresherStatus::Planned | RefresherStatus::Snoozed | RefresherStatus::Offered
    )
}

/// New refreshers, the most useful first.
pub fn propose_refreshers(
    events: &[Event],
    topics: &[Topic],
    next_lesson_topics: &[String],
    now: Millis,
    params: &Params,
) -> Vec<Proposal> {
    History::new(events, topics, params).propose_refreshers(next_lesson_topics, now)
}

/// The one planned refresher to offer now, if this lesson has not had its turn. A turn is
/// over once the learner did, snoozed or dismissed a refresher in it.
pub fn offer_refresher(events: &[Event], lesson: &Context, now: Millis) -> Option<Refresher> {
    History::new(events, &[], &Params::default()).offer_refresher(lesson, now)
}

impl History<'_> {
    pub fn backlog(&self) -> Vec<Refresher> {
        latest(&self.events)
            .into_values()
            .map(|(_, r)| r.clone())
            .collect()
    }

    pub fn propose_refreshers(&self, next_lesson_topics: &[String], now: Millis) -> Vec<Proposal> {
        let (history, params) = (self, &self.params);
        let backlog = latest(&history.events);
        let needed: BTreeSet<&str> = next_lesson_topics
            .iter()
            .filter_map(|t| history.topics.get(t.as_str()))
            .flat_map(|t| &t.prerequisites)
            .map(String::as_str)
            .collect();

        let mut found = Vec::new();
        for (&id, track) in &history.tracks {
            if backlog.values().any(|(_, r)| r.topic_id == id && open(r)) {
                continue;
            }
            let pace = history.pace_of(id);
            let (state, why) = track.state(params, pace, now);
            if state == TopicState::Strong {
                continue;
            }
            let back = verdict(track, pace, now, params);
            let judged = back.as_ref().map(|b| b.verdict);
            let never_settled = track.never_settled();
            let weak = track.weak(params, now);
            let fading = state == TopicState::Fading;

            let group = if needed.contains(id) && (fading || weak.is_some()) {
                0
            } else if weak.is_some() || never_settled.is_some() || judged == Some(Verdict::Lost) {
                1
            } else if fading || judged == Some(Verdict::Faded) {
                2
            } else {
                continue;
            };
            let (kind, minutes, reasons) = if judged == Some(Verdict::Lost) {
                let why = back.into_iter().flat_map(|b| b.reasons).collect();
                (RefresherReason::Lost, params.minutes_lost, why)
            } else if let Some(ids) = never_settled {
                let why = reason("rarely recalled after the first day", ids);
                let minutes = params.minutes_never_settled;
                (RefresherReason::NeverSettled, minutes, vec![why])
            } else if let Some(ids) = weak {
                let why = reason("wrong on several days, and lately", ids);
                (RefresherReason::Weak, params.minutes_weak, vec![why])
            } else {
                let why = match back {
                    Some(b) if b.verdict == Verdict::Faded => b.reasons,
                    _ => why.into_iter().collect(),
                };
                (RefresherReason::Faded, params.minutes_faded, why)
            };
            let dismissed = backlog.values().any(|&(at, r)| {
                r.topic_id == id
                    && r.reason() == kind
                    && r.status() == RefresherStatus::Dismissed
                    && days_between(at, now) < params.dismiss_days
            });
            if dismissed {
                continue;
            }
            let proposal = Proposal {
                topic_id: id.to_string(),
                reason: kind,
                minutes: minutes.clamp(1, 5),
                reasons,
            };
            found.push((group, track.recall(pace, now).unwrap_or_default(), proposal));
        }
        found.sort_by(|a, b| {
            (a.0.cmp(&b.0))
                .then(a.1.total_cmp(&b.1))
                .then_with(|| a.2.topic_id.cmp(&b.2.topic_id))
        });
        found.into_iter().map(|(_, _, p)| p).collect()
    }

    pub fn offer_refresher(&self, lesson: &Context, now: Millis) -> Option<Refresher> {
        let events = &self.events;
        let had_one = events.iter().any(|(_, e)| {
            matches!(&e.what, Some(What::Refresher(r)) if r.status() != RefresherStatus::Planned)
                && same_lesson(e.context.as_ref(), lesson)
        });
        if had_one {
            return None;
        }
        let due = |r: &Refresher| r.due.as_ref().and_then(millis).unwrap_or_default();
        latest(events)
            .into_values()
            .map(|(_, r)| r)
            .filter(|r| open(r) && due(r) <= now)
            .min_by_key(|r| (due(r), &r.refresher_id))
            .cloned()
    }
}
