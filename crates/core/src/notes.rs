//! The learner's notes. The core never rewrites a note's body.

use crate::Files;
use crate::error::{Result, refused};
use crate::events::date;
use crate::pages::Page;
use crate::time::{Millis, check_offset, local, rfc3339};
use crate::topics::check_id;

pub const FOLDER: &str = "learner_repo/notes";

/// A note's id is its file name without `.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub path: String,
    pub page: Page,
}

fn note_id(path: &str) -> Option<&str> {
    let inside = path.strip_prefix(FOLDER)?.strip_prefix('/')?;
    if inside.starts_with("anchors/") {
        return None;
    }
    inside.rsplit('/').next()?.strip_suffix(".md")
}

/// Creates `notes/<year>/<date>-<slug>.md`, dated where the learner is: `now` moved by
/// their offset from UTC. The `created` label keeps the full time and offset.
pub fn create(
    files: &mut dyn Files,
    slug: &str,
    labels: &[(&str, &str)],
    body: &str,
    now: Millis,
    utc_offset_minutes: Option<i32>,
) -> Result<Note> {
    check_id(slug)?;
    check_offset(utc_offset_minutes)?;
    let (year, month, day) = date(local(now, utc_offset_minutes));
    let id = format!("{year:04}-{month:02}-{day:02}-{slug}");
    let path = format!("{FOLDER}/{year:04}/{id}.md");
    // Some disks ignore case, so such a pair would be one file.
    let taken = |note: &Note| note.id.to_lowercase() == id.to_lowercase();
    if list(files)?.iter().any(taken) {
        return refused(format!("there is already a note {id}"));
    }
    let mut page = Page::parse(format!("---\nid: {id}\n---\n"));
    for (key, value) in labels {
        page.set_label(key, value)?;
    }
    page.set_label("created", &rfc3339(now, utc_offset_minutes))?;
    let page = Page::parse(format!("{}\n{body}", page.text()));
    files.write(&path, page.text())?;
    Ok(Note { id, path, page })
}

/// Every note, including files the learner made by hand, in path order.
pub fn list(files: &dyn Files) -> Result<Vec<Note>> {
    let mut notes = Vec::new();
    for path in files.list(FOLDER)? {
        let Some(id) = note_id(&path) else {
            continue;
        };
        if let Some(text) = files.read(&path)? {
            notes.push(Note {
                id: id.to_string(),
                page: Page::parse(text),
                path,
            });
        }
    }
    Ok(notes)
}

pub fn read(files: &dyn Files, id: &str) -> Result<Option<Note>> {
    Ok(list(files)?.into_iter().find(|note| note.id == id))
}

pub fn set_label(files: &mut dyn Files, id: &str, key: &str, value: &str) -> Result<()> {
    let Some(mut note) = read(files, id)? else {
        return refused(format!("there is no note {id}"));
    };
    note.page.set_label(key, value)?;
    files.write(&note.path, note.page.text())
}
