//! Topics, and the "latest line for an id wins" files that anchors share.

use std::collections::{BTreeMap, BTreeSet};

use learning_studio_proto::v1::Topic;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::Files;
use crate::erase::{self, Erasures};
use crate::error::{Result, refused};
use crate::events::{self, Records, append_line};

pub const PATH: &str = "learner_repo/knowledge/topics.jsonl";

/// Names Windows keeps for devices, with or without an extension.
fn is_device(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let numbered = name
        .strip_prefix("com")
        .or_else(|| name.strip_prefix("lpt"));
    matches!(name.as_str(), "con" | "prn" | "aux" | "nul")
        || numbered.is_some_and(|n| n.chars().count() == 1 && n.chars().all(char::is_numeric))
}

/// Refuses an id that is not safe as a file name. Ids are never rewritten.
pub fn check_id(id: &str) -> Result<()> {
    let plain = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    // An empty part is a leading, trailing or double dot.
    let parts = |part: &str| !part.is_empty() && part.chars().all(plain);
    if id.len() <= 128 && id.split('.').all(parts) && !id.split('.').next().is_some_and(is_device) {
        Ok(())
    } else {
        refused(format!(
            "an id is letters, digits, - and _, with single dots inside: {id:?}"
        ))
    }
}

/// A topic id names its page, and some disks ignore case, so it has no upper case.
pub fn check_topic_id(id: &str) -> Result<()> {
    check_id(id)?;
    if id.chars().any(char::is_uppercase) {
        return refused(format!("a topic id has no upper case: {id:?}"));
    }
    Ok(())
}

/// One kind of record: its id key and every key this version knows, in both JSON spellings.
pub(crate) struct Table {
    pub id: [&'static str; 2],
    pub known: &'static [&'static str],
}

const TOPICS: Table = Table {
    id: ["topicId", "topic_id"],
    known: &[
        "topicId",
        "topic_id",
        "name",
        "areaId",
        "area_id",
        "concepts",
        "prerequisites",
    ],
};

impl Table {
    pub(crate) fn id_of<'a>(&self, line: &'a Map<String, Value>) -> Option<&'a str> {
        self.id.iter().find_map(|key| line.get(*key)?.as_str())
    }

    fn fold(
        &self,
        text: &str,
        erasures: &Erasures,
    ) -> (BTreeMap<String, Map<String, Value>>, usize) {
        let mut latest = BTreeMap::new();
        let mut unreadable = 0;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let object = serde_json::from_str::<Map<String, Value>>(line).ok();
            let Some((id, object)) = object.and_then(|o| Some((self.id_of(&o)?.to_string(), o)))
            else {
                unreadable += 1;
                continue;
            };
            if erasures.stale(&id, &object) {
                continue;
            }
            if object.len() == 1 {
                latest.remove(&id);
            } else {
                latest.insert(id, object);
            }
        }
        (latest, unreadable)
    }

    pub(crate) fn parse<T: DeserializeOwned>(&self, text: &str, erasures: &Erasures) -> Records<T> {
        let (latest, mut unreadable) = self.fold(text, erasures);
        let mut items = Vec::new();
        for object in latest.into_values() {
            match serde_json::from_value(Value::Object(object)) {
                Ok(item) => items.push(item),
                Err(_) => unreadable += 1,
            }
        }
        Records { items, unreadable }
    }

    /// Appends the new state, carrying over fields a newer version added.
    pub(crate) fn put(
        &self,
        files: &mut dyn Files,
        path: &str,
        record: &impl Serialize,
    ) -> Result<()> {
        let Ok(Value::Object(new)) = serde_json::to_value(record) else {
            return refused("the record can't be written as JSON");
        };
        let id = self.id_of(&new).unwrap_or_default().to_string();
        check_id(&id)?;
        if new.len() == 1 {
            return refused("a record with only an id would remove it");
        }
        let erasures = erase::erasures(files)?;
        let old = files.read(path)?.unwrap_or_default();
        let (mut latest, _) = self.fold(&old, &erasures);
        let stored = latest.remove(&id);
        let mut line = stored.clone().unwrap_or_default();
        // A field left out of `new` was cleared, so the old value must not survive.
        line.retain(|key, _| !self.known.contains(&key.as_str()));
        line.extend(new);
        erasures.stamp(&id, &mut line);
        let kept = erase::swept_topics(&old, &erasures);
        if kept != old {
            files.write(path, &kept)?;
        }
        // Loading a course again must not grow the file.
        if stored.as_ref() == Some(&line) {
            return Ok(());
        }
        append_line(files, path, &Value::Object(line).to_string())
    }

    pub(crate) fn remove(&self, files: &mut dyn Files, path: &str, id: &str) -> Result<()> {
        check_id(id)?;
        let line = Map::from_iter([(self.id[0].to_string(), Value::from(id))]);
        append_line(files, path, &Value::Object(line).to_string())
    }
}

pub fn read(files: &dyn Files) -> Result<Records<Topic>> {
    let erasures = erase::erasures(files)?;
    let text = files.read(PATH)?.unwrap_or_default();
    let mut found: Records<Topic> = TOPICS.parse(&text, &erasures);
    // An erased topic stays out, however it was written again, until there is new evidence.
    let since: BTreeMap<String, _> = found
        .items
        .iter()
        .flat_map(|t| t.prerequisites.iter().chain([&t.topic_id]))
        .filter_map(|id| Some((id.clone(), erasures.since(id)?)))
        .collect();
    let mut hidden: BTreeSet<String> = since.keys().cloned().collect();
    for id in events::named_since(files, &since)? {
        hidden.remove(&id);
    }
    found.items.retain(|t| !hidden.contains(&t.topic_id));
    for topic in &mut found.items {
        topic.prerequisites.retain(|p| !hidden.contains(p));
    }
    Ok(found)
}

pub fn put(files: &mut dyn Files, topic: &Topic) -> Result<()> {
    check_topic_id(&topic.topic_id)?;
    TOPICS.put(files, PATH, topic)
}

pub fn remove(files: &mut dyn Files, id: &str) -> Result<()> {
    TOPICS.remove(files, PATH, id)
}

/// A subject's name for a line: the course's title for it, else one made from its first
/// topic in `topics`, never the raw id.
pub fn subject_name(topics: &[Topic], area_id: &str, course_title: Option<&str>) -> String {
    if let Some(title) = course_title.map(str::trim).filter(|t| !t.is_empty()) {
        return title.to_string();
    }
    let mut mine = topics.iter().filter(|t| t.area_id == area_id);
    match mine.find(|t| !t.name.is_empty()) {
        Some(first) => format!("{} and related topics", first.name),
        None => "this subject".to_string(),
    }
}
