//! Erasing, and the record that makes it last. Git history still has what was erased, which
//! the app should say.

use std::collections::{BTreeMap, HashSet};

use learning_studio_proto::Timestamp;
use learning_studio_proto::v1::{Event, event::What};
use serde_json::{Map, Value};

use crate::error::{Result, refused};
use crate::pages::Page;
use crate::time::{Millis, event_time, millis, timestamp};
use crate::topics::check_topic_id;
use crate::{Files, anchors, events, notes, pages, topics};

/// One line per erasure: a topic id or `all`, and the time. Never rewritten.
pub const RECORD: &str = "learner_repo/knowledge/erased.jsonl";

const CONVERSATIONS: &str = "learner_repo/conversations";

/// Topic lines and pages written after an erasure carry its time, which tells them from old copies.
const STAMP: &str = "erasedAt";

/// When things were last erased.
#[derive(Debug, Clone, Default)]
pub(crate) struct Erasures {
    all: Option<Millis>,
    topics: BTreeMap<String, Millis>,
    /// The course concepts of an erased topic, which lines of a conversation name.
    concepts: BTreeMap<String, HashSet<String>>,
}

fn time_of(value: Option<&Value>) -> Option<Millis> {
    millis(&serde_json::from_value::<Timestamp>(value?.clone()).ok()?)
}

pub(crate) fn erasures(files: &dyn Files) -> Result<Erasures> {
    let mut found = Erasures::default();
    for line in files.read(RECORD)?.unwrap_or_default().lines() {
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(at) = time_of(record.get("at")) else {
            continue;
        };
        if record.get("all") == Some(&Value::Bool(true)) {
            found.all = found.all.max(Some(at));
        } else if let Some(id) = record.get("topicId").and_then(Value::as_str) {
            let latest = found.topics.entry(id.to_string()).or_insert(at);
            *latest = (*latest).max(at);
            let named = record.get("concepts").and_then(Value::as_array);
            let named = named.into_iter().flatten().filter_map(Value::as_str);
            let mine = found.concepts.entry(id.to_string()).or_default();
            mine.extend(named.map(str::to_string));
        }
    }
    Ok(found)
}

impl Erasures {
    /// The time up to which this topic is erased.
    pub(crate) fn since(&self, topic: &str) -> Option<Millis> {
        self.topics.get(topic).copied().max(self.all)
    }

    fn covers(&self, topic: &str, at: Millis) -> bool {
        self.since(topic).is_some_and(|erased| at <= erased)
    }

    /// A teacher's line in a conversation that states a belief, from before an erasure that
    /// may cover it. One that names no concept is about a subject, which any topic feeds.
    fn covers_line(&self, line: &Map<String, Value>) -> bool {
        if line.get("kind").and_then(Value::as_str) != Some("belief") {
            return false;
        }
        let at = time_of(line.get("ts")).unwrap_or(Millis::MIN);
        let about = line.get("why_concept_id").and_then(Value::as_str);
        let mine = |topic: &str| {
            about.is_none_or(|c| {
                c == topic || self.concepts.get(topic).is_some_and(|all| all.contains(c))
            })
        };
        self.all.is_some_and(|erased| at <= erased)
            || self
                .topics
                .iter()
                .any(|(topic, &erased)| at <= erased && mine(topic))
    }

    /// Takes erased topics out of the event. False when none of the event may stay.
    pub(crate) fn strip(&self, event: &mut Event) -> bool {
        let at = event_time(event).unwrap_or(Millis::MIN);
        if self.all.is_some_and(|erased| at <= erased) {
            return false;
        }
        let about = match &event.what {
            Some(What::PageEdit(edit)) => Some(edit.page_id.as_str()),
            Some(What::Refresher(r)) => Some(r.topic_id.as_str()),
            _ => None,
        };
        if about.is_some_and(|topic| self.covers(topic, at)) {
            return false;
        }
        let named = event.topic_ids.len();
        event.topic_ids.retain(|t| !self.covers(t, at));
        named == 0 || !event.topic_ids.is_empty()
    }

    /// Whether a topic line was written without knowing of the latest erasure.
    pub(crate) fn stale(&self, id: &str, line: &Map<String, Value>) -> bool {
        // A removal line holds no data and always applies.
        line.len() > 1
            && self
                .since(id)
                .is_some_and(|erased| time_of(line.get(STAMP)) < Some(erased))
    }

