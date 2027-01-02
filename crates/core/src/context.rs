//! What the teacher sees for one step, in the tags of `prompts/teacher.md`. Only `<` and `&`
//! in what others wrote are escaped, so nothing inside a part can open or close a tag.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::error::Result;
use crate::events::date;
use crate::pages::{self, Kind, Page};
use crate::proto::{
    Belief, Confidence, Context, Event, Fluency, NudgeKind, Reason, Refresher, RefresherReason,
    TopicState, event::What,
};
use crate::rules::{AreaBelief, Beliefs, History, Verdict, WhatHelps};
use crate::time::{DAY, Millis, local_day, millis};
use crate::{Files, anchors, notes};

/// What the model in use may be given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Share {
    /// A model on this device, or a provider the learner agreed to.
    Everything,
    /// No text from any page or note.
    BeliefsOnly,
}

/// Sizes in characters. Starting values to tune.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub total: usize,
    pub beliefs: usize,
    pub learner_page: usize,
    pub topic_page: usize,
    pub note: usize,
    pub notes: usize,
    pub evidence: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            total: 12_000,
            beliefs: 4_000,
            learner_page: 1_500,
            topic_page: 2_500,
            note: 1_200,
            notes: 6,
            evidence: 20,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Request<'a> {
    pub lesson: &'a Context,
    /// The topics of this step, or of the whole lesson when it is being closed.
    pub topic_ids: &'a [String],
    pub share: Share,
    pub nudges: bool,
    /// Lists this lesson's event ids, to cite as evidence.
    pub page_writing: bool,
    pub now: Millis,
    /// Minutes ahead of UTC where the learner is. The newest event's when not given.
    pub utc_offset_minutes: Option<i32>,
    pub limits: Limits,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TopicBrief {
    pub topic_id: String,
    pub name: String,
    /// Only built on by this step, not part of it.
    pub prerequisite: bool,
    pub state: &'static str,
    /// Such as "20 Nov, 42 days ago"; none if never used.
    pub last_used: Option<String>,
    /// Said when the topic has come back after a long time.
    pub returning: Option<&'static str>,
    pub reasons: Vec<Reason>,
}

/// One topic on the "what your teacher knows" screen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TopicSummary {
    pub topic_id: String,
    pub name: String,
    pub area_id: String,
    pub state: TopicState,
    /// The state as the teacher is told it.
    pub words: &'static str,
    pub last_used: Option<String>,
    pub returning: Option<Verdict>,
    pub weak: bool,
    pub reasons: Vec<Reason>,
}

/// A refresher that still waits, or was done lately.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefresherItem {
    pub refresher_id: String,
    pub topic_id: String,
    pub topic: String,
    pub minutes: i32,
    pub reason: RefresherReason,
    pub due: Option<Millis>,
    pub last_used: Option<String>,
}

/// The waiting refreshers, each group with the least remembered first.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefresherList {
    /// On topics the next lesson builds on.
    pub before_next: Vec<RefresherItem>,
    /// Lost, never settled or weak.
    pub worth_another_look: Vec<RefresherItem>,
    pub rest: Vec<RefresherItem>,
    /// Newest first.
    pub done_lately: Vec<RefresherItem>,
}

