//! Removes everything the core holds about one topic. Git history still has it, which the
//! app should say.

use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::error::{Result, refused};
use crate::topics::check_id;
use crate::{Files, anchors, events, notes, pages, topics};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Erased {
    pub removed_files: Vec<String>,
    pub changed_files: Vec<String>,
    pub events_removed: usize,
    /// Events that also name other topics and only lost this one.
    pub events_edited: usize,
    pub anchors_removed: usize,
    /// Notes labelled with the topic. They are the learner's, so they stay.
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

/// Rewrites a line-per-record file, and removes it when nothing is left.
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
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        let Ok(object) = serde_json::from_str(line) else {
            erased.unreadable_mentions += usize::from(line.contains(id));
            out.push_str(line);
            continue;
        };
        match change(object, erased) {
            Line::Keep => out.push_str(line),
            Line::Drop => {}
            Line::Replace(new) => {
                out.push_str(&new);
                out.push('\n');
            }
        }
    }
    if out == text {
    } else if out.is_empty() {
        files.remove(path)?;
        erased.removed_files.push(path.to_string());
    } else {
        files.write(path, &out)?;
        erased.changed_files.push(path.to_string());
    }
    Ok(())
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

/// The search index follows on its next update; `search::Index::erase_topic` does both.
pub fn topic(files: &mut dyn Files, id: &str) -> Result<Erased> {
    check_id(id)?;
    if id == pages::ABOUT_ME {
        return refused("about-me is not a topic");
    }
    let mut erased = Erased::default();

    let mut anchor_ids = HashSet::new();
    for path in files.list(events::FOLDER)? {
        rewrite(files, &path, id, &mut erased, |event, erased| {
            event_line(event, id, erased, &mut anchor_ids)
        })?;
    }

    let mut gone = HashSet::new();
    for path in files.list(anchors::FOLDER)? {
        rewrite(files, &path, id, &mut erased, |anchor, _| {
            let key = anchor.get("anchorId").or_else(|| anchor.get("anchor_id"));
            match key.and_then(Value::as_str) {
                Some(key) if anchor_ids.contains(key) => {
                    gone.insert(key.to_string());
                    Line::Drop
                }
                _ => Line::Keep,
            }
        })?;
    }
    erased.anchors_removed = gone.len();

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
