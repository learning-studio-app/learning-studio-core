//! What the teacher does differently for this learner (R30 U1–U9 of the app's spec), so that
//! the app and the plugin decide alike. Decisions are line ids and facts; the host words
//! them. See "Teaching with it" in `docs/DESIGN.md`.
//!
//! Nothing here is recorded. The host appends what it showed (`Told`, `Nudge`, `Declared`,
//! `Refresher`), and that is how a line is not said twice.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::beliefs::{AreaBelief, unaided};
use super::history::{History, Step, Track};
use super::returning::{Returning, Verdict};
use crate::context::{self, RefresherItem, Today};
use crate::proto::{Confidence, Context, Fluency, NudgeKind, TopicState, event::What};
use crate::time::{Millis, local_day};
use crate::{Error, Result};

/// When the question is asked, and of which lesson.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Moment {
    /// The lesson being taught, or the next one when asked from Today.
    pub lesson: Context,
    /// All of that lesson's topics.
    pub lesson_topics: Vec<String>,
    pub now: Millis,
    /// Minutes ahead of UTC where the learner is. The newest event's when not given.
    pub utc_offset_minutes: Option<i32>,
    /// Suggestions are on. Without it nothing here nudges.
    pub nudges: bool,
    /// Everything here is empty while paused.
    pub paused: bool,
}

/// The `Told` line id a host records when it shows "Before this:", with the topic in
/// `topic_ids` and the step in the context.
pub const BEFORE_THIS: &str = "BeforeThis";

/// The lines of the app's UX spec, §8.9.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineId {
    F1,
    F2,
    F3,
    A1,
    A2,
    O1,
    O2,
    O3,
    S1,
    S2,
    S3,
    S4,
    V1,
    V2,
    V3,
    V4,
    W1,
    C1,
    C2,
    C3,
    M1,
    M2,
    H1,
    NPlan,
    NOne,
}

impl LineId {
    fn name(self) -> String {
        format!("{self:?}")
    }
}

/// A line to say, with what goes into its blanks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub id: LineId,
    pub topic_id: Option<String>,
    pub area_id: Option<String>,
    /// C1, C2: sure answers wrong. C3: unsure answers right. M1, M2: answers right without
    /// help. W1: days it went wrong.
    pub count: Option<i64>,
    /// What `count` is out of. N-one: how many wait.
    pub of: Option<i64>,
    /// Time away, in days.
    pub days: Option<i64>,
    /// Such as "20 Nov": when last used, for W1 when last wrong.
    pub date: Option<String>,
    pub minutes: Option<i32>,
    /// M1, M2: what the learner said.
    pub declared: Option<Fluency>,
}

impl Line {
    fn new(id: LineId) -> Line {
        Line {
            id,
            topic_id: None,
            area_id: None,
            count: None,
            of: None,
            days: None,
            date: None,
            minutes: None,
            declared: None,
        }
    }

    fn topic(id: LineId, topic: &str) -> Line {
        Line {
            topic_id: Some(topic.to_string()),
            ..Line::new(id)
        }
    }