/// A page or note, as sent: escaped and possibly cut.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shared {
    pub id: String,
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferedRefresher {
    pub refresher_id: String,
    pub topic_id: String,
    pub topic: String,
    pub minutes: i32,
    pub why: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AllowedNudge {
    /// The name `skills/nudge` uses.
    pub kind: &'static str,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LearnerContext {
    pub topics: Vec<TopicBrief>,
    pub subjects: Vec<AreaBelief>,
    pub helps: Vec<WhatHelps>,
    /// The `<beliefs>` part as sent.
    pub beliefs: String,
    pub learner_page: Option<Shared>,
    pub topic_pages: Vec<Shared>,
    pub notes: Vec<Shared>,
    /// Pages and notes that did not fit at all.
    pub left_out: usize,
    pub refresher: Option<OfferedRefresher>,
    pub nudge: Option<AllowedNudge>,
}

const CUT: &str = "[… cut …]";

impl LearnerContext {
    pub fn text(&self) -> String {
        let mut out = "<learner_context>\n".to_string();
        let mut part = |tag: &str, body: &str| out.push_str(&tagged(tag, body));
        part("beliefs", &self.beliefs);
        if let Some(page) = &self.learner_page {
            part("learner_page", &page.text);
        }
        for page in &self.topic_pages {
            let body = format!("Topic: {}\n\n{}", escape(&page.title), page.text);
            part("topic_page", &body);
        }
        for note in &self.notes {
            part("note", &note.text);
        }
        if let Some(r) = &self.refresher {
            let line = format!("{}, {} minutes: {}.", escape(&r.topic), r.minutes, r.why);
            part("refresher", &line);
        }
        if let Some(n) = &self.nudge {
            part("allowed_nudge", &format!("{}: {}", n.kind, escape(&n.why)));
        }
        if self.left_out > 0 {
            let more = self.left_out;
            out.push_str(&format!("[… {more} more pages or notes not included …]\n"));
        }
        out.push_str("</learner_context>\n");
        out
    }
}

fn tagged(tag: &str, body: &str) -> String {
    format!("<{tag}>\n{body}\n</{tag}>\n")
}

fn escape(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
}

/// A paragraph that is kept or left out whole.
struct Paragraph {
    text: String,
    /// Kept before anything else.
    first: bool,
    relevance: usize,
}

fn length(text: &str) -> usize {
    text.chars().count()
}

/// The paragraphs that fit, in their order, with a mark wherever some were left out.
fn fit(paragraphs: &[Paragraph], limit: usize) -> Option<String> {
    let all: Vec<&str> = paragraphs.iter().map(|p| p.text.as_str()).collect();
    let all = all.join("\n\n");
    if all.is_empty() {
        return None;
    }
    if length(&all) <= limit {
        return Some(all);
    }
    let mark = length(CUT) + 2;
    let mut order: Vec<usize> = (0..paragraphs.len()).collect();
    order.sort_by_key(|&i| {
        let p = &paragraphs[i];
        (!p.first, usize::MAX - p.relevance, i)
    });
    let mut kept = BTreeSet::new();
    let mut used = mark;
    for i in order {
        // Each paragraph may need a mark in front of it.
        let size = length(&paragraphs[i].text) + 2 + mark;
        if used + size <= limit {
            used += size;
            kept.insert(i);
        }
    }
    if kept.is_empty() {
        // One huge paragraph: its start, up to a word, is better than nothing.
        let head: String = all.chars().take(limit.checked_sub(mark)?).collect();
        let head = head.rsplit_once(char::is_whitespace)?.0;
        return Some(format!("{head}\n\n{CUT}"));
    }
    let mut out = Vec::new();
    let mut next = 0;
    for i in kept {
        if i > next {
            out.push(CUT);
        }
        out.push(&paragraphs[i].text);
        next = i + 1;
    }
    if next < paragraphs.len() {
        out.push(CUT);
    }
    Some(out.join("\n\n"))
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| length(w) >= 3)
        .map(str::to_lowercase)
        .collect()
}

