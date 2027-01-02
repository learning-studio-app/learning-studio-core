//! Which tree two devices agree on, given the one they last shared.

use std::collections::{BTreeSet, HashMap};

use serde_json::{Map, Value};

use super::Tree;
use crate::error::{Result, refused};
use crate::topics::check_topic_id;
use crate::{Files, erase, pages};

const ERASED: &str = "knowledge/erased.jsonl";
const INDEX: &str = "knowledge/wiki/index.md";

/// A file that only the host knows how to merge, changed on both sides. The trees let it
/// read what belongs with the file, such as the journal beside `learner_state.json`.
pub struct Conflict<'a> {
    pub path: &'a str,
    pub base: &'a Tree,
    pub ours: &'a Tree,
    pub theirs: &'a Tree,
}

/// The host's merge of one file. `None` keeps ours and sets theirs aside.
pub type Resolve<'a> = dyn FnMut(&Conflict) -> Option<Vec<u8>> + 'a;

#[derive(Debug, Default)]
pub struct Merged {
    pub tree: Tree,
    /// Pages and notes where both texts of some passage were kept.
    pub both_kept: Vec<String>,
    /// Theirs of each file the tree does not hold, which the host must keep.
    pub set_aside: Vec<(String, Vec<u8>)>,
}

enum Kind {
    /// One record per line, combined line by line.
    Lines,
    Page(String),
    Note,
    /// Handwriting and pictures: both stay.
    Opaque,
    Host,
}

fn kind(path: &str) -> Kind {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["knowledge", "events", _] | ["knowledge", "topics.jsonl"] | ["notes", "anchors", _] => {
            Kind::Lines
        }
        ["knowledge", "wiki", rest @ ..] if path.ends_with(".md") => {
            let id = match rest {
                ["topics", name] => name.strip_suffix(".md"),
                ["about-me.md"] => Some(pages::ABOUT_ME),
                _ => None,
            };
            match id.filter(|id| check_topic_id(id).is_ok()) {
                Some(id) => Kind::Page(id.to_string()),
                None => Kind::Note,
            }
        }
        // Notes in the plugin's and the app's older form.
        ["notes", name] if name.ends_with(".jsonl") => Kind::Host,
        ["knowledge" | "notes", ..] if path.ends_with(".md") => Kind::Note,
        ["knowledge" | "notes", ..] => Kind::Opaque,
        _ => Kind::Host,
    }
}

/// `path` with a mark of the content before its extension, so that a copy never replaces a
/// different one.
pub(super) fn marked(path: &str, content: &[u8]) -> String {
    // FNV-1a: the names must not depend on the device or the build.
    let hash = content.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    match path.rsplit_once('.') {
        Some((stem, extension)) if !extension.contains('/') => {
            format!("{stem}.{hash:016x}.{extension}")
        }
        _ => format!("{path}.{hash:016x}"),
    }
}