    fn area(id: LineId, area: &str) -> Line {
        Line {
            area_id: Some(area.to_string()),
            ..Line::new(id)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayPlan {
    pub line: Option<Line>,
    /// What the next lesson needs first.
    pub refresher: Option<RefresherItem>,
    /// The refresher is the main button, not Continue.
    pub leads: bool,
    /// For "Refreshers · N".
    pub waiting: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opening {
    /// At most one: the refresher's (O1, or W1 for a weak topic), else O2, else O3.
    pub lines: Vec<Line>,
    /// What O1 offers.
    pub refresher: Option<RefresherItem>,
    /// F1, when there is no other line; else it waits for a later lesson.
    pub fluency: Option<Line>,
}

/// Ask when the step opens, and keep the answer while it is open.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepPlan {
    /// M1, M2, S4, W1, S1 or S3: the one line of the step's opening.
    pub line: Option<Line>,
    /// The starting depth in the step's subject.
    pub depth: Fluency,
    /// Offer the check before the explanation. Not for prediction steps.
    pub check_first: bool,
    /// The topic to ask one more check on before Continue.
    pub one_more_check: Option<String>,
    /// The topic to ask one quick check on first; the learner may skip it.
    pub return_check: Option<String>,
    /// The topic whose bridge opens the step as "Before this:".
    pub before_this: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerNote {
    pub line: Option<Line>,
    /// The check was tried first and was right: fold the explanation, don't remove it.
    pub fold_explanation: bool,
    /// Unsure and right where that is usual: leave out the step's one more check.
    pub drop_one_more_check: bool,
    /// Show the topic's bridge: a returned topic was missed, or had faded.
    pub show_bridge: bool,
    /// Ask one more check after the bridge: another one, never the same again.
    pub ask_again: bool,
}

/// The help that has worked, to list first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Help {
    pub line: Line,
    pub kind: String,
}

/// F2 or F3; nothing for a skip.
pub fn fluency_reply(level: Fluency) -> Option<LineId> {
    match level {
        Fluency::Unspecified => None,
        Fluency::New | Fluency::Some => Some(LineId::F2),
        Fluency::Working | Fluency::Fluent => Some(LineId::F3),
    }
}

/// The history as seen at one moment.
struct Seen<'h, 'a> {
    history: &'h History<'a>,
    moment: &'h Moment,
    today: Today,
    areas: Vec<AreaBelief>,
    mix_ups: BTreeSet<String>,
}

impl<'h, 'a> Seen<'h, 'a> {
    fn new(history: &'h History<'a>, moment: &'h Moment) -> Self {
        let beliefs = history.beliefs_where(moment.now, |_| false);
        Seen {
            history,
            moment,
            today: Today::new(history, moment.now, moment.utc_offset_minutes),
            areas: beliefs.areas,
            mix_ups: beliefs.mix_ups.into_iter().map(|m| m.topic_id).collect(),
        }
    }

    fn area(&self, id: &str) -> Option<&AreaBelief> {
        self.areas.iter().find(|a| a.area_id == id)
    }

    /// The subject of the first of the topics that has one.
    fn subject(&self, topics: &[String]) -> Option<&AreaBelief> {
        let mut ids = topics.iter().map(|t| self.history.area_of(t));
        ids.find(|a| !a.is_empty()).and_then(|a| self.area(a))
    }

    /// The subjects of the topics, in their order.
    fn subjects(&self, topics: &[String]) -> Vec<&AreaBelief> {
        let mut found: Vec<&AreaBelief> = Vec::new();
        for topic in topics {
            if let Some(area) = self.area(self.history.area_of(topic))
                && !found.iter().any(|a| a.area_id == area.area_id)
            {
                found.push(area);
            }
        }
        found
    }

    /// Whether "Before this:" for the topic was shown on another step of this lesson.
    fn bridged_elsewhere(&self, topic: &str) -> bool {
        self.history.events().any(|(_, e)| {
            matches!(&e.what, Some(What::Told(t)) if t.line_id == BEFORE_THIS)
                && e.topic_ids.iter().any(|t| t == topic)
                && super::same_lesson(e.context.as_ref(), &self.moment.lesson)
                && e.context
                    .as_ref()
                    .is_some_and(|c| c.step_id != self.moment.lesson.step_id)
        })
    }

    fn track(&self, topic: &str) -> Option<&Track<'a>> {
        let track = self.history.tracks.get(topic)?;
        (!track.answers.is_empty()).then_some(track)
    }

    fn state(&self, topic: &str) -> TopicState {
        let pace = self.history.pace_of(topic);
        self.track(topic).map_or(TopicState::Unspecified, |t| {
            t.state(&self.history.params, pace, self.moment.now).0
        })
    }

    fn verdict(&self, topic: &str) -> Option<Verdict> {
        let found = self.history.returning(topic, self.moment.now)?;
        Some(found.verdict)
    }

    fn days_since(&self, topic: &str) -> Option<i64> {
        let day = self.history.last_used(topic)?;
        Some((self.today.day - day).max(0))
    }

    fn date_used(&self, topic: &str) -> Option<String> {
        let day = self.history.last_used(topic)?;
        Some(self.today.date(day))
    }

    /// Whether one of these lines was shown: in this lesson, or ever. With a topic or a
    /// subject, only about that one.
    fn told(&self, lines: &[LineId], this_lesson: bool, about: Option<&str>) -> bool {
        self.history.events().any(|(_, e)| {
            let Some(What::Told(told)) = &e.what else {
                return false;
            };
            lines.iter().any(|l| l.name() == told.line_id)
                && (!this_lesson || super::same_lesson(e.context.as_ref(), &self.moment.lesson))
                && about.is_none_or(|a| told.area_id == a || e.topic_ids.iter().any(|t| t == a))
        })
    }

    /// The learner asked, in this lesson, to go on having the subject explained in full.
    fn keeps_explaining(&self, area: &str) -> bool {
        self.history.events().any(|(_, e)| {
            matches!(&e.what, Some(What::Told(t)) if t.choice == "keep_explaining" && t.area_id == area)
                && super::same_lesson(e.context.as_ref(), &self.moment.lesson)
        })
    }

    fn may_nudge(&self, kind: NudgeKind) -> bool {
        self.moment.nudges && self.history.allowed_nudge(&self.moment.lesson, kind)
    }

    /// The starting depth: what was said, until something is shown. Too few answers to show
    /// more, while they are as good as what was said, don't lower it.
    fn depth(&self, area: &str) -> Fluency {
        let Some(area) = self.area(area) else {
            return Fluency::Unspecified;
        };
        let lower = area.shown != Fluency::Unspecified && area.shown < area.declared;
        if area.shown == Fluency::Unspecified || lower && !self.falls_short(area) {
            area.declared
        } else {
            area.shown
        }
    }

    /// Whether the share of right answers is below what the declared level takes.
    fn falls_short(&self, area: &AreaBelief) -> bool {
        let params = &self.history.params;
        let (tries, _) = unaided(self.history, &area.area_id);
        let recent: Vec<&&Step> = tries.values().rev().take(params.shown_window).collect();
        let right = recent.iter().filter(|s| s.correct).count();
        let [some, working, fluent] = params.shown_levels;
        let needed = match area.declared {
            Fluency::Unspecified | Fluency::New => 0.0,
            Fluency::Some => some,
            Fluency::Working => working,
            Fluency::Fluent => fluent,
        };
        (right as f64) < needed * recent.len() as f64
    }

    /// M1 or M2, once per subject, the first time said and shown differ.
    fn mismatch(&self, area: &str) -> Option<Line> {
        let found = self.area(area)?;
        let (declared, shown) = (found.declared, found.shown);
        if declared == Fluency::Unspecified || shown == Fluency::Unspecified {
            return None;
        }
        let id = if shown > declared {
            LineId::M2
        } else if shown < declared && self.falls_short(found) {
            LineId::M1
        } else {
            return None;
        };
        if self.told(&[LineId::M1, LineId::M2], false, Some(area)) {
            return None;
        }
        let (tries, _) = unaided(self.history, area);
        Some(Line {
            count: Some(tries.values().filter(|s| s.correct).count() as i64),
            of: Some(tries.len() as i64),
            declared: Some(declared),
            ..Line::area(id, area)
        })
    }

    /// The first refresher the next lesson needs, if this lesson has not had its turn.
    fn refresher(&self) -> Option<RefresherItem> {
        let m = self.moment;
        if self.history.had_refresher(&m.lesson) {
            return None;
        }
        let list =
            context::refresher_list(self.history, &m.lesson_topics, m.now, m.utc_offset_minutes);
        let offset = m
            .utc_offset_minutes
            .or_else(|| self.history.utc_offset_minutes());
        // By day: a host may have planned it a moment after it read the clock.
        let due = |r: &RefresherItem| {
            let due = r.due.map(|at| local_day(at, offset));
            due.is_none_or(|day| day <= self.today.day)
        };
        // A topic used today has only its weakness to speak of.
        let something_to_say = |r: &RefresherItem| {
            self.days_since(&r.topic_id) != Some(0) || self.weak_line(&r.topic_id).is_some()
        };
        list.before_next
            .into_iter()
            .find(|r| due(r) && something_to_say(r))
    }

    fn about_refresher(&self, id: LineId, r: &RefresherItem) -> Line {
        Line {
            days: self.days_since(&r.topic_id),
            date: self.date_used(&r.topic_id),
            minutes: Some(r.minutes),
            ..Line::topic(id, &r.topic_id)
        }
    }

    /// The line that goes with a refresher offer: a weak topic has its own.
    fn offer(&self, id: LineId, r: &RefresherItem) -> Line {
        let weak = self.weak_line(&r.topic_id).map(|line| Line {
            minutes: Some(r.minutes),
            ..line
        });
        weak.unwrap_or_else(|| self.about_refresher(id, r))
    }

    fn weak_line(&self, topic: &str) -> Option<Line> {
        let track = self.track(topic)?;
        track.weak(&self.history.params, self.moment.now)?;
        let wrong: BTreeSet<i64> = track
            .answers
            .iter()
            .filter(|s| !s.correct)
            .map(|s| s.day)
            .collect();
        Some(Line {
            count: Some(wrong.len() as i64),
            date: wrong.last().map(|&day| self.today.date(day)),
            ..Line::topic(LineId::W1, topic)
        })
    }

    /// V1–V4. "Time" is how long the topic was left before the answers of that day. "Faded"
    /// says it came back, so one miss alone doesn't say it.
    fn verdict_line(&self, topic: &str, found: &Returning) -> Option<Line> {
        let id = match found.verdict {
            Verdict::CheckFirst => return None,
            Verdict::StillThere => LineId::V1,
            Verdict::Faded => LineId::V2,
            Verdict::Lost => LineId::V3,
            Verdict::NeverSettled => LineId::V4,
        };
        let answers = &self.track(topic)?.answers;
        let last = answers.last()?.day;
        let now = answers.iter().filter(|s| s.day == last);
        let came_back = now.filter(|s| s.correct && !s.repeat).any(|s| {
            let mut ids = found.reasons.iter().flat_map(|r| &r.event_ids);
            ids.any(|id| id == s.id)
        });
        if id == LineId::V2 && !came_back {
            return None;
        }
        let before = answers.iter().rev().find(|s| s.day < last);
        let lost = id == LineId::V3;
        Some(Line {
            days: before.map(|s| last - s.day),
            minutes: lost.then_some(self.history.params.minutes_lost),
            ..Line::topic(id, topic)
        })
    }

    /// Days since the learner last did anything with any topic.
    fn away(&self) -> Option<i64> {
        let used = self.history.tracks.values();
        let last = used.filter_map(|t| t.uses.last()).map(|u| u.day).max()?;
        Some((self.today.day - last).max(0))
    }

    /// What the topics build on, each once, without the topics themselves.
    fn below(&self, topics: &[String]) -> Vec<&'a str> {
        let mut found: Vec<&str> = Vec::new();
        for topic in topics.iter().filter_map(|t| self.history.topic(t)) {
            for id in &topic.prerequisites {
                if !topics.contains(id) && !found.contains(&id.as_str()) {
                    found.push(id);
                }
            }
        }
        found
    }
}

/// Today's refresher and line. `also_waiting` counts the host's other things to do, such as
/// due reviews.
pub fn today(history: &History, moment: &Moment, also_waiting: usize) -> TodayPlan {
    if moment.paused {
        return TodayPlan::default();
    }
    let seen = Seen::new(history, moment);
    let waiting = history.waiting_refreshers(moment.now).len();
    let refresher = seen.refresher();
    let params = &history.params;
    let mut plan = TodayPlan {
        waiting,
        ..TodayPlan::default()
    };
    let Some(r) = &refresher else {
        return plan;
    };
    let away = seen.away().unwrap_or_default();
    plan.leads = away >= params.away_days && seen.may_nudge(NudgeKind::Default);
    let many = waiting + also_waiting >= params.many_waiting;
    plan.line = Some(if plan.leads {
        Line {
            days: Some(away),
            ..seen.about_refresher(LineId::A1, r)
        }
    } else if many && seen.may_nudge(NudgeKind::FewerChoices) {
        Line {
            of: Some((waiting + also_waiting) as i64),
            ..seen.about_refresher(LineId::NOne, r)
        }
    } else {
        seen.offer(LineId::A2, r)
    });
    plan.refresher = refresher;
    plan
}

/// What the lesson's opening adds, and the fluency question when due.
pub fn opening(history: &History, moment: &Moment) -> Opening {
    if moment.paused {
        return Opening::default();
    }
    let seen = Seen::new(history, moment);
    let mut found = Opening {
        refresher: seen.refresher(),
        ..Opening::default()
    };
    let caught = || {
        let mut topics = moment.lesson_topics.iter();
        let topic = topics.find(|t| seen.mix_ups.contains(*t))?;
        Some(Line::topic(LineId::O2, topic))
    };
    let offered = found.refresher.as_ref();
    let line = offered.map(|r| seen.offer(LineId::O1, r)).or_else(caught);
    found.lines.extend(line);

    // The lesson's subjects, the one with the most of its topics first.
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for topic in &moment.lesson_topics {
        *count.entry(history.area_of(topic)).or_default() += 1;
    }
    count.remove("");
    let mut subjects: Vec<(&str, usize)> = count.into_iter().collect();
    subjects.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

    if let Some(&(area, _)) = subjects.first()
        && seen.depth(area) >= Fluency::Working
        && !seen.keeps_explaining(area)
        && found.lines.is_empty()
    {
        found.lines.push(Line::area(LineId::O3, area));
    }
    // Any declaration counts as asked, also one that was a skip.
    let asked: BTreeSet<&str> = history
        .events()
        .filter_map(|(_, e)| match &e.what {
            Some(What::Declared(d)) => Some(d.area_id.as_str()),
            _ => None,
        })
        .collect();
    let next = subjects.iter().find(|(area, _)| !asked.contains(area));
    let next = next.filter(|_| found.lines.is_empty());
    found.fluency = next.map(|(area, _)| Line::area(LineId::F1, area));
    found
}

/// `has_check`: the step has a check the learner has not answered, to offer first.
pub fn step(
    history: &History,
    moment: &Moment,
    step_topics: &[String],
    has_check: bool,
) -> StepPlan {
    if moment.paused {
        return StepPlan::default();
    }
    let seen = Seen::new(history, moment);
    let area = seen.subject(step_topics).map(|a| a.area_id.as_str());
    let mut plan = StepPlan {
        depth: area.map_or(Fluency::Unspecified, |a| seen.depth(a)),
        ..StepPlan::default()
    };
    let experienced = |topic: &String| seen.depth(history.area_of(topic)) >= Fluency::Working;
    plan.check_first = has_check
        && !step_topics.is_empty()
        && step_topics.iter().all(|t| match seen.state(t) {
            _ if seen.keeps_explaining(history.area_of(t)) => false,
            TopicState::Strong => true,
            TopicState::Unspecified => experienced(t),
            _ => false,
        });
    if !plan.check_first {
        plan.one_more_check = step_topics
            .iter()
            .find(|t| {
                let shaky = seen.state(t) == TopicState::Shaky || seen.mix_ups.contains(*t);
                shaky && !seen.told(&[LineId::S3], true, Some(t))
            })
            .cloned();
    }

    // What the step builds on: one that has gone wrong lately or has come back, else one
    // that is fading.
    let below = seen.below(step_topics);
    let not_said = |t: &str| !seen.told(&[LineId::S4, LineId::W1], true, Some(t));
    let came_back = below.iter().filter(|t| not_said(t)).find_map(|&t| {
        if let Some(weak) = seen.weak_line(t) {
            return Some(weak);
        }
        (seen.verdict(t) == Some(Verdict::CheckFirst)).then(|| Line {
            days: seen.days_since(t),
            ..Line::topic(LineId::S4, t)
        })
    });
    let fading = || {
        below
            .iter()
            .find(|t| seen.state(t) == TopicState::Fading && not_said(t))
            .map(|t| t.to_string())
    };
    plan.return_check = match &came_back {
        Some(line) if line.id == LineId::S4 => line.topic_id.clone(),
        _ => fading(),
    };
    if plan.depth < Fluency::Working {
        plan.before_this = below
            .iter()
            .filter(|t| plan.return_check.as_deref() != Some(**t) && !seen.bridged_elsewhere(t))
            .find(|t| {
                matches!(
                    seen.state(t),
                    TopicState::Unspecified | TopicState::Shaky | TopicState::Fading
                )
            })
            .map(|t| t.to_string());
    }

    let offer = || {
        (plan.check_first && !seen.told(&[LineId::S1], true, area)).then(|| Line {
            area_id: area.map(str::to_string),
            ..Line::new(LineId::S1)
        })
    };
    let one_more = || {
        let topic = plan.one_more_check.as_deref()?;
        Some(Line::topic(LineId::S3, topic))
    };
    let mut subjects = seen.subjects(step_topics).into_iter();
    plan.line = subjects
        .find_map(|a| seen.mismatch(&a.area_id))
        .or(came_back)
        .or_else(offer)
        .or_else(one_more);
    plan
}

/// C1, before the result of an answer marked sure is shown.
pub fn before_reveal(
    history: &History,
    moment: &Moment,
    topics: &[String],
    confidence: Confidence,
) -> Option<Line> {
    if moment.paused || confidence != Confidence::High {
        return None;
    }
    let seen = Seen::new(history, moment);
    let mut subjects = seen.subjects(topics).into_iter();
    let area = subjects.find(|a| a.overconfident)?;
    seen.may_nudge(NudgeKind::CheckCertainty).then(|| Line {
        count: Some(area.calibration.sure_wrong.into()),
        of: Some(area.calibration.sure.into()),
        ..Line::area(LineId::C1, &area.area_id)
    })
}

/// What to add to the result of the answer just recorded. `tried_first` says the learner
/// took the check before the explanation; `more_checks` that others of the same run follow,
/// so there is no verdict yet.
pub fn after_answer(
    history: &History,
    moment: &Moment,
    answer_event_id: &str,
    tried_first: bool,
    more_checks: bool,
) -> AnswerNote {
    let found = history
        .events()
        .find(|(_, e)| e.event_id == answer_event_id);
    let Some((at, event)) = found.filter(|_| !moment.paused) else {
        return AnswerNote::default();
    };
    let Some(What::Answer(answer)) = &event.what else {
        return AnswerNote::default();
    };
    let seen = Seen::new(history, moment);
    let (right, confidence) = (answer.correct, answer.confidence());
    let areas = seen.subjects(&event.topic_ids);
    let usually_right = right && confidence == Confidence::Low;
    let tried_first = tried_first && !areas.iter().any(|a| seen.keeps_explaining(&a.area_id));
    let mut note = AnswerNote {
        fold_explanation: tried_first && right,
        drop_one_more_check: usually_right && areas.iter().any(|a| a.underconfident),
        ..AnswerNote::default()
    };

    // A verdict is said when the answers of this day are what decided it.
    let day = local_day(at, event.utc_offset_minutes);
    let mut verdict = None;
    for topic in &event.topic_ids {
        let Some(found) = history.returning(topic, moment.now) else {
            continue;
        };
        let Some(track) = seen.track(topic) else {
            continue;
        };
        let today: Vec<&Step> = track.answers.iter().filter(|s| s.day == day).collect();
        let decided = found.reasons.iter().any(|r| {
            let mut ids = r.event_ids.iter();
            ids.any(|id| today.iter().any(|s| s.id == id))
        });
        if !decided {
            continue;
        }
        if !right && matches!(found.verdict, Verdict::Faded | Verdict::Lost) {
            note.show_bridge = true;
            let asked = today.iter().filter(|s| !s.repeat).count();
            note.ask_again = !more_checks && asked == 1;
        }
        let lines = [LineId::V1, LineId::V2, LineId::V3, LineId::V4];
        if !more_checks && !seen.told(&lines, true, Some(topic)) {
            verdict = verdict.or_else(|| seen.verdict_line(topic, &found));
        }
    }

    let counted = |id: LineId, area: &AreaBelief| {
        let c = &area.calibration;
        let (count, of) = match id {
            LineId::C2 => (c.sure_wrong, c.sure),
            _ => (c.unsure_right, c.unsure),
        };
        (!seen.told(&[id], true, Some(&area.area_id))).then(|| Line {
            count: Some(count.into()),
            of: Some(of.into()),
            ..Line::area(id, &area.area_id)
        })
    };
    let sure_wrong = areas
        .iter()
        .filter(|a| !right && confidence == Confidence::High && a.overconfident)
        .find_map(|a| counted(LineId::C2, a));
    let unsure_right = areas
        .iter()
        .filter(|a| note.drop_one_more_check && a.underconfident)
        .find_map(|a| counted(LineId::C3, a));
    let folded = || {
        let id = event.topic_ids.first()?;
        note.fold_explanation.then(|| Line::topic(LineId::S2, id))
    };
    note.line = areas
        .iter()
        .find_map(|a| seen.mismatch(&a.area_id))
        .or(verdict)
        .or(sure_wrong)
        .or(unsure_right)
        .or_else(folded);
    // The line for a faded topic goes with the short version.
    note.show_bridge |= note.line.as_ref().is_some_and(|l| l.id == LineId::V2);
    note
}

/// The checks of a topic in the order to ask them: never answered first, then the ones
/// answered longest ago. A refresher asks the first one to three.
pub fn check_order<'a>(history: &History, checks: &'a [String]) -> Vec<&'a str> {
    let mut last: BTreeMap<&str, Millis> = BTreeMap::new();
    for (at, e) in history.events() {
        if let Some(What::Answer(a)) = &e.what {
            last.insert(&a.check_id, at);
        }
    }
    let mut order: Vec<&str> = checks.iter().map(String::as_str).collect();
    order.sort_by_key(|id| last.get(id));
    order
}

