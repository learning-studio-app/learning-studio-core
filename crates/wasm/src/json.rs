//! The core's results as JSON, with the same key spelling as the proto types.

use learning_studio_core::erase::Erased;
use learning_studio_core::notes::Note;
use learning_studio_core::pages::Page;
use learning_studio_core::search::Hit;
use learning_studio_core::{Error, Result};
use serde::Serialize;
use serde_json::{Map, Value, json};

fn camel(key: &str) -> String {
    let mut upper = false;
    key.chars()
        .filter_map(|c| {
            if c == '_' {
                upper = true;
                None
            } else if std::mem::take(&mut upper) {
                Some(c.to_ascii_uppercase())
            } else {
                Some(c)
            }
        })
        .collect()
}

fn camel_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => map
            .into_iter()
            .map(|(k, v)| (camel(&k), camel_keys(v)))
            .collect::<Map<_, _>>()
            .into(),
        Value::Array(list) => list.into_iter().map(camel_keys).collect(),
        other => other,
    }
}

/// For proto types and the rules' results, none of which has maps keyed by data.
pub fn value(result: impl Serialize) -> Result<Value> {
    serde_json::to_value(result)
        .map(camel_keys)
        .map_err(|e| Error::Refused(format!("can't be written as JSON: {e}")))
}

fn labels(page: &Page) -> Value {
    page.labels()
        .into_iter()
        .map(|(key, values)| (key, json!(values)))
        .collect::<Map<_, _>>()
        .into()
}

pub fn page(id: &str, page: &Page) -> Value {
    json!({ "id": id, "labels": labels(page), "text": page.text() })
}

pub fn note(note: &Note) -> Value {
    json!({
        "id": note.id,
        "path": note.path,
        "labels": labels(&note.page),
        "body": note.page.body(),
        "text": note.page.text(),
    })
}

pub fn hit(hit: Hit) -> Value {
    json!({
        "kind": format!("{:?}", hit.kind).to_lowercase(),
        "id": hit.id,
        "path": hit.path,
        "title": hit.title,
        "snippet": hit.snippet,
    })
}

pub fn erased(e: Erased) -> Value {
    json!({
        "removedFiles": e.removed_files,
        "changedFiles": e.changed_files,
        "eventsRemoved": e.events_removed,
        "eventsEdited": e.events_edited,
        "anchorsRemoved": e.anchors_removed,
        "notesLeft": e.notes_left,
        "unreadableMentions": e.unreadable_mentions,
    })
}
