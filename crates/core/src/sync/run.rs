//! One sync of a device with a place.

use super::merge::{Resolve, marked, merge};
use super::{Changes, Remote, Tree, synced};
use crate::Files;
use crate::error::{Error, Result};

const REPO: &str = "learner_repo";
/// What the place held when this device last agreed with it, file by file.
const BASE: &str = "local/sync/base";
const PLACE: &str = "local/sync/place";
/// The other side's version of files only the host could merge, and did not.
const CONFLICTS: &str = "local/sync/conflicts";
const ATTEMPTS: usize = 5;

/// [`Files`] that also holds handwriting and pictures. `write_bytes` replaces a file
/// completely or not at all, as `write` does, and `list` gives no links.
pub trait Store: Files {
    fn read_bytes(&self, path: &str) -> Result<Option<Vec<u8>>>;
    fn write_bytes(&mut self, path: &str, bytes: &[u8]) -> Result<()>;
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// The learner may keep their conversations with the teacher on the device.
    pub conversations: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            conversations: true,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Files of this device that changed, as paths inside `learner_repo/`.
    pub changed: Vec<String>,
    /// Whether anything was sent.
    pub published: bool,
    /// Pages and notes where both texts of some passage were kept.
    pub both_kept: Vec<String>,
    /// Copies in `local/` of the other side's files that were not merged.
    pub set_aside: Vec<String>,
}

impl Options {
    fn takes(&self, path: &str) -> bool {
        synced(path) && (self.conversations || !path.starts_with("conversations/"))
    }

    fn read(&self, store: &dyn Store, folder: &str) -> Result<Tree> {
        let mut tree = Tree::new();
        for path in store.list(folder)? {
            let inside = path.strip_prefix(folder).and_then(|p| p.strip_prefix('/'));
            if let Some(inside) = inside.filter(|p| self.takes(p))
                && let Some(bytes) = store.read_bytes(&path)?
            {
                tree.insert(inside.to_string(), bytes);
            }
        }
        Ok(tree)
    }
}

fn set(store: &mut dyn Store, path: &str, content: Option<&Vec<u8>>) -> Result<()> {
    match content {
        Some(bytes) if store.read_bytes(path)?.as_ref() == Some(bytes) => Ok(()),
        Some(bytes) => store.write_bytes(path, bytes),
        None => store.remove(path),
    }
}

/// Brings the device and the place to the same files.
///
/// Each file of the device is written before the record of what the place held, and both
/// before sending, so a sync cut off anywhere is finished by the next one. A file the host
/// changes meanwhile is left as it is and merged on the next attempt.
pub fn sync(
    store: &mut dyn Store,
    remote: &mut dyn Remote,
    resolve: &mut Resolve,
    options: Options,
) -> Result<Report> {
    let place = remote.place();
    if store.read(PLACE)?.as_deref() != Some(place.as_str()) {
        for path in store.list(BASE)? {
            store.remove(&path)?;
        }
        store.write(PLACE, &place)?;
    }

    let mut report = Report::default();
    for _ in 0..ATTEMPTS {
        let snapshot = remote.fetch()?;
        let mut theirs = snapshot.files;
        theirs.retain(|path, _| options.takes(path));
        let ours = options.read(store, REPO)?;
        let mut base = options.read(store, BASE)?;
        // A side that holds nothing is new, or lost: it never deletes the other's files.
        if ours.is_empty() || theirs.is_empty() {
            base.clear();
        }
        let merged = merge(&base, &ours, &theirs, resolve)?;

        for (path, content) in &merged.set_aside {
            let copy = format!("{CONFLICTS}/{}", marked(path, content));
            set(store, &copy, Some(content))?;
            add(&mut report.set_aside, &copy);
        }

        let mut changed_meanwhile = false;
        let paths = ours.keys().chain(merged.tree.keys()).chain(base.keys());
        let paths = paths.chain(theirs.keys());
        for path in paths.collect::<std::collections::BTreeSet<_>>() {
            let new = merged.tree.get(path);
            if new != ours.get(path) {
                let local = format!("{REPO}/{path}");
                if store.read_bytes(&local)?.as_ref() != ours.get(path) {
                    changed_meanwhile = true;
                    continue;
                }
                set(store, &local, new)?;
                add(&mut report.changed, path);
                if path.starts_with("knowledge/") {
                    store.remove("local/beliefs.json")?;
                }
            }
            set(store, &format!("{BASE}/{path}"), theirs.get(path))?;
        }
        for path in &merged.both_kept {
            add(&mut report.both_kept, path);
        }
        if changed_meanwhile {
            continue;
        }

        let mut changes: Changes = merged
            .tree
            .iter()
            .filter(|(path, content)| theirs.get(*path) != Some(content))
            .map(|(path, content)| (path.clone(), Some(content.clone())))
            .collect();
        let gone = theirs.keys().filter(|p| !merged.tree.contains_key(*p));
        changes.extend(gone.map(|path| (path.clone(), None)));
        if changes.is_empty() {
            return Ok(report);
        }
        if remote.publish(&snapshot.version, &changes)? {
            for (path, content) in &changes {
                set(store, &format!("{BASE}/{path}"), content.as_ref())?;
            }
            report.published = true;
            return Ok(report);
        }
    }
    Err(Error::Remote(
        "the files kept changing; will try again later".to_string(),
    ))
}

fn add(list: &mut Vec<String>, item: &str) {
    if !list.iter().any(|i| i == item) {
        list.push(item.to_string());
    }
}