/// Three-way merge of the lines of a file, counted, so that a line erasing removed or
/// rewrote on one side stays removed, and one that repeats an earlier state stays.
fn lines(base: &[u8], ours: &[u8], theirs: &[u8]) -> Vec<u8> {
    fn split(text: &[u8]) -> impl Iterator<Item = &[u8]> {
        text.split(|b| *b == b'\n')
            .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
            .filter(|line| !line.trim_ascii().is_empty())
    }
    let count = |text| {
        let mut count: HashMap<&[u8], usize> = HashMap::new();
        for line in split(text) {
            *count.entry(line).or_default() += 1;
        }
        count
    };
    let (b, o, t) = (count(base), count(ours), count(theirs));
    let wanted = |line: &[u8]| {
        let of = |m: &HashMap<&[u8], usize>| m.get(line).copied().unwrap_or(0);
        let (b, o, t) = (of(&b), of(&o), of(&t));
        if o == b {
            t
        } else if t == b {
            o
        } else if o > b && t > b {
            o.max(t)
        } else {
            o.min(t)
        }
    };
    let mut written: HashMap<&[u8], usize> = HashMap::new();
    let mut out = Vec::new();
    // Ours first, then what only they added: the later line for an id wins.
    for line in split(ours).chain(split(theirs)) {
        let n = written.entry(line).or_default();
        if *n < wanted(line) {
            *n += 1;
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

/// The tree as `Files`, so that erasing and the pages work on it as on a device.
struct InTree<'a>(&'a mut Tree);

const REPO: &str = "learner_repo/";

impl Files for InTree<'_> {
    fn read(&self, path: &str) -> Result<Option<String>> {
        let found = path.strip_prefix(REPO).and_then(|p| self.0.get(p));
        Ok(found.map(|bytes| String::from_utf8_lossy(bytes).into_owned()))
    }

    fn write(&mut self, path: &str, text: &str) -> Result<()> {
        let Some(path) = path.strip_prefix(REPO) else {
            return refused(format!("not a synced file: {path}"));
        };
        self.0.insert(path.to_string(), text.into());
        Ok(())
    }

    fn append(&mut self, path: &str, more: &str) -> Result<()> {
        let text = self.read(path)?.unwrap_or_default();
        self.write(path, &(text + more))
    }

    fn remove(&mut self, path: &str) -> Result<()> {
        // `local/` is not in the tree, so there is nothing of it to remove.
        if let Some(path) = path.strip_prefix(REPO) {
            self.0.remove(path);
        }
        Ok(())
    }

    fn list(&self, folder: &str) -> Result<Vec<String>> {
        let prefix = format!("{folder}/");
        let all = self.0.keys().map(|path| format!("{REPO}{path}"));
        Ok(all.filter(|path| path.starts_with(&prefix)).collect())
    }
}

/// `papers/<id>/paper.json`.
fn is_record(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    matches!(parts.as_slice(), ["papers", _, "paper.json"])
}

/// Whether a paper's record differs only in what is noted down without the learner changing
/// the paper: the reading position, the time, the numbers of the marks, and what is filled
/// in from the file. A record that can't be read counts as changed.
fn only_noted(was: &[u8], now: &[u8]) -> bool {
    let read = |bytes| serde_json::from_slice::<Map<String, Value>>(bytes).ok();
    let (Some(mut was), Some(mut now)) = (read(was), read(now)) else {
        return false;
    };
    // Filled in where there was nothing. A different value later is a change.
    for key in ["sha256", "bytes", "sections"] {
        let empty = match was.get(key) {
            None | Some(Value::Null) => true,
            Some(Value::Array(all)) => all.is_empty(),
            Some(value) => value.as_u64() == Some(0),
        };
        if empty {
            was.remove(key);
            now.remove(key);
        }
    }
    let status = |record: &Map<String, Value>| {
        let status = record.get("reading_progress")?.get("status")?;
        status.as_str().map(str::to_string)
    };
    // Opening a paper for the first time marks it as being read.
    let opened = matches!(status(&was).as_deref(), None | Some("queued"))
        && status(&now).as_deref() == Some("reading");
    for record in [&mut was, &mut now] {
        for key in ["updated_at", "mark_numbers", "pages"] {
            record.remove(key);
        }
        if let Some(Value::Object(progress)) = record.get_mut("reading_progress") {
            progress.remove("current_page");
            progress.remove("total_pages");
            if opened {
                progress.remove("status");
            }
            if progress.is_empty() {
                record.remove("reading_progress");
            }
        }
    }
    was == now
}

/// A page or note both sides changed. `None` when both are copies from before an erasure.
fn text(
    erased: &mut Tree,
    page: Option<&str>,
    base: &str,
    ours: &str,
    theirs: &str,
) -> Result<Option<String>> {
    let merged = match page {
        Some(id) => pages::merge_current(&InTree(erased), id, base, ours, theirs)?,
        None => Some(pages::merge(base, ours, theirs)),
    };
    // After an interrupted sync ours already has theirs, and merging again would only add
    // marks.
    let words = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| !l.trim().is_empty() && !l.contains("both kept"))
            .map(str::to_string)
            .collect()
    };
    Ok(merged.map(|merged| {
        if words(&merged) == words(ours) {
            ours.to_string()
        } else {
            merged
        }
    }))
}

