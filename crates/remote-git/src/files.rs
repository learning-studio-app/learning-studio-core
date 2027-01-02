//! PDFs and pictures, on the branch `files`, each named by its SHA-256 and so written once.
//!
//! They never pass through [`Tree`](learning_studio_core::sync::Tree). libgit2 takes one in
//! from the disk in pieces, and holds one at a time while it sends or unpacks it. The device
//! keeps a shallow copy of the branch: what was deleted earlier is not downloaded.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use git2::{
    FetchOptions, Index, IndexEntry, IndexTime, Oid, Repository, Signature, TreeWalkMode,
    TreeWalkResult,
};
use learning_studio_core::sync::{MAX_FILE, file_path};
use learning_studio_core::{Error, Result};

use crate::remote::{GitRemote, SPOOL, cache, disk, failed, push};
use crate::transport::{address, callbacks};

const MAIN: &str = "refs/heads/main";
const BRANCH: &str = "refs/heads/files";
const SEEN: &str = "refs/remotes/origin/files";
const ATTEMPTS: usize = 5;

/// One push carries about this much at most.
pub const BATCH: u64 = 100_000_000;

/// A file of the device to keep.
#[derive(Debug, Clone)]
pub struct Upload {
    /// Of the file's content: the caller has just made sure.
    pub sha256: String,
    /// `pdf`, `jpg` and so on.
    pub extension: String,
    pub path: PathBuf,
}

/// A file to bring to the device.
#[derive(Debug, Clone)]
pub struct Download {
    pub sha256: String,
    /// Written here. The caller checks the checksum before using it.
    pub to: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilesStatus {
    /// Of those asked about, the ones the place holds.
    pub have: Vec<String>,
    /// The others, with the size given for each.
    pub missing: Vec<(String, u64)>,
    /// Bytes of all the files the place holds now.
    pub stored: u64,
}

/// Told the bytes moved so far in this call. False stops it at the next safe point.
pub type Progress<'a> = &'a mut dyn FnMut(u64) -> bool;

struct Stored {
    path: String,
    id: Oid,
}

/// The branch as it was last fetched.
struct Tip {
    head: Option<Oid>,
    files: BTreeMap<String, Stored>,
    /// Whether anything was ever synced to the repository.
    started: bool,
}

impl GitRemote {
    fn files_cache(&self) -> Result<Repository> {
        let repo = cache(&self.folder.join("files"))?;
        // PDFs and pictures are compressed already: looking for differences between them
        // costs memory and finds none.
        repo.config()
            .and_then(|mut c| c.set_str("pack.bigFileThreshold", "1m"))
            .map_err(failed)?;
        Ok(repo)
    }

    fn tip(&mut self, repo: &Repository, progress: Progress) -> Result<Tip> {
        let address = address(&self.url).map_err(failed)?;
        let mut remote = repo.remote_anonymous(&address).map_err(failed)?;
        let mut stopped = false;
        let mut callbacks = callbacks(&mut self.token);
        callbacks.transfer_progress(|p| {
            stopped = !progress(p.received_bytes() as u64);
            !stopped
        });
        let mut options = FetchOptions::new();
        options.remote_callbacks(callbacks);
        options.depth(1);
        let fetched = remote.fetch(&[format!("+{BRANCH}:{SEEN}")], Some(&mut options), None);
        drop(options);
        if stopped {
            return Err(Error::Remote("stopped".to_string()));
        }
        fetched.map_err(failed)?;
        let refs = remote.list().map_err(failed)?;
        let at = |name| refs.iter().find(|r| r.name() == name).map(|r| r.oid());
        let head = at(BRANCH);
        let mut files = BTreeMap::new();
        if let Some(head) = head {
            let tree = repo.find_commit(head).and_then(|c| c.tree());
            tree.map_err(failed)?
                .walk(TreeWalkMode::PreOrder, |folder, entry| {
                    let Ok(name) = entry.name() else {
                        return TreeWalkResult::Ok;
                    };
                    let path = format!("{folder}{name}");
                    let stem = name.split_once('.');
                    // Only files named as ours are: others are left alone.
                    if let Some((sha, extension)) = stem
                        && file_path(sha, extension).as_deref() == Some(&path)
                    {
                        let id = entry.id();
                        files.insert(sha.to_string(), Stored { path, id });
                    }
                    TreeWalkResult::Ok
                })
                .map_err(failed)?;
        }
        Ok(Tip {
            head,
            files,
            started: at(MAIN).is_some(),
        })
    }

    /// Which of `wanted` (checksum and size) the place holds. Brings the branch up to
    /// date, which downloads every file added since the last time.
    pub fn files_status(
        &mut self,
        wanted: &[(String, u64)],
        progress: Progress,
    ) -> Result<FilesStatus> {
        let repo = self.files_cache()?;
        let tip = self.tip(&repo, progress)?;
        let mut status = FilesStatus::default();
        for (sha, bytes) in wanted {
            if tip.files.contains_key(sha) {
                status.have.push(sha.clone());
            } else {
                status.missing.push((sha.clone(), *bytes));
            }
        }
        let odb = repo.odb().map_err(failed)?;
        for file in tip.files.values() {
            status.stored += odb.read_header(file.id).map_err(failed)?.0 as u64;
        }
        Ok(status)
    }