/// A page's labels and paragraphs, without footnotes that would name events. A footnote
/// stays only on a sentence that is still the teacher's.
fn paragraphs(page: &Page, events: &[Event], about: &BTreeSet<String>) -> Vec<Paragraph> {
    let blocks = page.blocks();
    let teacher_label = |raw: &str| {
        let (label, rest) = raw.strip_prefix("[^")?.split_once("]:")?;
        let numbered = label.bytes().all(|b| b.is_ascii_digit());
        (numbered && rest.trim_start().starts_with("event ")).then(|| format!("[^{label}]"))
    };
    let marks: Vec<String> = blocks
        .iter()
        .filter(|b| b.kind == Kind::Definition)
        .filter_map(|b| teacher_label(b.raw))
        .collect();
    let mut sentences = page.sentences(events).into_iter();
    let mut found: Vec<Paragraph> = Vec::new();
    let mut push = |text: &str, first: bool| {
        let text = escape(text.trim_end());
        if !text.is_empty() {
            let relevance = words(&text).intersection(about).count();
            found.push(Paragraph {
                text,
                first,
                relevance,
            });
        }
    };

    let labels: Vec<String> = page
        .labels()
        .into_iter()
        .filter(|(key, values)| {
            !["id", "name", "area", "topics", "erasedAt"].contains(&key.as_str())
                && !values.is_empty()
        })
        .map(|(key, values)| format!("{key}: {}", values.join(", ")))
        .collect();
    push(&labels.join("\n"), false);

    let mut heading = String::new();
    for block in &blocks {
        let teacher = matches!(block.kind, Kind::Text | Kind::Item)
            && sentences.next().is_some_and(|s| s.teacher);
        match block.kind {
            Kind::Heading(_) => {
                heading.push_str(block.raw.trim_end());
                heading.push('\n');
            }
            Kind::Text | Kind::Item | Kind::Code(_) | Kind::Definition => {
                if block.kind == Kind::Definition && teacher_label(block.raw).is_some() {
                    continue;
                }
                let mut text = block.raw.to_string();
                if !teacher {
                    for mark in &marks {
                        text = text.replace(mark, "");
                    }
                }
                push(&format!("{heading}{text}"), teacher);
                heading.clear();
            }
            Kind::Header | Kind::Blank | Kind::Comment => {}
        }
    }
    found
}

fn state_words(state: TopicState) -> &'static str {
    match state {
        TopicState::Unspecified => "new here",
        TopicState::Developing => "going well, few answers so far",
        TopicState::Shaky => "still settling",
        TopicState::Strong => "solid",
        TopicState::Fading => "not used for a while",
    }
}

fn verdict_words(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::CheckFirst => "back after a while, ask one quick check first",
        Verdict::StillThere => "back after a while, and still there",
        Verdict::Faded => "back after a while, and faded",
        Verdict::Lost => "back after a while, and gone for now",
        Verdict::NeverSettled => "it never settled",
    }
}

fn fluency_words(level: Fluency) -> Option<&'static str> {
    match level {
        Fluency::Unspecified => None,
        Fluency::New => Some("new to me"),
        Fluency::Some => Some("I've met it"),
        Fluency::Working => Some("I use it"),
        Fluency::Fluent => Some("I could teach it"),
    }
}

/// How to teach by what answers have shown. Not the level's name: a model would repeat it.
fn shown_words(level: Fluency) -> Option<&'static str> {
    match level {
        Fluency::Unspecified => None,
        Fluency::New | Fluency::Some => Some("define terms and give an example first"),
        Fluency::Working | Fluency::Fluent => Some("skip definitions, go to edge cases"),
    }
}

/// When it is, for dates as the learner knows them.
#[derive(Clone, Copy)]
pub(crate) struct Today {
    pub(crate) day: i64,
}

impl Today {
    pub(crate) fn new(history: &History, now: Millis, utc_offset_minutes: Option<i32>) -> Today {
        let offset = utc_offset_minutes.or_else(|| history.utc_offset_minutes());
        Today {
            day: local_day(now, offset),
        }
    }

    fn last_used(self, history: &History, topic: &str) -> Option<String> {
        history.last_used(topic).map(|day| self.since(day))
    }

