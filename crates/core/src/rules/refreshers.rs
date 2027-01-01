//! The refresher backlog.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::history::{History, Track};
use super::returning::{Verdict, lost, verdict};
use super::{Params, reason, same_lesson};
use crate::proto::{
    Context, Event, Reason, Refresher, RefresherReason, RefresherStatus, Topic, TopicState,
    event::What,
};
use crate::time::{Millis, days_between, local_day, millis};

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

/// A refresher as it stands, and when it was first recorded.
struct Latest<'a> {
    planned: Millis,
    at: Millis,
    r: &'a Refresher,
}

fn latest<'a>(events: &[(Millis, &'a Event)]) -> BTreeMap<&'a str, Latest<'a>> {
    let mut found: BTreeMap<&str, Latest> = BTreeMap::new();
    for &(at, e) in events {
        if let Some(What::Refresher(r)) = &e.what {
            let planned = found.get(r.refresher_id.as_str()).map_or(at, |l| l.planned);
            found.insert(&r.refresher_id, Latest { planned, at, r });
        }
    }
    found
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
            .map(|l| l.r.clone())
            .collect()
    }

    /// Answered right unaided since the refresher was planned, and still remembered: there
    /// is nothing left to refresh.
    fn made_good(&self, track: &Track, since: Millis, topic: &str, now: Millis) -> bool {
        let pace = self.pace_of(topic);
        let right = |s: &super::history::Step| s.unaided && s.correct && s.at >= since;
        track.weak(&self.params, now).is_none()
            && track.answers.iter().any(right)
            && (track.state(&self.params, pace, now).0 == TopicState::Strong
                || track.recall(pace, now).unwrap_or_default() >= self.params.strong_recall)
    }

    /// Whether the refresher still waits: open, and not made good meanwhile.
    fn waits(&self, refresher: &Latest, now: Millis) -> bool {
        let topic = refresher.r.topic_id.as_str();
        open(refresher.r)
            && !self
                .tracks
                .get(topic)
                .is_some_and(|t| self.made_good(t, refresher.planned, topic, now))
    }

    /// The refreshers still waiting, sorted by id.
    pub fn waiting_refreshers(&self, now: Millis) -> Vec<&Refresher> {
        latest(&self.events)
            .into_values()
            .filter(|l| self.waits(l, now))
            .map(|l| l.r)
            .collect()
    }

    /// What the next lesson's topics build on.
    pub(crate) fn needed_before(&self, next_lesson_topics: &[String]) -> BTreeSet<&str> {
        next_lesson_topics
            .iter()
            .filter_map(|t| self.topics.get(t.as_str()))
            .flat_map(|t| &t.prerequisites)
            .map(String::as_str)
            .collect()
    }

    /// Refreshers done within the last while, newest first.
    pub fn done_refreshers(&self, now: Millis) -> Vec<&Refresher> {
        let mut done: Vec<Latest> = latest(&self.events)
            .into_values()
            .filter(|l| l.r.status() == RefresherStatus::Done)
            .filter(|l| days_between(l.at, now) <= self.params.done_days)
            .collect();
        done.sort_by_key(|l| std::cmp::Reverse(l.at));
        done.into_iter().map(|l| l.r).collect()
    }

    pub fn propose_refreshers(&self, next_lesson_topics: &[String], now: Millis) -> Vec<Proposal> {
        let (history, params) = (self, &self.params);
        let backlog = latest(&history.events);
        let needed = history.needed_before(next_lesson_topics);

        let mut found = Vec::new();
        for (&id, track) in &history.tracks {
            let mine = || backlog.values().filter(|l| l.r.topic_id == id);
            if mine().any(|l| history.waits(l, now)) {
                continue;
            }
            let pace = history.pace_of(id);
            let (state, why) = track.state(params, pace, now);
            let weak = track.weak(params, now);
            let fading = state == TopicState::Fading;
            let lost = lost(track, pace, params);
            // One that was made good is not asked for again unless the topic slips again.
            let made_good = mine().any(|l| open(l.r));
            let settled = state == TopicState::Strong || made_good && !fading && weak.is_none();
            if settled && lost.is_none() {
                continue;
            }
            let back = verdict(track, pace, now, params);
            let judged = back.as_ref().map(|b| b.verdict);
            let never_settled = track.never_settled(params);

            let group = if needed.contains(id) && (fading || weak.is_some() || lost.is_some()) {
                0
            } else if weak.is_some() || never_settled.is_some() || lost.is_some() {
                1
            } else if fading || judged == Some(Verdict::Faded) {
                2
            } else {
                continue;
            };
            let (kind, minutes, reasons) = if let Some(why) = lost {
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
            let dismissed = mine().any(|l| {
                l.r.reason() == kind
                    && l.r.status() == RefresherStatus::Dismissed
                    && days_between(l.at, now) < params.dismiss_days
            });
            if dismissed {
                continue;
            }
            let mut reasons = reasons;
            if let Some(first) = reasons.first_mut() {
                let last_wrong = track.answers.last().is_some_and(|s| !s.correct);
                let came_back = judged == Some(Verdict::Faded);
                let what = match kind {
                    RefresherReason::Faded if !came_back => {
                        last_wrong.then(|| "the last answer was wrong".to_string())
                    }
                    _ => Some(first.text.clone()),
                };
                let today = local_day(now, history.utc_offset_minutes());
                let away = history.last_used(id).map_or(0, |day| today - day);
                let since = match away {
                    ..1 => None,
                    1 => Some("last used 1 day ago".to_string()),
                    days => Some(format!("last used {days} days ago")),
                };
                let next = needed
                    .contains(id)
                    .then(|| "the next lesson builds on it".to_string());
                let parts = [next, what, since, track.answered()];
                first.text = parts.into_iter().flatten().collect::<Vec<_>>().join("; ");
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

    /// A lesson's turn is over once a refresher was offered, done, snoozed or dismissed in it.
    pub(super) fn had_refresher(&self, lesson: &Context) -> bool {
        self.events.iter().any(|(_, e)| {
            matches!(&e.what, Some(What::Refresher(r)) if r.status() != RefresherStatus::Planned)
                && same_lesson(e.context.as_ref(), lesson)
        })
    }

    pub fn offer_refresher(&self, lesson: &Context, now: Millis) -> Option<Refresher> {
        if self.had_refresher(lesson) {
            return None;
        }
        let due = |r: &Refresher| r.due.as_ref().and_then(millis).unwrap_or_default();
        self.waiting_refreshers(now)
            .into_iter()
            .filter(|r| due(r) <= now)
            .min_by_key(|r| (due(r), &r.refresher_id))
            .cloned()
    }
}
