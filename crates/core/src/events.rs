//! Layer 1: what happened, one event per line in a file per month.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use learning_studio_proto::v1::Event;

use crate::Files;
use crate::erase::{self, Erasures};
use crate::error::{Result, refused};
use crate::time::{Millis, day, event_time, millis};
use crate::topics::check_id;

pub const FOLDER: &str = "learner_repo/knowledge/events";

/// What a line-per-record file held. Lines that can't be read stay in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Records<T> {
    pub items: Vec<T>,
    pub unreadable: usize,
}

/// The UTC date as year, month and day (Howard Hinnant's civil-from-days).
pub(crate) fn date(at: Millis) -> (i64, i64, i64) {
    let z = day(at) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, doy - (153 * mp + 2) / 5 + 1)
}

/// Adds one line, without gluing it to a last line that lost its newline.
pub(crate) fn append_line(files: &mut dyn Files, path: &str, line: &str) -> Result<()> {
    let open = files
        .read(path)?
        .is_some_and(|text| !text.is_empty() && !text.ends_with('\n'));
    let start = if open { "\n" } else { "" };
    files.append(path, &format!("{start}{line}\n"))
}

struct Prepared {
    path: String,
    id: String,
    line: String,
}

/// An event ready to write, or `None` when all of it has been erased.
fn prepare(event: &Event, erasures: &Erasures) -> Result<Option<Prepared>> {
    check_id(&event.event_id)?;
    let Some(at) = event_time(event) else {
        return refused("the event has no time");
    };
    if !(1970..=9999).contains(&date(at).0) {
        return refused("the event's time is out of range");
    }
    if event.what.is_none() {
        return refused("the event does not say what happened");
    }
    if event
        .utc_offset_minutes
        .is_some_and(|m| m.unsigned_abs() > 14 * 60)
    {
        return refused("the event's UTC offset is out of range");
    }
    let mut event = event.clone();
    if !erasures.strip(&mut event) {
        return Ok(None);
    }
    let Ok(line) = serde_json::to_string(&event) else {
        return refused("the event can't be written as JSON");
    };
    Ok(Some(Prepared {
        path: month_file(at),
        id: event.event_id,
        line,
    }))
}

fn month_file(at: Millis) -> String {
    let (year, month, _) = date(at);
    format!("{FOLDER}/{year:04}-{month:02}.jsonl")
}

/// Appends the event to its month's file without reading that file. What was erased is
/// silently not written.
pub fn append(files: &mut dyn Files, event: &Event) -> Result<()> {
    let Some(Prepared { path, line, .. }) = prepare(event, &erase::erasures(files)?)? else {
        return Ok(());
    };
    // The empty line keeps this one apart from a last line that lost its newline.
    files.append(&path, &format!("\n{line}\n"))
}

/// Appends many events with one write per month, or none of them if any is refused. Events
/// already there are not repeated, and erased lines that came back are removed.
pub fn append_all(files: &mut dyn Files, events: &[Event]) -> Result<()> {
    let erasures = erase::erasures(files)?;
    let mut months: BTreeMap<String, Vec<Prepared>> = BTreeMap::new();
    for event in events {
        if let Some(ready) = prepare(event, &erasures)? {
            months.entry(ready.path.clone()).or_default().push(ready);
        }
    }
    for (path, ready) in months {
        let old = files.read(&path)?.unwrap_or_default();
        let mut text = erase::swept_events(&old, &erasures);
        // By id: a line that lost a topic is written differently from its source.
        let mut there: HashSet<String> = old
            .lines()
            .filter_map(|line| serde_json::from_str::<Event>(line).ok())
            .map(|event| event.event_id)
            .collect();
        for new in ready {
            if there.insert(new.id) {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&new.line);
                text.push('\n');
            }
        }
        if text != old {
            files.write(&path, &text)?;
        }
    }
    Ok(())
}

/// The events of one file's text, sorted by id, one per id. Erasures are not applied.
pub fn parse(text: &str) -> Records<Event> {
    parse_kept(text, &Erasures::default())
}

/// As [`parse`], without what has been erased.
pub(crate) fn parse_kept(text: &str, erasures: &Erasures) -> Records<Event> {
    let mut found = Vec::new();
    let mut unreadable = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        match serde_json::from_str::<Event>(line) {
            Ok(mut e) if !e.event_id.is_empty() && event_time(&e).is_some() => {
                if erasures.strip(&mut e) {
                    found.push((e, line));
                }
            }
            _ => unreadable += 1,
        }
    }
    Records {
        items: dedupe(found),
        unreadable,
    }
}

/// Of two lines with one id, the one naming fewer topics wins, so that an erased topic stays
/// erased after a union merge. The line itself breaks ties, whatever the file order.
fn dedupe(mut found: Vec<(Event, &str)>) -> Vec<Event> {
    found.sort_by(|(a, x), (b, y)| {
        (&a.event_id, a.topic_ids.len(), x).cmp(&(&b.event_id, b.topic_ids.len(), y))
    });
    found.dedup_by(|later, first| later.0.event_id == first.0.event_id);
    found.into_iter().map(|(event, _)| event).collect()
}

/// Events with `from <= at < to`; `None` leaves that side open.
pub fn read(files: &dyn Files, from: Option<Millis>, to: Option<Millis>) -> Result<Records<Event>> {
    let mut all = String::new();
    for path in files.list(FOLDER)? {
        if path.ends_with(".jsonl") {
            all.push_str(&files.read(&path)?.unwrap_or_default());
            all.push('\n');
        }
    }
    let mut records = parse_kept(&all, &erase::erasures(files)?);
    records.items.retain(|e| {
        let at = event_time(e);
        from.is_none_or(|from| at >= Some(from)) && to.is_none_or(|to| at < Some(to))
    });
    Ok(records)
}

/// The topics in `since` that an event later than their time there names.
pub(crate) fn named_since(
    files: &dyn Files,
    since: &BTreeMap<String, Millis>,
) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let Some(first) = since.values().min() else {
        return Ok(found);
    };
    // Earlier months can't hold anything later.
    let first = month_file(*first);
    for path in files.list(FOLDER)? {
        if path < first || !path.ends_with(".jsonl") {
            continue;
        }
        for event in parse(&files.read(&path)?.unwrap_or_default()).items {
            let at = event.at.as_ref().and_then(millis);
            for topic in event.topic_ids {
                if since.get(&topic).is_some_and(|erased| at > Some(*erased)) {
                    found.insert(topic);
                }
            }
        }
    }
    Ok(found)
}

/// Every line of either copy, once.
pub fn merge(ours: &str, theirs: &str) -> String {
    let mut seen = HashSet::new();
    let mut merged = String::new();
    for line in ours.split('\n').chain(theirs.split('\n')) {
        let bare = line.trim_end_matches('\r');
        if !bare.trim().is_empty() && seen.insert(bare) {
            merged.push_str(line);
            merged.push('\n');
        }
    }
    merged
}