    /// A local day such as "20 Nov", with the year only when it is not this one.
    pub(crate) fn date(self, day: i64) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let (year, month, of_month) = date(day.saturating_mul(DAY));
        let month = MONTHS[(month.clamp(1, 12) - 1) as usize];
        if year == date(self.day.saturating_mul(DAY)).0 {
            format!("{of_month} {month}")
        } else {
            format!("{of_month} {month} {year}")
        }
    }

    fn since(self, day: i64) -> String {
        match (self.day - day).max(0) {
            0 => "today".to_string(),
            1 => format!("{}, 1 day ago", self.date(day)),
            days => format!("{}, {days} days ago", self.date(day)),
        }
    }
}

/// `None` when there is nothing to say under the heading.
fn subject_lines(area: &AreaBelief, names: &str) -> Option<String> {
    let c = &area.calibration;
    let head = format!("Subject of {names}:");
    let mut out = head.clone();
    if let Some(level) = fluency_words(area.declared) {
        out.push_str(&format!("\n- they said: \"{level}\""));
    }
    if let Some(level) = shown_words(area.shown) {
        out.push_str(&format!("\n- from their answers: {level}"));
    }
    if c.sure > 0 {
        let right = c.sure - c.sure_wrong;
        out.push_str(&format!("\n- when sure: right {right} of {}", c.sure));
    }
    if c.unsure > 0 {
        let (right, of) = (c.unsure_right, c.unsure);
        out.push_str(&format!("\n- when unsure: right {right} of {of}"));
    }
    (out != head).then_some(out)
}

fn same_lesson(context: Option<&Context>, lesson: &Context) -> bool {
    let named = !lesson.lecture_id.is_empty() || !lesson.paper_id.is_empty();
    named
        && context.is_some_and(|c| {
            c.course_id == lesson.course_id
                && c.lecture_id == lesson.lecture_id
                && c.paper_id == lesson.paper_id
        })
}

/// One line per thing the learner did in this lesson, with the id to cite.
fn evidence(
    history: &History,
    request: &Request,
    today: Today,
    names: &BTreeMap<&str, String>,
) -> Vec<String> {
    let found: Vec<String> = history
        .events()
        .filter(|(_, e)| same_lesson(e.context.as_ref(), request.lesson))
        .filter_map(|(at, e)| {
            let did = match &e.what {
                Some(What::Answer(a)) => {
                    let right = if a.correct { "right" } else { "wrong" };
                    let how = match a.confidence() {
                        Confidence::High => ", sure",
                        Confidence::Low => ", unsure",
                        _ => "",
                    };
                    format!("answered {right}{how}")
                }
                Some(What::Help(h)) => format!("used help: {}", escape(&h.kind)),
                Some(What::Question(_)) => "asked a question".to_string(),
                Some(What::Prediction(_)) => "made a prediction".to_string(),
                Some(What::Explanation(_)) => "explained it".to_string(),
                Some(What::Exercise(_)) => "worked on an exercise".to_string(),
                _ => return None,
            };
            let topics: Vec<String> = e
                .topic_ids
                .iter()
                .filter_map(|t| names.get(t.as_str()).map(|name| escape(name)))
                .collect();
            let line = format!(
                "- {}: {}, {}, {did}",
                escape(&e.event_id),
                today.date(local_day(at, e.utc_offset_minutes)),
                topics.join(" and "),
            );
            (!topics.is_empty()).then_some(line)
        })
        .collect();
    // Oldest first, and only the newest when there are many.
    let skip = found.len().saturating_sub(request.limits.evidence);
    found.into_iter().skip(skip).collect()
}

fn refresher(
    history: &History,
    request: &Request,
    names: &BTreeMap<&str, String>,
) -> Option<OfferedRefresher> {
    let r = history.offer_refresher(request.lesson, request.now)?;
    let why = match r.reason() {
        RefresherReason::Lost => "it needs rebuilding",
        RefresherReason::NeverSettled => "it has not settled yet",
        RefresherReason::Weak => "it was missed again lately",
        RefresherReason::Faded | RefresherReason::Unspecified => {
            // Only a check shows that it has.
            let checked = history.returning(&r.topic_id, request.now);
            match checked.map(|c| c.verdict) {
                Some(Verdict::Faded) => "it has faded",
                _ => "it may have faded",
            }
        }
    };
    let topic = names.get(r.topic_id.as_str())?.clone();
    Some(OfferedRefresher {
        topic,
        why,
        minutes: r.minutes.clamp(1, 5),
        refresher_id: r.refresher_id,
        topic_id: r.topic_id,
    })
}