    /// Whether a page is a copy from before its erasure. A page without the header the core
    /// writes is the learner's own and never counts as one.
    pub(crate) fn stale_page(&self, id: &str, page: &Page) -> bool {
        let stamped = page.label(STAMP).map(Value::String);
        page.id().as_deref() == Some(id)
            && self
                .since(id)
                .is_some_and(|erased| time_of(stamped.as_ref()) < Some(erased))
    }

    pub(crate) fn stamp_page(&self, id: &str, page: &mut Page) -> Result<()> {
        if let Some(erased) = self.since(id)
            && let Ok(Value::String(at)) = serde_json::to_value(timestamp(erased))
        {
            page.set_label(STAMP, &at)?;
        }
        Ok(())
    }

    pub(crate) fn stamp(&self, id: &str, line: &mut Map<String, Value>) {
        if let Some(erased) = self.since(id)
            && let Ok(at) = serde_json::to_value(timestamp(erased))
        {
            line.insert(STAMP.to_string(), at);
        }
    }
}

/// Appends to the record before anything is deleted, so that a failure part way through
/// still leaves the data ignored.
fn note_erasure(files: &mut dyn Files, mut record: Map<String, Value>, now: Millis) -> Result<()> {
    let Ok(at) = serde_json::to_value(timestamp(now)) else {
        return refused("the time is out of range");
    };
    record.insert("at".to_string(), at);
    files.append(RECORD, &format!("\n{}\n", Value::Object(record)))
}

/// The text of a line-per-record file with each JSON line passed through `change`.
fn filtered(text: &str, mut change: impl FnMut(Map<String, Value>) -> Line) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        match serde_json::from_str(line).map(&mut change) {
            Err(_) | Ok(Line::Keep) => out.push_str(line),
            Ok(Line::Drop) => {}
            Ok(Line::Replace(new)) => {
                out.push_str(&new);
                out.push('\n');
            }
        }
    }
    out
}

/// An events file without the erased lines that a merge or an old source brought back.
pub(crate) fn swept_events(text: &str, erasures: &Erasures) -> String {
    filtered(text, |mut object| {
        let Ok(mut event) = serde_json::from_value::<Event>(Value::Object(object.clone())) else {
            return Line::Keep;
        };
        let named = event.topic_ids.len();
        if !erasures.strip(&mut event) {
            Line::Drop
        } else if event.topic_ids.len() < named {
            object.remove("topic_ids");
            object.insert("topicIds".to_string(), event.topic_ids.into());
            Line::Replace(Value::Object(object).to_string())
        } else {
            Line::Keep
        }
    })
}

