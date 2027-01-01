//! Layer 2: what the events suggest.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::history::{History, Step, Track};
use super::memory::{self, round4};
use super::{Params, reason};
use crate::proto::{
    Belief, Calibration, Confidence, Event, Fading, Fluency, Reason, Topic, event::What,
};
use crate::time::{DAY, Millis, timestamp};

/// What is missing for a shown level. A count of nought is already met.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextLevel {
    /// Unspecified when not even the first level shows yet.
    pub level: Fluency,
    pub answers: usize,
    pub topics: usize,
    /// Right answers on a later day.
    pub recalls: usize,
    /// Right answers in a row that would lift the recent share enough.
    pub right: usize,
}

/// Goes up whenever the rules or their starting values change, so that beliefs saved by
/// other rules are calculated again.
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Beliefs {
    /// The [`VERSION`] of the rules that calculated these.
    pub version: u32,
    /// Sorted by topic id, as are the other lists by their first field.
    pub topics: Vec<Belief>,
    pub areas: Vec<AreaBelief>,
    pub helps: Vec<WhatHelps>,
    pub mix_ups: Vec<MixUp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AreaBelief {
    pub area_id: String,
    pub calibration: Calibration,
    pub overconfident: bool,
    pub underconfident: bool,
    pub declared: Fluency,
    /// Unspecified until there are enough unaided answers.
    pub shown: Fluency,
    pub pace: f64,
    /// Spaced recalls behind the pace.
    pub recalls: usize,
    /// How long what is learned here has been lasting: the typical days until a topic needs a
    /// refresher. None when there is too little to go on.
    pub lasting_days: Option<i64>,
    /// What the next shown level still takes; none at the highest.
    pub next_level: Option<NextLevel>,
    pub reasons: Vec<Reason>,
}

impl AreaBelief {
    /// The depth to start teaching at.
    pub fn depth(&self) -> Fluency {
        match self.shown {
            Fluency::Unspecified => self.declared,
            shown => shown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatHelps {
    pub kind: String,
    pub uses: usize,
    pub followed_by_right: usize,
    pub reasons: Vec<Reason>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixUp {
    pub topic_id: String,
    pub reasons: Vec<Reason>,
}

impl Beliefs {
    /// False for beliefs that other rules calculated.
    pub fn is_current(&self) -> bool {
        self.version == VERSION
    }
}

pub fn beliefs(events: &[Event], topics: &[Topic], now: Millis, params: &Params) -> Beliefs {
    History::new(events, topics, params).beliefs(now)
}

/// Our guess, just before they answer, that they remember the topic. `None` when they have
/// never answered on it.
pub fn expected_recall(
    events: &[Event],
    topics: &[Topic],
    topic_id: &str,
    now: Millis,
    params: &Params,
) -> Option<f64> {
    History::new(events, topics, params).expected_recall(topic_id, now)
}

impl History<'_> {
    pub fn beliefs(&self, now: Millis) -> Beliefs {
        self.beliefs_where(now, |_| true)
    }

    /// Beliefs about some topics only. Areas, helps and mix-ups still come from all of them.
    pub fn beliefs_where(&self, now: Millis, wanted: impl Fn(&str) -> bool) -> Beliefs {
        let areas = areas(self, &self.params);
        let mix_ups: Vec<MixUp> = self
            .tracks
            .iter()
            .filter_map(|(id, track)| mix_up(id, track))
            .collect();
        let topics = self
            .tracks
            .iter()
            .filter(|(id, _)| wanted(id))
            .map(|(id, track)| {
                let area = areas.iter().find(|a| a.area_id == self.area_of(id));
                let mix_up = mix_ups.iter().find(|m| m.topic_id == *id);
                let mut belief = topic_belief(self, id, track, now, &self.params);
                if let Some(area) = area {
                    belief.declared = area.declared.into();
                    belief.shown = area.shown.into();
                }
                if let Some(mix_up) = mix_up {
                    belief.reasons.extend(mix_up.reasons.clone());
                }
                belief
            })
            .collect();
        Beliefs {
            version: VERSION,
            topics,
            helps: helps(self, &self.params),
            areas,
            mix_ups,
        }
    }

    pub(super) fn mix_up(&self, topic_id: &str) -> Option<MixUp> {
        mix_up(topic_id, self.tracks.get(topic_id)?)
    }

    pub fn expected_recall(&self, topic_id: &str, now: Millis) -> Option<f64> {
        let track = self.tracks.get(topic_id)?;
        track.recall(self.pace_of(topic_id), now).map(round4)
    }
}

fn topic_belief(
    history: &History,
    id: &str,
    track: &Track,
    now: Millis,
    params: &Params,
) -> Belief {
    let pace = history.pace_of(id);
    let (state, why) = track.state(params, pace, now);
    let mut reasons = Vec::new();
    if let Some(text) = track.answered() {
        reasons.push(reason(&text, track.ids(|_| true)));
    }
    reasons.extend(why);
    if let Some(correction) = track.correction {
        let text = "you said it was not right; earlier evidence is set aside";
        reasons.push(reason(text, [correction]));
    }
    let fading = track.answers.last().map(|last| {
        let stability = last.card.stability;
        let days = memory::days_until(params.strong_recall, stability * pace);
        let at = last.at.saturating_add((days * DAY as f64) as Millis);
        Fading {
            stability_days: stability,
            expected_by: Some(timestamp(at)),
            pace,
            recalls: track.ids(|s| s.spaced.is_some()).len() as i32,
        }
    });
    Belief {
        topic_id: id.to_string(),
        mastery: track.mastery(params),
        recall_now: track.recall(pace, now).map(round4),
        state: state.into(),
        calibration: Some(calibration(track.answers.iter())),
        reasons,
        fading,
        ..Belief::default()
    }
}

/// Counts unaided answers.
fn calibration<'a>(steps: impl Iterator<Item = &'a Step<'a>>) -> Calibration {
    let mut c = Calibration::default();
    for s in steps.filter(|s| s.unaided) {
        match s.confidence {
            Confidence::High => {
                c.sure += 1;
                c.sure_wrong += i32::from(!s.correct);
            }
            Confidence::Low => {
                c.unsure += 1;
                c.unsure_right += i32::from(s.correct);
            }
            _ => {}
        }
    }
    c
}

/// A subject's unaided answers in order, and the topics they were on. One answer on two
/// topics of a subject is still one answer.
pub(super) fn unaided<'h, 'a>(
    history: &'h History<'a>,
    area: &str,
) -> (BTreeMap<(Millis, &'a str), &'h Step<'a>>, BTreeSet<&'a str>) {
    let mut topics = BTreeSet::new();
    let mut tries = BTreeMap::new();
    for (&id, track) in &history.tracks {
        if history.area_of(id) != area {
            continue;
        }
        for s in track.answers.iter().filter(|s| s.unaided) {
            topics.insert(id);
            tries.insert((s.at, s.id), s);
        }
    }
    (tries, topics)
}

/// The median, over the subject's topics that were recalled on a later day, of the days until
/// recall falls to where a refresher is due.
fn lasting(history: &History, params: &Params, area: &str) -> Option<i64> {
    let mut recalls = 0;
    let mut days: Vec<f64> = Vec::new();
    for (id, track) in &history.tracks {
        let spaced = track.answers.iter().filter(|s| s.spaced.is_some()).count();
        let Some(last) = track.answers.last() else {
            continue;
        };
        if history.area_of(id) == area && spaced > 0 {
            recalls += spaced;
            let stability = last.card.stability * history.pace_of(id);
            days.push(memory::days_until(params.strong_recall, stability));
        }
    }
    if recalls < params.lasting_recalls || days.len() < params.lasting_topics {
        return None;
    }
    days.sort_by(f64::total_cmp);
    let middle = (days[(days.len() - 1) / 2] + days[days.len() / 2]) / 2.0;
    Some(middle.round() as i64)
}

fn next_level(
    params: &Params,
    shown: Fluency,
    tries: &BTreeMap<(Millis, &str), &Step>,
    topics: usize,
    recalls: usize,
) -> Option<NextLevel> {
    let [some, working, fluent] = params.shown_levels;
    let (level, share, answers, on, later) = match shown {
        // No level yet: any is the next, once there are enough answers.
        Fluency::Unspecified => (Fluency::New, 0.0, params.shown_min, 0, 0),
        Fluency::New => (Fluency::Some, some, 0, 0, 0),
        Fluency::Some => (
            Fluency::Working,
            working,
            params.working_answers,
            params.working_topics,
            0,
        ),
        Fluency::Working => (
            Fluency::Fluent,
            fluent,
            params.fluent_answers,
            params.fluent_topics,
            params.fluent_recalls,
        ),
        Fluency::Fluent => return None,
    };
    // How the latest answers would stand after `more` right ones.
    let window = params.shown_window;
    let enough = |more: usize| {
        let kept = tries.values().rev().take(window.saturating_sub(more));
        let (of, right) = kept.fold((0, 0), |(of, right), s| {
            (of + 1, right + usize::from(s.correct))
        });
        (right + more.min(window)) as f64 >= share * (of + more.min(window)) as f64
    };
    Some(NextLevel {
        level,
        answers: answers.saturating_sub(tries.len()),
        topics: on.saturating_sub(topics),
        recalls: later.saturating_sub(recalls),
        right: (0..=window).find(|&more| enough(more)).unwrap_or(window),
    })
}

fn areas(history: &History, params: &Params) -> Vec<AreaBelief> {
    let mut declared: BTreeMap<&str, (Fluency, &str)> = BTreeMap::new();
    for (_, event) in &history.events {
        if let Some(What::Declared(d)) = &event.what {
            declared.insert(&d.area_id, (d.level(), &event.event_id));
        }
    }
    let mut ids: BTreeSet<&str> = declared.keys().copied().collect();
    ids.extend(history.tracks.keys().map(|t| history.area_of(t)));
    ids.remove("");

    ids.into_iter()
        .map(|area| {
            let (tries, topics) = unaided(history, area);
            let calibration = calibration(tries.values().copied());
            let mut reasons = Vec::new();

            let share = |part: i32, of: i32| f64::from(part) / f64::from(of);
            let ids_of = |confidence: Confidence, correct: bool| {
                tries
                    .values()
                    .filter(|s| s.confidence == confidence && s.correct == correct)
                    .map(|s| s.id)
                    .collect::<Vec<_>>()
            };
            let overconfident = calibration.sure >= params.calibration_min
                && share(calibration.sure_wrong, calibration.sure) >= params.overconfident_wrong;
            if overconfident {
                let text = format!(
                    "wrong {} of {} times when sure",
                    calibration.sure_wrong, calibration.sure
                );
                reasons.push(reason(&text, ids_of(Confidence::High, false)));
            }
            let underconfident = calibration.unsure >= params.calibration_min
                && share(calibration.unsure_right, calibration.unsure)
                    >= params.underconfident_right;
            if underconfident {
                let text = format!(
                    "right {} of {} times when unsure",
                    calibration.unsure_right, calibration.unsure
                );
                reasons.push(reason(&text, ids_of(Confidence::Low, true)));
            }

            let (level, said) = declared.get(area).copied().unzip();
            if let Some(said) = said {
                reasons.push(reason("you told us your level", [said]));
            }
            let recalls = tries
                .values()
                .filter(|s| s.spaced.is_some_and(|o| o.correct))
                .count();
            let mut shown = Fluency::Unspecified;
            if tries.len() >= params.shown_min {
                let recent: Vec<&&Step> = tries.values().rev().take(params.shown_window).collect();
                let right = recent.iter().filter(|s| s.correct).count();
                let rate = right as f64 / recent.len() as f64;
                // A high share of right answers shows little on a few questions.
                let broad = |answers, on| tries.len() >= answers && topics.len() >= on;
                let [some, working, fluent] = params.shown_levels;
                shown = if rate >= fluent
                    && broad(params.fluent_answers, params.fluent_topics)
                    && recalls >= params.fluent_recalls
                {
                    Fluency::Fluent
                } else if rate >= working && broad(params.working_answers, params.working_topics) {
                    Fluency::Working
                } else if rate >= some {
                    Fluency::Some
                } else {
                    Fluency::New
                };
                let text = format!("{right} of the last {} unaided answers right", recent.len());
                reasons.push(reason(&text, recent.iter().map(|s| s.id)));
            }

            let pace = history.pace(area);
            AreaBelief {
                area_id: area.to_string(),
                calibration,
                overconfident,
                underconfident,
                declared: level.unwrap_or_default(),
                shown,
                pace: pace.value,
                recalls: pace.recalls,
                lasting_days: lasting(history, params, area),
                next_level: next_level(params, shown, &tries, topics.len(), recalls),
                reasons,
            }
        })
        .collect()
}

/// Sure and wrong on two days, until two unaided right answers on different days.
fn mix_up(id: &str, track: &Track) -> Option<MixUp> {
    let mut sure_wrong: Vec<&Step> = Vec::new();
    let mut right_since = BTreeSet::new();
    for s in &track.answers {
        if !s.correct && s.confidence == Confidence::High {
            sure_wrong.push(s);
            right_since.clear();
        } else if s.correct && s.unaided {
            right_since.insert(s.day);
            if right_since.len() >= 2 {
                sure_wrong.clear();
            }
        }
    }
    let days: BTreeSet<i64> = sure_wrong.iter().map(|s| s.day).collect();
    (days.len() >= 2).then(|| MixUp {
        topic_id: id.to_string(),
        reasons: vec![reason(
            "sure and wrong on different days",
            sure_wrong.iter().map(|s| s.id),
        )],
    })
}

fn helps(history: &History, params: &Params) -> Vec<WhatHelps> {
    // Per kind: every use, and the uses whose next answer was right, with that answer.
    let mut kinds: BTreeMap<&str, (BTreeSet<&str>, BTreeMap<&str, &str>)> = BTreeMap::new();
    for track in history.tracks.values() {
        for (i, used) in track.uses.iter().enumerate() {
            let Some(kind) = used.help.filter(|k| !k.is_empty()) else {
                continue;
            };
            let (uses, right) = kinds.entry(kind).or_default();
            uses.insert(used.id);
            let answer = track.uses[i + 1..]
                .iter()
                .take_while(|u| u.day == used.day)
                .find_map(|u| u.answer.map(|a| &track.answers[a]));
            if let Some(answer) = answer.filter(|a| a.correct) {
                right.insert(used.id, answer.id);
            }
        }
    }
    kinds
        .into_iter()
        .filter(|(_, (uses, right))| {
            uses.len() >= params.help_min
                && right.len() as f64 / uses.len() as f64 >= params.help_right
        })
        .map(|(kind, (uses, right))| {
            let ids: BTreeSet<&str> = uses.iter().chain(right.values()).copied().collect();
            let text = format!(
                "the next answer was right {} of {} times",
                right.len(),
                uses.len()
            );
            WhatHelps {
                kind: kind.to_string(),
                uses: uses.len(),
                followed_by_right: right.len(),
                reasons: vec![reason(&text, ids)],
            }
        })
        .collect()
}