/// The first nudge that has a reason in the learner's record and has not been dropped.
fn nudge(
    history: &History,
    request: &Request,
    today: Today,
    subjects: &[AreaBelief],
    offered: Option<&OfferedRefresher>,
) -> Option<AllowedNudge> {
    if !request.nudges {
        return None;
    }
    let mut candidates = Vec::new();
    let refresh = offered.map(|r| {
        let mut why = format!("{} before this: {}", r.topic, r.why);
        if let Some(answered) = history.answered(&r.topic_id) {
            why.push_str(&format!("; {answered}"));
        }
        if let Some(when) = today.last_used(history, &r.topic_id) {
            why.push_str(&format!("; last used {when}"));
        }
        why
    });
    if let Some(why) = &refresh {
        candidates.push((NudgeKind::Default, "default", why.clone()));
    }
    if let Some(a) = subjects.iter().find(|a| a.overconfident) {
        let c = &a.calibration;
        let why = format!("wrong {} of {} times when sure", c.sure_wrong, c.sure);
        candidates.push((NudgeKind::CheckCertainty, "check_certainty", why));
    }
    if let Some(a) = subjects.iter().find(|a| a.underconfident) {
        let c = &a.calibration;
        let why = format!("right {} of {} times when unsure", c.unsure_right, c.unsure);
        candidates.push((NudgeKind::Feedback, "feedback", why));
    }
    let waiting = history.waiting_refreshers(request.now).len();
    if waiting >= 3 {
        let why = format!("{waiting} refreshers are waiting");
        candidates.push((NudgeKind::FewerChoices, "fewer_choices", why));
    }
    if let (Some(why), Some(r)) = (refresh, offered) {
        let buys = format!("{} minutes now; {why}", r.minutes);
        candidates.push((NudgeKind::WhatItBuys, "what_it_buys", buys));
        candidates.push((NudgeKind::Plan, "plan", why));
    }
    candidates
        .into_iter()
        .find(|c| history.allowed_nudge(request.lesson, c.0))
        .map(|(_, kind, why)| AllowedNudge { kind, why })
}

/// Ids of the notes tied to any of these topics, by label, anchor or `NoteTaken`.
fn linked_notes(files: &dyn Files, history: &History, topic: &str) -> Result<BTreeSet<String>> {
    let mut ids = BTreeSet::new();
    for (_, event) in history.events() {
        if let Some(What::NoteTaken(n)) = &event.what
            && event.topic_ids.iter().any(|t| t == topic)
        {
            ids.insert(n.note_id.clone());
        }
    }
    for path in files.list(anchors::FOLDER)? {
        let text = files.read(&path)?.unwrap_or_default();
        for anchor in anchors::parse(&text).items {
            if anchor.topic_ids.iter().any(|t| t == topic) {
                ids.insert(anchor.note_id);
            }
        }
    }
    Ok(ids)
}