pub(crate) fn swept_topics(text: &str, erasures: &Erasures) -> String {
    filtered(text, |topic| {
        let id = topic.get("topicId").or_else(|| topic.get("topic_id"));
        if id
            .and_then(Value::as_str)
            .is_some_and(|id| erasures.stale(id, &topic))
        {
            Line::Drop
        } else {
            Line::Keep
        }
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Erased {
    pub removed_files: Vec<String>,
    pub changed_files: Vec<String>,
    pub events_removed: usize,
    /// Events that also name other topics and only lost this one.
    pub events_edited: usize,
    /// Ids of the highlights and ink that were tied to it. Anchors and notes are the
    /// learner's, so they stay.
    pub anchors_left: Vec<String>,
    /// Notes labelled with the topic.
    pub notes_left: Vec<String>,
    /// Damaged lines that mention the id and were left alone.
    pub unreadable_mentions: usize,
}

/// A JSON field in either proto spelling.
fn field<'a>(object: &'a Value, name: &str, snake: &str) -> Option<&'a Value> {
    object.get(name).or_else(|| object.get(snake))
}

/// Takes `id` out of a list of strings. True when it was there.
fn take(object: &mut Map<String, Value>, keys: &[&str], id: &str) -> bool {
    let mut found = false;
    for key in keys {
        if let Some(Value::Array(list)) = object.get_mut(*key) {
            let before = list.len();
            list.retain(|v| v.as_str() != Some(id));
            found |= list.len() < before;
        }
    }
    found
}

enum Line {
    Keep,
    Drop,
    Replace(String),
}

/// Writes `new` in place of `old`, and removes the file when nothing is left.
fn replace(
    files: &mut dyn Files,
    path: &str,
    old: &str,
    new: &str,
    erased: &mut Erased,
) -> Result<()> {
    if new == old {
    } else if new.trim().is_empty() {
        files.remove(path)?;
        erased.removed_files.push(path.to_string());
    } else {
        files.write(path, new)?;
        erased.changed_files.push(path.to_string());
    }
    Ok(())
}

fn rewrite(
    files: &mut dyn Files,
    path: &str,
    id: &str,
    erased: &mut Erased,
    mut change: impl FnMut(Map<String, Value>, &mut Erased) -> Line,
) -> Result<()> {
    let Some(text) = files.read(path)? else {
        return Ok(());
    };
    let damaged = text
        .lines()
        .filter(|l| serde_json::from_str::<Map<String, Value>>(l).is_err());
    erased.unreadable_mentions += damaged.filter(|l| l.contains(id)).count();
    let new = filtered(&text, |object| change(object, erased));
    replace(files, path, &text, &new, erased)
}

/// Events that are about the topic alone, noting the anchors they made.
fn event_line(
    mut event: Map<String, Value>,
    id: &str,
    erased: &mut Erased,
    anchor_ids: &mut HashSet<String>,
) -> Line {
    let object = Value::Object(event.clone());
    let about = |what: Option<&Value>, name, snake| {
        what.and_then(|w| field(w, name, snake))
            .and_then(Value::as_str)
            == Some(id)
    };
    // A page edit or refresher carries the topic's own text, whatever else it names.
    let own = about(field(&object, "pageEdit", "page_edit"), "pageId", "page_id")
        || about(object.get("refresher"), "topicId", "topic_id");
    let named = take(&mut event, &["topicIds", "topic_ids"], id);
    let others = ["topicIds", "topic_ids"]
        .iter()
        .any(|key| matches!(event.get(*key), Some(Value::Array(l)) if !l.is_empty()));
    if own || named && !others {
        erased.events_removed += 1;
        let note = field(&object, "noteTaken", "note_taken");
        let anchor = note.and_then(|n| field(n, "anchorId", "anchor_id"));
        anchor_ids.extend(anchor.and_then(Value::as_str).map(str::to_string));
        Line::Drop
    } else if named {
        erased.events_edited += 1;
        Line::Replace(Value::Object(event).to_string())
    } else {
        Line::Keep
    }
}

/// Takes the belief lines that an erasure covers out of every conversation. What the
/// learner wrote and the talk about the lesson stay.
fn sweep_conversations(files: &mut dyn Files, erased: &mut Erased) -> Result<()> {
    let erasures = erasures(files)?;
    for path in files.list(CONVERSATIONS)? {
        if !path.ends_with(".jsonl") {
            continue;
        }
        let old = files.read(&path)?.unwrap_or_default();
        let new = filtered(&old, |line| {
            if erasures.covers_line(&line) {
                Line::Drop
            } else {
                Line::Keep
            }
        });
        replace(files, &path, &old, &new, erased)?;
    }
    Ok(())
}

/// The search index follows on its next update; `search::Index::erase_topic` does both.
pub fn topic(files: &mut dyn Files, id: &str, now: Millis) -> Result<Erased> {
    check_topic_id(id)?;
    if id == pages::ABOUT_ME {
        return refused("about-me is not a topic");
    }
    let concepts: Vec<Value> = topics::read(files)?
        .items
        .into_iter()
        .filter(|t| t.topic_id == id)
        .flat_map(|t| t.concepts)
        .map(|c| c.concept_id.into())
        .collect();
    let mut record = Map::from_iter([("topicId".to_string(), Value::from(id))]);
    if !concepts.is_empty() {
        record.insert("concepts".to_string(), concepts.into());
    }
    note_erasure(files, record, now)?;
    let mut erased = Erased::default();
    sweep_conversations(files, &mut erased)?;

    let mut anchor_ids = HashSet::new();
    for path in files.list(events::FOLDER)? {
        rewrite(files, &path, id, &mut erased, |event, erased| {
            event_line(event, id, erased, &mut anchor_ids)
        })?;
    }

    for path in files.list(anchors::FOLDER)? {
        for anchor in anchors::parse(&files.read(&path)?.unwrap_or_default()).items {
            if anchor.topic_ids.iter().any(|t| t == id) || anchor_ids.contains(&anchor.anchor_id) {
                erased.anchors_left.push(anchor.anchor_id);
            }
        }
        // Older lines lose the id too, and no line is dropped.
        rewrite(files, &path, id, &mut erased, |mut anchor, _| {
            if take(&mut anchor, &["topicIds", "topic_ids"], id) {
                Line::Replace(Value::Object(anchor).to_string())
            } else {
                Line::Keep
            }
        })?;
    }

    rewrite(files, topics::PATH, id, &mut erased, |mut topic, _| {
        let key = topic.get("topicId").or_else(|| topic.get("topic_id"));
        if key.and_then(Value::as_str) == Some(id) {
            Line::Drop
        } else if take(&mut topic, &["prerequisites"], id) {
            Line::Replace(Value::Object(topic).to_string())
        } else {
            Line::Keep
        }
    })?;

    let page = pages::path(id)?;
    if files.read(&page)?.is_some() {
        files.remove(&page)?;
        erased.removed_files.push(page);
    }
    let index = format!("{}/index.md", pages::WIKI);
    if files.read(&index)?.is_some() {
        pages::write_index(files)?;
        erased.changed_files.push(index);
    }
    // Calculated from the events, so it is rebuilt without them.
    files.remove("local/beliefs.json")?;

    erased.notes_left = notes::list(files)?
        .into_iter()
        .filter(|note| note.page.values("topics").iter().any(|t| t == id))
        .map(|note| note.path)
        .collect();
    Ok(erased)
}

/// Erases everything the teacher knows: events, topics and pages. Notes, highlights and ink
/// are the learner's and stay.
pub fn all(files: &mut dyn Files, now: Millis) -> Result<Erased> {
    let record = Map::from_iter([("all".to_string(), Value::Bool(true))]);
    note_erasure(files, record, now)?;
    let mut erased = Erased::default();
    sweep_conversations(files, &mut erased)?;
    let mut doomed = files.list(events::FOLDER)?;
    for path in &doomed {
        let text = files.read(path)?.unwrap_or_default();
        erased.events_removed += events::parse(&text).items.len();
    }
    doomed.extend(files.list(pages::WIKI)?);
    doomed.push(topics::PATH.to_string());
    for path in doomed {
        if files.read(&path)?.is_some() {
            files.remove(&path)?;
            erased.removed_files.push(path);
        }
    }
    files.remove("local/beliefs.json")?;
    erased.notes_left = notes::list(files)?.into_iter().map(|n| n.path).collect();
    for path in files.list(anchors::FOLDER)? {
        let found = anchors::parse(&files.read(&path)?.unwrap_or_default()).items;
        erased
            .anchors_left
            .extend(found.into_iter().map(|a| a.anchor_id));
    }
    Ok(erased)
}

/// Removes erased lines and pages that came back through a merge or an import. They are ignored either way; this
/// takes them off the disk.
pub fn sweep(files: &mut dyn Files) -> Result<Erased> {
    let erasures = erasures(files)?;
    let mut erased = Erased::default();
    for path in files.list(events::FOLDER)? {
        let old = files.read(&path)?.unwrap_or_default();
        let new = swept_events(&old, &erasures);
        replace(files, &path, &old, &new, &mut erased)?;
    }
    if let Some(old) = files.read(topics::PATH)? {
        let new = swept_topics(&old, &erasures);
        replace(files, topics::PATH, &old, &new, &mut erased)?;
    }
    sweep_conversations(files, &mut erased)?;
    let mut swept_page = false;
    for (id, path) in pages::all(files)? {
        let page = Page::parse(files.read(&path)?.unwrap_or_default());
        if erasures.stale_page(&id, &page) {
            files.remove(&path)?;
            erased.removed_files.push(path);
            swept_page = true;
        }
    }
    let index = format!("{}/index.md", pages::WIKI);
    if swept_page && files.read(&index)?.is_some() {
        pages::write_index(files)?;
        erased.changed_files.push(index);
    }
    if !(erased.changed_files.is_empty() && erased.removed_files.is_empty()) {
        files.remove("local/beliefs.json")?;
    }
    Ok(erased)
}