/// The closing line of a refresher run on a topic: its verdict, or that it still goes wrong.
pub fn closing(history: &History, moment: &Moment, topic: &str) -> Option<Line> {
    if moment.paused {
        return None;
    }
    let seen = Seen::new(history, moment);
    history
        .returning(topic, moment.now)
        .and_then(|found| seen.verdict_line(topic, &found))
        .or_else(|| seen.weak_line(topic))
}

/// For "That lost me": the kind of help most often followed by a right answer.
pub fn lost_me(history: &History, moment: &Moment) -> Option<Help> {
    if moment.paused {
        return None;
    }
    let helps = history.beliefs_where(moment.now, |_| false).helps;
    let share = |followed: usize, uses: usize| followed as f64 / uses as f64;
    let best = helps.into_iter().max_by(|a, b| {
        share(a.followed_by_right, a.uses)
            .total_cmp(&share(b.followed_by_right, b.uses))
            .then_with(|| b.kind.cmp(&a.kind))
    })?;
    Some(Help {
        line: Line::new(LineId::H1),
        kind: best.kind,
    })
}

/// The plan question at the recap.
pub fn recap(history: &History, moment: &Moment) -> Option<Line> {
    if moment.paused || !moment.nudges {
        return None;
    }
    let allowed = history.allowed_nudge(&moment.lesson, NudgeKind::Plan);
    allowed.then(|| Line::new(LineId::NPlan))
}

