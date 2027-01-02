//! Keeping a device and one place the learner owns the same. See "Sync" in `docs/DESIGN.md`.

mod merge;
mod run;

use std::collections::BTreeMap;

pub use merge::{Conflict, Merged, Resolve, merge};
pub use run::{Options, Report, Store, sync};

use crate::Result;
use crate::files::check_path;

/// The synced files, by path inside `learner_repo/`.
pub type Tree = BTreeMap<String, Vec<u8>>;

/// New contents by path; `None` removes the file.
pub type Changes = BTreeMap<String, Option<Vec<u8>>>;

/// What a place held when it was read.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// Names this state, for [`Remote::publish`].
    pub version: String,
    pub files: Tree,
}

/// A place that holds the synced files: a Git repository, a folder, a drive.
pub trait Remote {
    /// Names the place. What was last seen in one place says nothing about another.
    fn place(&self) -> String;

    /// The files there that [`synced`] accepts.
    fn fetch(&mut self) -> Result<Snapshot>;

    /// Applies all the changes, leaving other files alone, if the place is still at
    /// `version`. False, and nothing changed, when it has moved on.
    fn publish(&mut self, version: &str, changes: &Changes) -> Result<bool>;
}

/// The largest PDF or picture that is kept in step, in bytes.
pub const MAX_FILE: u64 = 50_000_000;

const FILE_KINDS: [&str; 6] = ["pdf", "jpg", "jpeg", "png", "heic", "webp"];

/// Whether a path beside `learner_repo/` is a file that is kept in step. It does not go
/// with the text: it is kept by checksum, as [`file_path`] names it. Nothing else in
/// `local/` leaves the device.
pub fn synced_file(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["local", "papers", name] => {
            check_path(path).is_ok()
                && !name.starts_with('.')
                && name
                    .rsplit_once('.')
                    .is_some_and(|(stem, e)| !stem.is_empty() && FILE_KINDS.contains(&e))
        }
        _ => false,
    }
}

/// Where a file with this SHA-256 (64 small hex digits) is kept in a place. `None` when
/// either part is not one that is kept.
pub fn file_path(sha256: &str, extension: &str) -> Option<String> {
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    let named = sha256.len() == 64 && sha256.bytes().all(hex);
    (named && FILE_KINDS.contains(&extension))
        .then(|| format!("files/{}/{sha256}.{extension}", &sha256[..2]))
}

/// Whether a path inside `learner_repo/` may leave the device. Only known kinds of file do.
pub fn synced(path: &str) -> bool {
    if check_path(path).is_err() {
        return false;
    }
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts[parts.len() - 1];
    // Hidden files hold secrets and other tools' state.
    if parts.iter().any(|p| p.starts_with('.')) || name.starts_with("txn") {
        return false;
    }
    let extension = name.rsplit_once('.').map_or("", |(_, e)| e);
    let any = |known: &[&str]| known.iter().any(|k| extension.eq_ignore_ascii_case(k));
    match parts.as_slice() {
        ["knowledge", _, ..] => any(&["md", "jsonl"]),
        ["notes", _, ..] => any(&[
            "md", "jsonl", "ink", "png", "jpg", "jpeg", "gif", "webp", "heic", "svg",
        ]),
        ["state" | "conversations", _, _] => any(&["json", "jsonl"]),
        ["overlays", _, .., _] => any(&["json"]),
        ["propositions", "standalone.jsonl"] => true,
        ["papers", _, "paper.json"] => true,
        ["papers", _, "code", _] => any(&["py", "md", "txt", "json", "jax", "ts", "js"]),
        _ => false,
    }
}
