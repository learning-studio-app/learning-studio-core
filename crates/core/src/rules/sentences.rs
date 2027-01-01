//! The fixed sentences the teacher writes on a topic page (R30.6 of the app's spec), and
//! which of its older ones they replace. The pages are shared, so the words are too.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::history::{History, Step, Track};
use super::teach::{Line, LineId, Moment};
use crate::context::Today;
use crate::pages::{MAX_TEACHER_SENTENCES, Page};
use crate::proto::{Event, TopicState, event::What};

/// The section the teacher writes in.
pub const SECTION: &str = "What I've seen";

const RETURNED: &str = "Came back after ";
const MIXED_UP: &str = "Wrong when sure on ";
const HELPED: &str = " was followed by a right answer ";
const SETTLED: &str = "Right first time on ";

/// One `edit_page` to make.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub section: String,
    /// Empty to add a sentence.
    pub old_text: String,
    /// Empty to remove one.
    pub new_text: String,
    pub evidence: Vec<String>,
}

/// A sentence with the events it comes from, and what marks its kind.
struct Said {
    kind: &'static str,
    text: String,
    evidence: Vec<String>,
}

fn time_words(days: i64) -> String {
    match days {
        1 => "1 day".to_string(),
        d if d < 14 => format!("{d} days"),
        d => format!("{} weeks", (d + 3) / 7),
    }
}

fn help_words(kind: &str) -> &'static str {
    match kind {
        "stepping_back" => "Stepping back",
        "short_bridge" => "A short bridge",
        "warm_up" => "A warm-up",
        "detour" => "A detour",
        "another_way" => "Another explanation",
        "hint" => "A hint",
        _ => "Help",
    }
}

fn ids(steps: &[&Step]) -> Vec<String> {
    steps.iter().map(|s| s.id.to_string()).collect()
}

/// "Came back after …", for the verdict just given.
fn returned(track: &Track, today: Today, line: &Line) -> Option<Said> {
    let (how, now) = match line.id {
        LineId::V1 => ("right first time", "Still there"),
        LineId::V2 => ("wrong first, right after the bridge", "Faded, not lost"),
        LineId::V3 => ("wrong again after the bridge", "Gone for now"),
        _ => return None,
    };
    let answers: Vec<&Step> = track
        .answers
        .iter()
        .filter(|s| s.day == today.day)
        .collect();
    let (after, date) = (time_words(line.days?), today.date(today.day));
    (!answers.is_empty()).then(|| Said {
        kind: RETURNED,
        text: format!("{RETURNED}{after} on {date}: {how}. {now}."),
        evidence: ids(&answers),
    })
}

/// While there is a mix-up on the topic: its last two days.
fn mixed_up(history: &History, track: &Track, today: Today, topic: &str) -> Option<Said> {
    let found = history.mix_up(topic)?;
    let cited: Vec<String> = found
        .reasons
        .into_iter()
        .flat_map(|r| r.event_ids)
        .collect();
    let days: BTreeSet<i64> = track
        .answers
        .iter()
        .filter(|s| cited.iter().any(|id| id == s.id))
        .map(|s| s.day)
        .collect();
    let mut last = days.into_iter().rev();
    let (second, first) = (last.next()?, last.next()?);
    let text = format!(
        "{MIXED_UP}{} and {}.",
        today.date(first),
        today.date(second)
    );
    Some(Said {
        kind: MIXED_UP,
        text,
        evidence: cited,
    })
}

/// The kind of help used on this topic that is most often followed by a right answer.
fn helped(history: &History, track: &Track, now: i64) -> Option<Said> {
    let here: BTreeSet<&str> = track.uses.iter().filter_map(|u| u.help).collect();
    let helps = history.beliefs_where(now, |_| false).helps;
    let share = |followed: usize, uses: usize| followed as f64 / uses as f64;
    let best = helps
        .into_iter()
        .filter(|h| here.contains(h.kind.as_str()) && h.followed_by_right > 0)
        .max_by(|a, b| {
            share(a.followed_by_right, a.uses)
                .total_cmp(&share(b.followed_by_right, b.uses))
                .then_with(|| b.kind.cmp(&a.kind))
        })?;
    let text = format!(
        "{}{HELPED}{} times out of {}.",
        help_words(&best.kind),
        best.followed_by_right,
        best.uses
    );
    Some(Said {
        kind: HELPED,
        text,
        evidence: best.reasons.into_iter().flat_map(|r| r.event_ids).collect(),
    })
}