/// Fills the room left with pages and notes: this step's topics before what they build on.
fn add_shared(
    context: &mut LearnerContext,
    files: &dyn Files,
    history: &History,
    limits: &Limits,
) -> Result<()> {
    // Pages only need the edits, to tell whose each sentence is.
    let edits: Vec<Event> = history
        .events()
        .filter(|(_, e)| matches!(e.what, Some(What::PageEdit(_))))
        .map(|(_, e)| e.clone())
        .collect();
    let mut room = limits.total.saturating_sub(length(&context.text()) + 60);
    let step: Vec<&TopicBrief> = context.topics.iter().filter(|t| !t.prerequisite).collect();
    let about: BTreeSet<String> = step.iter().flat_map(|t| words(&t.name)).collect();
    let mut left_out = 0;
    // `None` when there is nothing to say or no room for it.
    let mut share = |id: &str, title: &str, page: &Page, limit: usize, wrap: usize| {
        let paragraphs = paragraphs(page, &edits, &about);
        if paragraphs.is_empty() {
            return None;
        }
        let limit = limit.min(room.saturating_sub(wrap));
        // A few words and a mark are no use to anyone.
        let text = fit(&paragraphs, limit).filter(|t| limit >= 80 || !t.contains(CUT));
        match text {
            Some(text) => {
                room = room.saturating_sub(length(&text) + wrap);
                Some(Shared {
                    id: id.to_string(),
                    title: title.to_string(),
                    text,
                })
            }
            None => {
                left_out += 1;
                None
            }
        }
    };

    let learner_page = match pages::load(files, pages::ABOUT_ME)? {
        Some(page) => share(
            pages::ABOUT_ME,
            "About me",
            &page,
            limits.learner_page,
            length(&tagged("learner_page", "")),
        ),
        None => None,
    };

    let mut topic_pages = Vec::new();
    let mut shared_notes: Vec<Shared> = Vec::new();
    let mut taken = BTreeSet::new();
    let mut over_the_cap = 0;
    let all_notes = notes::list(files)?;
    for prerequisite in [false, true] {
        let group: Vec<&TopicBrief> = context
            .topics
            .iter()
            .filter(|t| t.prerequisite == prerequisite)
            .collect();
        for topic in &group {
            // A topic id that can't be a file name has no page.
            if pages::path(&topic.topic_id).is_err() || topic.topic_id == pages::ABOUT_ME {
                continue;
            }
            if let Some(page) = pages::load(files, &topic.topic_id)? {
                let wrap =
                    length(&tagged("topic_page", "Topic: \n\n")) + length(&escape(&topic.name));
                let limit = limits.topic_page;
                topic_pages.extend(share(&topic.topic_id, &topic.name, &page, limit, wrap));
            }
        }
        let mut wanted = BTreeSet::new();
        for topic in &group {
            let linked = linked_notes(files, history, &topic.topic_id)?;
            for note in &all_notes {
                let labelled =
                    note.page.values("topics").iter().any(|v| {
                        *v == topic.topic_id || v.to_lowercase() == topic.name.to_lowercase()
                    });
                if labelled || linked.contains(&note.id) {
                    wanted.insert(note.id.as_str());
                }
            }
        }
        // Note ids start with their date, so this is newest first.
        for id in wanted.into_iter().rev() {
            if !taken.insert(id.to_string()) {
                continue;
            }
            if shared_notes.len() >= limits.notes {
                over_the_cap += 1;
                continue;
            }
            if let Some(note) = all_notes.iter().find(|n| n.id == id) {
                let wrap = length(&tagged("note", ""));
                let words = Page::parse(note.page.body());
                shared_notes.extend(share(id, id, &words, limits.note, wrap));
            }
        }
    }
    context.learner_page = learner_page;
    context.topic_pages = topic_pages;
    context.notes = shared_notes;
    context.left_out = left_out + over_the_cap;
    Ok(())
}

/// A topic's name comes from `topics.jsonl` only; a page's title would be page text.
fn names<'a>(history: &'a History) -> BTreeMap<&'a str, String> {
    history
        .topics()
        .filter(|t| !t.name.is_empty())
        .map(|t| (t.topic_id.as_str(), t.name.clone()))
        .collect()
}

fn name(names: &BTreeMap<&str, String>, id: &str) -> String {
    let known = names.get(id).cloned();
    known.unwrap_or_else(|| "an unnamed topic".to_string())
}