/// What one question may carry beside the moment.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Args {
    step_topics: Vec<String>,
    topics: Vec<String>,
    confidence: Confidence,
    answer_event_id: String,
    tried_first: bool,
    topic_id: String,
    also_waiting: usize,
    level: Fluency,
    checks: Vec<String>,
    has_check: bool,
    more_checks: bool,
}

/// One question by name with its arguments as JSON, as the vectors and the WebAssembly
/// build ask it.
pub fn ask(history: &History, question: &str, args: Value) -> Result<Value> {
    let moment = Moment::deserialize(&args).map_err(bad_input)?;
    let a = Args::deserialize(&args).map_err(bad_input)?;
    let m = &moment;
    let found = match question {
        "today" => serde_json::to_value(today(history, m, a.also_waiting)),
        "opening" => serde_json::to_value(opening(history, m)),
        "fluencyReply" => serde_json::to_value(fluency_reply(a.level)),
        "step" => serde_json::to_value(step(history, m, &a.step_topics, a.has_check)),
        "beforeReveal" => serde_json::to_value(before_reveal(history, m, &a.topics, a.confidence)),
        "afterAnswer" => {
            let (id, tried, more) = (&a.answer_event_id, a.tried_first, a.more_checks);
            let note = after_answer(history, m, id, tried, more);
            serde_json::to_value(note)
        }
        "closing" => serde_json::to_value(closing(history, m, &a.topic_id)),
        "checkOrder" => serde_json::to_value(check_order(history, &a.checks)),
        "lostMe" => serde_json::to_value(lost_me(history, m)),
        "recap" => serde_json::to_value(recap(history, m)),
        _ => return Err(Error::Refused(format!("there is no question {question:?}"))),
    };
    found.map_err(bad_input)
}

fn bad_input(e: serde_json::Error) -> Error {
    Error::Refused(format!("bad input: {e}"))
}
