//! Topics, and the "latest line for an id wins" files that anchors share.

use std::collections::BTreeMap;

use learning_studio_proto::v1::Topic;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::Files;
use crate::error::{Result, refused};
use crate::events::{Records, append_line};

pub const PATH: &str = "learner_repo/knowledge/topics.jsonl";

/// Refuses an id that is not safe as a file name. Ids are never rewritten.
pub fn check_id(id: &str) -> Result<()> {
    let plain = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    if !id.is_empty() && id.len() <= 128 && id.chars().all(plain) {
        Ok(())
    } else {
        refused(format!(
            "an id may only have letters, digits, - and _: {id:?}"
        ))
    }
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

    fn fold(&self, text: &str) -> (BTreeMap<String, Map<String, Value>>, usize) {
        let mut latest = BTreeMap::new();
        let mut unreadable = 0;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let object = serde_json::from_str::<Map<String, Value>>(line).ok();
            let Some((id, object)) = object.and_then(|o| Some((self.id_of(&o)?.to_string(), o)))
            else {
                unreadable += 1;
                continue;
            };
            if object.len() == 1 {
                latest.remove(&id);
            } else {
                latest.insert(id, object);
            }
        }
        (latest, unreadable)
    }

    pub(crate) fn parse<T: DeserializeOwned>(&self, text: &str) -> Records<T> {
        let (latest, mut unreadable) = self.fold(text);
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
        let (mut latest, _) = self.fold(&files.read(path)?.unwrap_or_default());
        let mut line = latest.remove(&id).unwrap_or_default();
        // A field left out of `new` was cleared, so the old value must not survive.
        line.retain(|key, _| !self.known.contains(&key.as_str()));
        line.extend(new);
        append_line(files, path, &Value::Object(line).to_string())
    }

    pub(crate) fn remove(&self, files: &mut dyn Files, path: &str, id: &str) -> Result<()> {
        check_id(id)?;
        let line = Map::from_iter([(self.id[0].to_string(), Value::from(id))]);
        append_line(files, path, &Value::Object(line).to_string())
    }
}

pub fn read(files: &dyn Files) -> Result<Records<Topic>> {
    Ok(TOPICS.parse(&files.read(PATH)?.unwrap_or_default()))
}

pub fn put(files: &mut dyn Files, topic: &Topic) -> Result<()> {
    TOPICS.put(files, PATH, topic)
}

pub fn remove(files: &mut dyn Files, id: &str) -> Result<()> {
    TOPICS.remove(files, PATH, id)
}
