//! Where a highlight, note or drawing belongs, and finding that place again.

use std::ops::Range;

use learning_studio_proto::v1::Anchor;

use crate::Files;
use crate::erase::Erasures;
use crate::error::{Result, refused};
use crate::events::Records;
use crate::time::check_offset;
use crate::topics::{Table, check_id};

pub const FOLDER: &str = "learner_repo/notes/anchors";

/// `created` and `utcOffsetMinutes` are not listed, so an update that leaves them out
/// keeps them, as it keeps a newer version's fields.
const ANCHORS: Table = Table {
    id: ["anchorId", "anchor_id"],
    known: &[
        "anchorId",
        "anchor_id",
        "context",
        "sourceVersion",
        "source_version",
        "areas",
        "quote",
        "before",
        "after",
        "noteId",
        "note_id",
        "inkFile",
        "ink_file",
        "topicIds",
        "topic_ids",
    ],
};

/// `source` names the lesson, paper or article the anchors are in.
pub fn path(source: &str) -> Result<String> {
    check_id(source)?;
    Ok(format!("{FOLDER}/{source}.jsonl"))
}

pub fn parse(text: &str) -> Records<Anchor> {
    ANCHORS.parse(text, &Erasures::default())
}

pub fn read(files: &dyn Files, source: &str) -> Result<Records<Anchor>> {
    Ok(parse(&files.read(&path(source)?)?.unwrap_or_default()))
}

/// The host sets `created` and `utc_offset_minutes` on a new anchor.
pub fn put(files: &mut dyn Files, source: &str, anchor: &Anchor) -> Result<()> {
    check_offset(anchor.utc_offset_minutes)?;
    let path = path(source)?;
    // Some disks ignore case, so such a pair would be one file.
    let clash = |other: &String| *other != path && other.to_lowercase() == path.to_lowercase();
    if files.list(FOLDER)?.iter().any(clash) {
        return refused(format!("there are anchors for {source:?} in another case"));
    }
    ANCHORS.put(files, &path, anchor)
}

pub fn remove(files: &mut dyn Files, source: &str, anchor_id: &str) -> Result<()> {
    ANCHORS.remove(files, &path(source)?, anchor_id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The source is the same version, so the stored rectangles still fit.
    Areas,
    /// The bytes of the marked words in the text given.
    Text(Range<usize>),
    /// Not found. The anchor is kept.
    Lost,
}

/// `text` is the source as it is now, at `version`.
pub fn find(anchor: &Anchor, text: &str, version: &str) -> Place {
    if anchor.source_version == version && !anchor.areas.is_empty() {
        return Place::Areas;
    }
    // Lines get wrapped differently between versions and PDF extractions.
    let (hay, offsets) = squash(text);
    let (quote, _) = squash(&anchor.quote);
    let quote = quote.trim();
    if quote.is_empty() {
        return Place::Lost;
    }
    let (before, _) = squash(&anchor.before);
    let (after, _) = squash(&anchor.after);
    let score = |start: usize| {
        let left = hay[..start].trim_end().chars().rev();
        let right = hay[start + quote.len()..].trim_start().chars();
        same(left, before.trim().chars().rev()) + same(right, after.trim().chars())
    };
    let found: Vec<(usize, usize)> = hay
        .char_indices()
        .filter(|(i, _)| hay[*i..].starts_with(quote))
        .map(|(i, _)| (score(i), i))
        .collect();
    let best = found.iter().map(|(score, _)| *score).max();
    match found.iter().find(|(score, _)| Some(*score) == best) {
        // With several places and nothing around them matching, any pick would be a guess.
        Some(&(score, start)) if score > 0 || found.len() == 1 => {
            let last = start + quote.len() - quote.chars().next_back().map_or(0, char::len_utf8);
            let end = offsets[last]
                + text[offsets[last]..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8);
            Place::Text(offsets[start]..end)
        }
        _ => Place::Lost,
    }
}

fn same(a: impl Iterator<Item = char>, b: impl Iterator<Item = char>) -> usize {
    a.zip(b).take_while(|(x, y)| x == y).count()
}

/// Runs of white space become one space. The second value maps each byte back to the input.
fn squash(text: &str) -> (String, Vec<usize>) {
    let mut out = String::new();
    let mut offsets = Vec::new();
    for (at, c) in text.char_indices() {
        let c = if c.is_whitespace() { ' ' } else { c };
        if c == ' ' && out.ends_with(' ') {
            continue;
        }
        out.push(c);
        offsets.extend((0..c.len_utf8()).map(|i| at + i));
    }
    (out, offsets)
}