/// Records are the union of both sides, erasures last over everything; `base` tells what one
/// side alone changed. Nothing that either side changed is dropped: it is in the tree or in
/// `set_aside`. The exception is a paper removed on one side and only noted on, as by
/// reading it, on the other: it stays removed.
pub fn merge(base: &Tree, ours: &Tree, theirs: &Tree, resolve: &mut Resolve) -> Result<Merged> {
    let mut merged = Merged::default();
    // First, because the pages are judged by it. It is never removed.
    let record = lines(
        &[],
        ours.get(ERASED).map_or(&[], Vec::as_slice),
        theirs.get(ERASED).map_or(&[], Vec::as_slice),
    );
    let mut erased = Tree::new();
    if !record.is_empty() {
        erased.insert(ERASED.to_string(), record.clone());
        merged.tree.insert(ERASED.to_string(), record);
    }

    let paths: BTreeSet<&String> = ours.keys().chain(theirs.keys()).collect();
    for path in paths {
        if path == ERASED {
            continue;
        }
        let (b, o, t) = (base.get(path), ours.get(path), theirs.get(path));
        let chosen = if o == t || t == b {
            o.cloned()
        } else if o == b {
            t.cloned()
        } else {
            match (o, t) {
                // Changed on one side and removed on the other: the change stays, unless
                // it is only what an app noted down about a paper.
                (None, Some(kept)) | (Some(kept), None) => {
                    let noted = is_record(path) && b.is_some_and(|b| only_noted(b, kept));
                    (!noted).then(|| kept.clone())
                }
                (None, None) => None,
                (Some(o), Some(t)) => {
                    let was = b.map_or(&[][..], Vec::as_slice);
                    match kind(path) {
                        _ if path == INDEX => Some(o.clone()),
                        Kind::Lines => Some(lines(was, o, t)),
                        Kind::Page(id) => {
                            both(&mut merged, &mut erased, path, Some(&id), was, o, t)?
                        }
                        Kind::Note => both(&mut merged, &mut erased, path, None, was, o, t)?,
                        Kind::Opaque => {
                            merged.tree.insert(marked(path, t), t.clone());
                            Some(o.clone())
                        }
                        Kind::Host => {
                            let conflict = Conflict {
                                path,
                                base,
                                ours,
                                theirs,
                            };
                            Some(resolve(&conflict).unwrap_or_else(|| {
                                merged.set_aside.push((path.clone(), t.clone()));
                                o.clone()
                            }))
                        }
                    }
                }
            }
        };
        if let Some(content) = chosen {
            merged.tree.insert(path.clone(), content);
        }
    }

    let mut files = InTree(&mut merged.tree);
    erase::sweep(&mut files)?;
    // The list of topics is made from the pages, so it follows them.
    if files.0.contains_key(INDEX) {
        pages::write_index(&mut files)?;
    }
    Ok(merged)
}

fn both(
    merged: &mut Merged,
    erased: &mut Tree,
    path: &str,
    page: Option<&str>,
    base: &[u8],
    ours: &[u8],
    theirs: &[u8],
) -> Result<Option<Vec<u8>>> {
    let utf8 = |bytes| std::str::from_utf8(bytes).ok();
    let (Some(base), Some(our), Some(their)) = (utf8(base), utf8(ours), utf8(theirs)) else {
        // Not text after all, so treat it as a picture.
        merged.tree.insert(marked(path, theirs), theirs.to_vec());
        return Ok(Some(ours.to_vec()));
    };
    let result = text(erased, page, base, our, their)?;
    let marks = |text: &str| text.matches("both kept").count();
    if result
        .as_ref()
        .is_some_and(|r| marks(r) > marks(our).max(marks(their)))
    {
        merged.both_kept.push(path.to_string());
    }
    Ok(result.map(String::into_bytes))
}
