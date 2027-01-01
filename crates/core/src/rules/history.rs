//! The events, put in order and replayed once per topic.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::memory::{self, Card, Observation};
use super::{Params, reason};
use crate::proto::{Answer, Confidence, Event, Reason, Topic, TopicState, event::What};
use crate::time::{Millis, day, days_between, event_time};

/// Events with a usable time and an id, oldest first, each id once.
pub fn ordered(events: &[Event]) -> Vec<(Millis, &Event)> {
    let mut all: Vec<(Millis, &Event)> = events
        .iter()
        .filter(|e| !e.event_id.is_empty())
        .filter_map(|e| Some((event_time(e)?, e)))
        .collect();
    all.sort_by(|a, b| (a.0, &a.1.event_id).cmp(&(b.0, &b.1.event_id)));
    let mut ids = HashSet::with_capacity(all.len());
    all.retain(|(_, e)| ids.insert(e.event_id.as_str()));
    all
}

#[derive(Debug, Clone, Copy)]
pub struct Step<'a> {
    pub at: Millis,
    pub id: &'a str,
    pub correct: bool,
    pub confidence: Confidence,
    pub first_try: bool,
    pub cued: bool,
    /// Present when this was a spaced recall.
    pub spaced: Option<Observation>,
    pub mastery: f64,
    pub card: Card,
    /// The topic counted as strong right after this answer.
    pub strong: bool,
}

/// Any time the learner worked with the topic.
#[derive(Debug, Clone, Copy)]
pub struct Use<'a> {
    pub at: Millis,
    pub id: &'a str,
    pub help: Option<&'a str>,
    /// Index into `answers`.
    pub answer: Option<usize>,
}

#[derive(Debug, Default)]
pub struct Track<'a> {
    pub answers: Vec<Step<'a>>,
    pub uses: Vec<Use<'a>>,
    /// The latest "that's not right"; nothing before it is kept.
    pub correction: Option<&'a str>,
}

impl<'a> Track<'a> {
    fn answer(&mut self, params: &Params, at: Millis, id: &'a str, a: &Answer) {
        let confidence = a.confidence();
        let first_try = a.attempt <= 1;
        let last = self.answers.last();
        let spaced = last
            .filter(|l| first_try && !a.cued && day(at) > day(l.at))
            .map(|l| Observation {
                days: days_between(l.at, at),
                stability: l.card.stability,
                correct: a.correct,
            });
        let card = match (last, spaced) {
            (None, _) => memory::first_card(a.correct, confidence),
            (Some(l), Some(o)) => memory::review(l.card, o.days, a.correct, confidence),
            (Some(l), None) => l.card,
        };
        let before = last.map_or(params.mastery_prior, |l| l.mastery);
        let mastery = memory::update_mastery(params, before, a.correct, confidence);
        let strong = mastery >= params.strong_mastery
            && self.answers.len() + 1 >= params.strong_answers
            && first_try
            && a.correct;
        self.answers.push(Step {
            at,
            id,
            correct: a.correct,
            confidence,
            first_try,
            cued: a.cued,
            spaced,
            mastery,
            card,
            strong,
        });
    }

    pub fn mastery(&self, params: &Params) -> f64 {
        self.answers
            .last()
            .map_or(params.mastery_prior, |l| l.mastery)
    }

    /// `None` before the first answer.
    pub fn recall(&self, pace: f64, at: Millis) -> Option<f64> {
        let last = self.answers.last()?;
        Some(memory::recall(
            days_between(last.at, at),
            last.card.stability * pace,
        ))
    }

    pub fn ids(&self, keep: impl Fn(&Step) -> bool) -> Vec<&'a str> {
        self.answers
            .iter()
            .filter(|s| keep(s))
            .map(|s| s.id)
            .collect()
    }

    /// The state and what speaks for it.
    pub fn state(&self, params: &Params, pace: f64, now: Millis) -> (TopicState, Option<Reason>) {
        let Some(last) = self.answers.last() else {
            return (TopicState::Unspecified, None);
        };
        let n = self.answers.len();
        let mastery = last.mastery;
        let recall = self.recall(pace, now).unwrap_or_default();
        let mut tries = self.answers.iter().rev().filter(|s| s.first_try);
        let (latest, previous) = (tries.next(), tries.next());

        if mastery >= params.strong_mastery
            && n >= params.strong_answers
            && latest.is_some_and(|s| s.correct)
            && recall >= params.strong_recall
        {
            let why = reason("known well and still fresh", [last.id]);
            return (TopicState::Strong, Some(why));
        }
        // A wrong first try ends "was strong": that topic is shaky, not merely fading.
        let was_strong = self
            .answers
            .iter()
            .rev()
            .take_while(|s| s.correct || !s.first_try)
            .any(|s| s.strong);
        let held = was_strong || (mastery >= params.fading_mastery && n >= 2);
        if held && recall < params.strong_recall {
            let why = reason("likely fading since it was last seen", [last.id]);
            return (TopicState::Fading, Some(why));
        }
        if n >= 2 {
            if let (Some(a), Some(b)) = (latest, previous)
                && a.correct != b.correct
            {
                let why = reason("the last two first tries disagree", [b.id, a.id]);
                return (TopicState::Shaky, Some(why));
            }
            // Hesitant right answers move mastery slowly; without a miss they are not shaky.
            let wrong = self.ids(|s| !s.correct);
            if mastery < params.fading_mastery && !wrong.is_empty() {
                let why = reason("mostly not right yet", wrong);
                return (TopicState::Shaky, Some(why));
            }
        }
        (TopicState::Developing, None)
    }

    /// Recalled under half the time, although it was right on the day it was taught.
    pub fn never_settled(&self) -> Option<Vec<&'a str>> {
        let taught = day(self.answers.first()?.at);
        let right_then = self
            .answers
            .iter()
            .any(|s| s.correct && day(s.at) == taught);
        let recalls = self.ids(|s| s.spaced.is_some());
        let right = self.ids(|s| s.spaced.is_some_and(|o| o.correct)).len();
        (right_then && recalls.len() >= 2 && right * 2 < recalls.len()).then_some(recalls)
    }

    /// Wrong on two or more days, one of them lately.
    pub fn weak(&self, params: &Params, now: Millis) -> Option<Vec<&'a str>> {
        let wrong: Vec<&Step> = self.answers.iter().filter(|s| !s.correct).collect();
        let days: BTreeSet<i64> = wrong.iter().map(|s| day(s.at)).collect();
        let lately = wrong
            .last()
            .is_some_and(|s| days_between(s.at, now) <= params.weak_days);
        (days.len() >= 2 && lately).then(|| wrong.iter().map(|s| s.id).collect())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Pace {
    pub value: f64,
    pub recalls: usize,
}