    /// Sends the files the place does not hold, [`BATCH`] at a time, and returns the
    /// checksums it now holds of those given. Each batch stays once sent, so a later call
    /// goes on from there.
    pub fn push_files(&mut self, files: &[Upload], progress: Progress) -> Result<Vec<String>> {
        let mut sized = Vec::new();
        for file in files {
            let Some(name) = file_path(&file.sha256, &file.extension) else {
                return Err(Error::Refused("not a file that is kept".to_string()));
            };
            let bytes = fs::metadata(&file.path).map_err(disk)?.len();
            if bytes > MAX_FILE {
                return Err(Error::Refused("the file is too large to keep".to_string()));
            }
            sized.push((file, name, bytes));
        }
        let repo = self.files_cache()?;
        let (mut sent, mut lost) = (0, 0);
        loop {
            let tip = self.tip(&repo, &mut |_| progress(sent))?;
            // The branch would become the repository's default one.
            if !tip.started {
                return Err(Error::Remote("nothing has been synced yet".to_string()));
            }
            let mut batch: Vec<(&Upload, &String)> = Vec::new();
            let mut size = 0;
            for (file, name, bytes) in &sized {
                let there = tip.files.contains_key(&file.sha256)
                    || batch.iter().any(|(f, _)| f.sha256 == file.sha256);
                if !there && (batch.is_empty() || size + bytes <= BATCH) {
                    batch.push((file, name));
                    size += bytes;
                }
            }
            let held = |batch: &[(&Upload, &String)]| -> Vec<String> {
                let there = |sha: &String| {
                    tip.files.contains_key(sha) || batch.iter().any(|(f, _)| f.sha256 == *sha)
                };
                let shas = sized.iter().map(|(f, _, _)| &f.sha256);
                shas.filter(|sha| there(sha)).cloned().collect()
            };
            if batch.is_empty() || !progress(sent) {
                return Ok(held(&[]));
            }
            let commit = commit(&repo, tip.head, |index| {
                for (file, name) in &batch {
                    let id = repo.blob_path(&file.path)?;
                    index.add(&entry(name, id))?;
                }
                Ok(())
            })
            .map_err(failed)?;
            let spool = self.folder.join(SPOOL);
            let taken = push(
                &repo,
                &self.url,
                &mut self.token,
                spool,
                commit,
                BRANCH,
                // The body holds a little more than the files; the total is theirs.
                |bytes| {
                    progress(sent + bytes.min(size));
                },
            )
            .map_err(failed)?;
            if taken {
                sent += size;
                if !progress(sent) {
                    return Ok(held(&batch));
                }
            } else {
                lost += 1;
                if lost == ATTEMPTS {
                    return Err(Error::Remote("the files kept changing".to_string()));
                }
            }
        }
    }

    /// Writes those of `wanted` that the place holds, one at a time, and returns their
    /// checksums.
    pub fn fetch_files(&mut self, wanted: &[Download], progress: Progress) -> Result<Vec<String>> {
        let repo = self.files_cache()?;
        let mut moved = 0;
        let tip = self.tip(&repo, &mut |bytes| {
            moved = bytes;
            progress(bytes)
        })?;
        let mut written = Vec::new();
        for download in wanted {
            let Some(file) = tip.files.get(&download.sha256) else {
                continue;
            };
            if !progress(moved) {
                break;
            }
            let blob = repo.find_blob(file.id).map_err(failed)?;
            write(&download.to, blob.content()).map_err(disk)?;
            written.push(download.sha256.clone());
        }
        Ok(written)
    }

    /// Takes files off the branch. Its history still has them.
    pub fn drop_files(&mut self, sha256s: &[String]) -> Result<()> {
        let repo = self.files_cache()?;
        for _ in 0..ATTEMPTS {
            let tip = self.tip(&repo, &mut |_| true)?;
            let gone: Vec<&Stored> = sha256s.iter().filter_map(|s| tip.files.get(s)).collect();
            if gone.is_empty() {
                return Ok(());
            }
            let commit = commit(&repo, tip.head, |index| {
                gone.iter()
                    .try_for_each(|file| index.remove_path(Path::new(&file.path)))
            })
            .map_err(failed)?;
            let spool = self.folder.join(SPOOL);
            let token = &mut self.token;
            if push(&repo, &self.url, token, spool, commit, BRANCH, |_| {}).map_err(failed)? {
                return Ok(());
            }
        }
        Err(Error::Remote("the files kept changing".to_string()))
    }
}

fn entry(path: &str, id: Oid) -> IndexEntry {
    IndexEntry {
        ctime: IndexTime::new(0, 0),
        mtime: IndexTime::new(0, 0),
        dev: 0,
        ino: 0,
        mode: 0o100_644,
        uid: 0,
        gid: 0,
        file_size: 0,
        id,
        flags: 0,
        flags_extended: 0,
        path: path.as_bytes().to_vec(),
    }
}

fn commit(
    repo: &Repository,
    parent: Option<Oid>,
    change: impl FnOnce(&mut Index) -> std::result::Result<(), git2::Error>,
) -> std::result::Result<Oid, git2::Error> {
    let parent = parent.map(|id| repo.find_commit(id)).transpose()?;
    let mut index = Index::new()?;
    if let Some(parent) = &parent {
        index.read_tree(&parent.tree()?)?;
    }
    change(&mut index)?;
    let tree = repo.find_tree(index.write_tree_to(repo)?)?;
    let who = Signature::now("Learning Studio", "studio@example.invalid")?;
    let parents: Vec<_> = parent.iter().collect();
    repo.commit(None, &who, &who, "Learning Studio: files", &tree, &parents)
}

fn write(to: &Path, content: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = File::create(to)?;
    file.write_all(content)?;
    file.sync_all()
}