/// The verdict on a topic that has been answered and is still known.
fn returned(history: &History, belief: Option<&Belief>, now: Millis) -> Option<Verdict> {
    let belief = belief?;
    let id = belief.topic_id.as_str();
    (belief.fading.is_some() && history.topic(id).is_some())
        .then(|| history.returning(id, now))
        .flatten()
        .map(|r| r.verdict)
}

/// Every topic with evidence, by area and name. Needs no model.
pub fn overview(
    history: &History,
    now: Millis,
    utc_offset_minutes: Option<i32>,
) -> Vec<TopicSummary> {
    let (names, today) = (names(history), Today::new(history, now, utc_offset_minutes));
    let mut found: Vec<TopicSummary> = history
        .beliefs(now)
        .topics
        .into_iter()
        .filter_map(|belief| {
            let id = belief.topic_id.as_str();
            let last_used = today.last_used(history, id);
            // A corrected topic has no use left, but says that it was corrected.
            if last_used.is_none() && belief.reasons.is_empty() {
                return None;
            }
            let weak = history.is_weak(id, now);
            Some(TopicSummary {
                name: name(&names, id),
                area_id: history.area_of(id).to_string(),
                state: belief.state(),
                words: state_words(belief.state()),
                last_used,
                returning: returned(history, Some(&belief), now),
                weak,
                topic_id: belief.topic_id,
                reasons: belief.reasons,
            })
        })
        .collect();
    found.sort_by(|a, b| {
        (&a.area_id, &a.name, &a.topic_id).cmp(&(&b.area_id, &b.name, &b.topic_id))
    });
    found
}

pub fn refresher_list(
    history: &History,
    next_lesson_topics: &[String],
    now: Millis,
    utc_offset_minutes: Option<i32>,
) -> RefresherList {
    let (names, today) = (names(history), Today::new(history, now, utc_offset_minutes));
    let needed = history.needed_before(next_lesson_topics);
    let mut waiting = history.waiting_refreshers(now);
    let recall = |id: &str| history.expected_recall(id, now).unwrap_or_default();
    waiting.sort_by(|a, b| {
        recall(&a.topic_id)
            .total_cmp(&recall(&b.topic_id))
            .then_with(|| (&a.topic_id, &a.refresher_id).cmp(&(&b.topic_id, &b.refresher_id)))
    });

    let mut list = RefresherList::default();
    for r in waiting {
        let group = if needed.contains(r.topic_id.as_str()) {
            &mut list.before_next
        } else {
            match r.reason() {
                RefresherReason::Lost | RefresherReason::NeverSettled | RefresherReason::Weak => {
                    &mut list.worth_another_look
                }
                RefresherReason::Faded | RefresherReason::Unspecified => &mut list.rest,
            }
        };
        group.push(item(history, &names, today, r));
    }
    let done = history.done_refreshers(now);
    list.done_lately = done
        .into_iter()
        .map(|r| item(history, &names, today, r))
        .collect();
    list
}

fn item(
    history: &History,
    names: &BTreeMap<&str, String>,
    today: Today,
    r: &Refresher,
) -> RefresherItem {
    RefresherItem {
        refresher_id: r.refresher_id.clone(),
        topic_id: r.topic_id.clone(),
        topic: name(names, &r.topic_id),
        minutes: r.minutes.clamp(1, 5),
        reason: r.reason(),
        due: r.due.as_ref().and_then(millis),
        last_used: today.last_used(history, &r.topic_id),
    }
}