/// The events replayed once, so that many questions can be asked of them. The rules are
/// its methods.
pub struct History<'a> {
    pub(super) params: Params,
    pub(super) events: Vec<(Millis, &'a Event)>,
    /// Every topic that an event names.
    pub(super) tracks: BTreeMap<&'a str, Track<'a>>,
    pub(super) topics: BTreeMap<&'a str, &'a Topic>,
    paces: BTreeMap<&'a str, Pace>,
}

impl<'a> History<'a> {
    pub fn new(events: &'a [Event], topics: &'a [Topic], params: &Params) -> Self {
        let events = ordered(events);
        let mut tracks: BTreeMap<&str, Track> = BTreeMap::new();
        for &(at, event) in &events {
            let id = event.event_id.as_str();
            let named: BTreeSet<&str> = event.topic_ids.iter().map(String::as_str).collect();
            for topic in named.into_iter().filter(|t| !t.is_empty()) {
                let track = tracks.entry(topic).or_default();
                let mut used = Use {
                    at,
                    id,
                    help: None,
                    answer: None,
                };
                match &event.what {
                    Some(What::Correction(_)) => {
                        *track = Track {
                            correction: Some(id),
                            ..Track::default()
                        };
                        continue;
                    }
                    Some(What::Answer(a)) => {
                        used.answer = Some(track.answers.len());
                        track.answer(params, at, id, a);
                    }
                    Some(What::Help(h)) => used.help = Some(h.kind.as_str()),
                    Some(What::Question(_) | What::Prediction(_))
                    | Some(What::Explanation(_) | What::Exercise(_)) => {}
                    // Planning, notes and page edits are not the learner using the topic.
                    _ => continue,
                }
                track.uses.push(used);
            }
        }
        let topics: BTreeMap<&str, &Topic> =
            topics.iter().map(|t| (t.topic_id.as_str(), t)).collect();

        let mut seen: BTreeMap<&str, Vec<Observation>> = BTreeMap::new();
        for (id, track) in &tracks {
            let area = area_of(&topics, id);
            if !area.is_empty() {
                let spaced = track.answers.iter().filter_map(|s| s.spaced);
                seen.entry(area).or_default().extend(spaced);
            }
        }
        let paces = seen
            .into_iter()
            .map(|(area, seen)| {
                let value = if seen.len() >= params.pace_min_recalls {
                    memory::fit_pace(params, &seen)
                } else {
                    1.0
                };
                let recalls = seen.len();
                (area, Pace { value, recalls })
            })
            .collect();

        History {
            params: params.clone(),
            events,
            tracks,
            topics,
            paces,
        }
    }

    /// The events that count, oldest first, each id once.
    pub fn events(&self) -> impl Iterator<Item = (Millis, &'a Event)> + '_ {
        self.events.iter().copied()
    }

    /// The known topics, by id.
    pub fn topics(&self) -> impl Iterator<Item = &'a Topic> + '_ {
        self.topics.values().copied()
    }

    pub fn topic(&self, id: &str) -> Option<&'a Topic> {
        self.topics.get(id).copied()
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    /// Empty for a topic that `topics.jsonl` doesn't know.
    pub fn area_of(&self, topic: &str) -> &'a str {
        area_of(&self.topics, topic)
    }

    pub fn pace(&self, area: &str) -> Pace {
        self.paces.get(area).copied().unwrap_or(Pace {
            value: 1.0,
            recalls: 0,
        })
    }

    pub fn pace_of(&self, topic: &str) -> f64 {
        self.pace(self.area_of(topic)).value
    }
}

fn area_of<'a>(topics: &BTreeMap<&str, &'a Topic>, topic: &str) -> &'a str {
    topics.get(topic).map_or("", |t| t.area_id.as_str())
}