/// Once a solid topic was right unaided on two days or more.
fn settled(history: &History, track: &Track, today: Today, topic: &str, now: i64) -> Option<Said> {
    let pace = history.pace_of(topic);
    if track.state(&history.params, pace, now).0 != TopicState::Strong {
        return None;
    }
    let right: Vec<&Step> = track
        .answers
        .iter()
        .filter(|s| s.unaided && s.correct)
        .collect();
    let days: BTreeSet<i64> = right.iter().map(|s| s.day).collect();
    let last = *days.last()?;
    let text = format!(
        "{SETTLED}{} different days, the last on {}.",
        days.len(),
        today.date(last)
    );
    (days.len() >= 2).then(|| Said {
        kind: SETTLED,
        text,
        evidence: ids(&right),
    })
}

/// The teacher's sentences on the page as (section, text), the longest standing first.
fn teachers(history: &History, page: &Page) -> Vec<(String, String)> {
    let id = page.id().unwrap_or_default();
    let mut written: BTreeMap<&str, &str> = BTreeMap::new();
    let mut edits = Vec::new();
    for (_, event) in history.events() {
        if let Some(What::PageEdit(edit)) = &event.what
            && edit.page_id == id
        {
            written.insert(&edit.new_text, &event.event_id);
            edits.push(Event::clone(event));
        }
    }
    let mut found: Vec<(String, String)> = page
        .sentences(&edits)
        .into_iter()
        .filter(|s| s.teacher)
        .map(|s| (s.section, s.text))
        .collect();
    found.sort_by_key(|(_, text)| written.get(text.as_str()).copied());
    found
}

/// The edits that bring a topic's page up to date after an answer or a refresher, to make
/// in this order. `line` is what was just said about the topic. After a return, what the
/// teacher said before gives way to what holds now; otherwise a sentence replaces the one of
/// its own kind. The page never gets more than it may hold.
pub fn page_changes(
    history: &History,
    moment: &Moment,
    topic: &str,
    line: Option<&Line>,
    page: Option<&Page>,
) -> Vec<Change> {
    let Some(track) = history.tracks.get(topic).filter(|_| !moment.paused) else {
        return Vec::new();
    };
    let now = moment.now;
    let today = Today::new(history, now, moment.utc_offset_minutes);
    let back = line
        .filter(|l| l.topic_id.as_deref() == Some(topic))
        .and_then(|l| returned(track, today, l));
    let on_return = back.is_some();
    let mut says: Vec<Said> = back.into_iter().collect();
    says.extend(mixed_up(history, track, today, topic));
    says.extend(if on_return {
        helped(history, track, now)
    } else {
        settled(history, track, today, topic, now)
    });

    let mut had = page.map_or_else(Vec::new, |p| teachers(history, p));
    // A return already written down, by a refresher's last check, stays as it is.
    if says.iter().all(|s| had.iter().any(|(_, t)| *t == s.text)) {
        return Vec::new();
    }
    let mut changes = Vec::new();
    if on_return {
        let stays = |text: &String| says.iter().any(|s| s.text == *text);
        for (section, text) in had.iter().filter(|(_, t)| !stays(t)) {
            changes.push(Change {
                section: section.clone(),
                old_text: text.clone(),
                new_text: String::new(),
                evidence: says[0].evidence.clone(),
            });
        }
        had.retain(|(_, t)| stays(t));
    }
    for said in says {
        if had.iter().any(|(_, t)| *t == said.text) {
            continue;
        }
        let same = had.iter().position(|(_, t)| t.contains(said.kind));
        let full = had.len() >= MAX_TEACHER_SENTENCES;
        let (section, old_text) = match same.or(full.then_some(0)) {
            Some(at) => had.remove(at),
            None => (SECTION.to_string(), String::new()),
        };
        had.push((section.clone(), said.text.clone()));
        changes.push(Change {
            section,
            old_text,
            new_text: said.text,
            evidence: said.evidence,
        });
    }
    changes
}