/// `history` is of the whole log. Files are read only when pages and notes may be shared.
pub fn build(files: &dyn Files, history: &History, request: &Request) -> Result<LearnerContext> {
    let mut wanted: Vec<(&str, bool)> = Vec::new();
    let step = request.topic_ids.iter().map(|id| (id.as_str(), false));
    let below = request
        .topic_ids
        .iter()
        .filter_map(|id| history.topic(id))
        .flat_map(|t| &t.prerequisites)
        .map(|id| (id.as_str(), true));
    for (id, prerequisite) in step.chain(below) {
        if !wanted.iter().any(|(seen, _)| *seen == id) {
            wanted.push((id, prerequisite));
        }
    }

    let names = names(history);

    let Beliefs {
        topics: beliefs,
        areas,
        helps,
        ..
    } = history.beliefs_where(request.now, |id| wanted.iter().any(|(w, _)| *w == id));
    let today = Today::new(history, request.now, request.utc_offset_minutes);
    let mut briefs = Vec::new();
    for &(id, prerequisite) in &wanted {
        let belief = beliefs.iter().find(|b| b.topic_id == id);
        let returning = returned(history, belief, request.now).map(verdict_words);
        briefs.push(TopicBrief {
            topic_id: id.to_string(),
            name: name(&names, id),
            prerequisite,
            state: state_words(belief.map_or(TopicState::Unspecified, |b| b.state())),
            last_used: today.last_used(history, id),
            returning,
            reasons: belief.map_or_else(Vec::new, |b| b.reasons.clone()),
        });
    }

    let area_of = |id: &str| history.area_of(id);
    let subjects: Vec<AreaBelief> = areas
        .into_iter()
        .filter(|a| wanted.iter().any(|(id, _)| area_of(id) == a.area_id))
        .collect();

    let paragraph = |text: String, first: bool| Paragraph {
        text,
        first,
        relevance: 0,
    };
    let topic_paragraph = |t: &TopicBrief| {
        let part = if t.prerequisite {
            "this step builds on it"
        } else {
            "this step"
        };
        let mut text = format!("{} ({part}): {}", escape(&t.name), t.state);
        if let Some(returning) = t.returning {
            text.push_str(&format!("; {returning}"));
        }
        if let Some(when) = &t.last_used {
            text.push_str(&format!("; last used {when}"));
        }
        for reason in &t.reasons {
            text.push_str(&format!("\n- {}", escape(&reason.text)));
        }
        paragraph(text, !t.prerequisite)
    };
    let mut said: Vec<Paragraph> = briefs
        .iter()
        .filter(|t| !t.prerequisite)
        .map(topic_paragraph)
        .collect();
    for area in &subjects {
        let named: Vec<String> = briefs
            .iter()
            .filter(|t| area_of(&t.topic_id) == area.area_id)
            .map(|t| escape(&t.name))
            .collect();
        said.extend(subject_lines(area, &named.join(", ")).map(|text| paragraph(text, false)));
    }
    for help in &helps {
        let text = format!(
            "A kind of help that has worked: {} (the next answer was right {} of {} times)",
            escape(&help.kind.replace('_', " ")),
            help.followed_by_right,
            help.uses
        );
        said.push(paragraph(text, false));
    }
    said.extend(
        briefs
            .iter()
            .filter(|t| t.prerequisite)
            .map(topic_paragraph),
    );
    if request.page_writing {
        let lines = evidence(history, request, today, &names);
        if !lines.is_empty() {
            let text = format!(
                "This lesson's events, to cite as evidence:\n{}",
                lines.join("\n")
            );
            said.push(paragraph(text, true));
        }
    }

    let refresher = refresher(history, request, &names);
    let nudge = nudge(history, request, today, &subjects, refresher.as_ref());
    let limit = (request.limits.beliefs).min(request.limits.total.saturating_sub(600));
    let mut context = LearnerContext {
        topics: briefs,
        subjects,
        helps,
        beliefs: fit(&said, limit).unwrap_or_else(|| "Nothing yet.".to_string()),
        learner_page: None,
        topic_pages: Vec::new(),
        notes: Vec::new(),
        left_out: 0,
        refresher,
        nudge,
    };
    if request.share == Share::Everything {
        add_shared(&mut context, files, history, &request.limits)?;
    }
    Ok(context)
}
