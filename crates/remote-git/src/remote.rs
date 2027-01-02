//! The device keeps a bare copy in a folder of its own, which may be deleted at any time.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Once;

use git2::{
    ErrorCode, FetchOptions, Index, IndexEntry, IndexTime, Oid, PushOptions, Repository, Signature,
    TreeWalkMode, TreeWalkResult,
};
use learning_studio_core::sync::{Changes, Remote, Snapshot, Tree, synced};
use learning_studio_core::{Error, Result};

use crate::transport::{address, callbacks, spooled};

const BRANCH: &str = "refs/heads/main";
const SEEN: &str = "refs/remotes/origin/main";
const FILE: i32 = 0o100_644;
/// Where the transport keeps the body of a push.
pub(crate) const SPOOL: &str = "spool";

/// Asked before each request; the host reads it from the device's secure store.
pub type Token = Box<dyn FnMut() -> Option<String>>;

pub struct GitRemote {
    pub(crate) url: String,
    repo: Repository,
    pub(crate) token: Token,
    pub(crate) folder: PathBuf,
    /// Held while this remote lives: one sync at a time uses the folder. The system
    /// releases it when a process dies.
    lock: File,
}

impl Drop for GitRemote {
    fn drop(&mut self) {
        // By name, not by closing: a process being started holds a copy of the file.
        let _ = self.lock.unlock();
    }
}

pub(crate) fn failed(error: git2::Error) -> Error {
    Error::Remote(error.message().to_string())
}

pub(crate) fn disk(error: std::io::Error) -> Error {
    Error::Files(format!("cannot use the sync folder: {error}"))
}

/// Removes the lock files libgit2 leaves when a process dies while writing.
fn unlock(folder: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            unlock(&entry.path())?;
        } else if entry.path().extension().is_some_and(|e| e == "lock") {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// Opens the bare copy in `folder`, making it again when it is missing or cut off: all of
/// it is in the remote.
pub(crate) fn cache(folder: &Path) -> Result<Repository> {
    if folder.exists() {
        unlock(folder).map_err(disk)?;
    }
    if let Ok(repo) = Repository::open_bare(folder) {
        return Ok(repo);
    }
    if folder.exists() {
        fs::remove_dir_all(folder).map_err(disk)?;
    }
    Repository::init_bare(folder).map_err(failed)
}

/// libgit2 maps whole packs into memory unless told otherwise, and packs of files are
/// large.
fn bound_memory() -> std::result::Result<(), git2::Error> {
    static ONCE: Once = Once::new();
    let mut result = Ok(());
    ONCE.call_once(|| {
        // SAFETY: these set global options of libgit2; `Once` runs this one time, before
        // any repository of ours is open.
        result = unsafe {
            git2::opts::set_mwindow_size(1024 * 1024)
                .and_then(|()| git2::opts::set_mwindow_mapped_limit(16 * 1024 * 1024))
        };
    });
    result
}

/// Pushes `commit` to `branch`. False when the branch moved, so that it was not taken.
pub(crate) fn push(
    repo: &Repository,
    url: &str,
    token: &mut Token,
    spool: PathBuf,
    commit: Oid,
    branch: &str,
    mut sent: impl FnMut(usize),
) -> std::result::Result<bool, git2::Error> {
    // libgit2 pushes references, not bare commits.
    const OUTGOING: &str = "refs/heads/outgoing";
    repo.reference(OUTGOING, commit, true, "")?;
    let mut remote = repo.remote_anonymous(&address(url)?)?;
    let mut rejected = None;
    let mut callbacks = callbacks(token);
    callbacks.push_update_reference(|_, why| {
        rejected = why.map(str::to_string);
        Ok(())
    });
    callbacks.push_transfer_progress(|_, _, bytes| sent(bytes));
    let mut options = PushOptions::new();
    options.remote_callbacks(callbacks);
    let refspec = format!("{OUTGOING}:{branch}");
    let pushed = spooled(spool, || remote.push(&[refspec], Some(&mut options)));
    drop(options);
    match (pushed, rejected) {
        (Ok(()), None) => Ok(true),
        (Err(error), _) if error.code() == ErrorCode::NotFastForward => Ok(false),
        (Err(error), _) => Err(error),
        (Ok(()), Some(why)) => Err(git2::Error::from_str(&why)),
    }
}

impl GitRemote {
    /// `url` is the repository's https address and `folder` a place under `local/`.
    /// Refused while another sync uses the folder.
    pub fn open(url: &str, folder: &Path, token: Token) -> Result<GitRemote> {
        address(url).map_err(failed)?;
        fs::create_dir_all(folder).map_err(disk)?;
        let lock = File::create(folder.join("in-use")).map_err(disk)?;
        if lock.try_lock().is_err() {
            return Err(Error::Refused("a sync is already running".to_string()));
        }
        bound_memory().map_err(failed)?;
        // Bodies of a push that was cut off.
        match fs::remove_dir_all(folder.join(SPOOL)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(disk(e)),
            _ => {}
        }
        let repo = cache(&folder.join("repository"))?;
        Ok(GitRemote {
            url: url.to_string(),
            repo,
            token,
            folder: folder.to_path_buf(),
            lock,
        })
    }

    /// Where `main` is there, having fetched what it holds. `None` for an empty repository.
    fn head(&mut self) -> std::result::Result<Option<Oid>, git2::Error> {
        let mut remote = self.repo.remote_anonymous(&address(&self.url)?)?;
        let mut options = FetchOptions::new();
        options.remote_callbacks(callbacks(&mut self.token));
        remote.fetch(&[format!("+{BRANCH}:{SEEN}")], Some(&mut options), None)?;
        let refs = remote.list()?;
        Ok(refs.iter().find(|r| r.name() == BRANCH).map(|r| r.oid()))
    }

    fn files(&self, head: Oid) -> Result<Tree> {
        let tree = self.repo.find_commit(head).map_err(failed)?.tree();
        let mut found = Vec::new();
        let mut odd = None;
        tree.map_err(failed)?
            .walk(TreeWalkMode::PreOrder, |folder, entry| {
                let path = entry.name().map(|name| format!("{folder}{name}"));
                if let Ok(path) = path.as_ref()
                    && synced(path)
                {
                    match entry.filemode() {
                        0o100_644 | 0o100_755 => found.push((path.clone(), entry.id())),
                        0o040_000 => {}
                        _ => odd = Some(path.clone()),
                    }
                }
                TreeWalkResult::Ok
            })
            .map_err(failed)?;
        // Read as missing, it would be replaced.
        if let Some(path) = odd {
            return Err(Error::Remote(format!("{path} is not an ordinary file")));
        }
        let blob = |(path, id)| {
            let blob = self.repo.find_blob(id).map_err(failed)?;
            Ok((path, blob.content().to_vec()))
        };
        found.into_iter().map(blob).collect()
    }

    /// A commit of the changes on top of `parent`, leaving every other entry as it is.
    fn commit(
        &self,
        parent: Option<Oid>,
        changes: &Changes,
    ) -> std::result::Result<Oid, git2::Error> {
        let parent = parent.map(|id| self.repo.find_commit(id)).transpose()?;
        let mut index = Index::new()?;
        if let Some(parent) = &parent {
            index.read_tree(&parent.tree()?)?;
        }
        for (path, content) in changes {
            let Some(content) = content else {
                index.remove_path(Path::new(path))?;
                continue;
            };
            index.add(&IndexEntry {
                ctime: IndexTime::new(0, 0),
                mtime: IndexTime::new(0, 0),
                dev: 0,
                ino: 0,
                mode: FILE as u32,
                uid: 0,
                gid: 0,
                file_size: 0,
                id: self.repo.blob(content)?,
                flags: 0,
                flags_extended: 0,
                path: path.clone().into_bytes(),
            })?;
        }
        let tree = self.repo.find_tree(index.write_tree_to(&self.repo)?)?;
        let who = Signature::now("Learning Studio", "studio@example.invalid")?;
        let parents: Vec<_> = parent.iter().collect();
        // No learner text in messages: the plugin's rule.
        self.repo
            .commit(None, &who, &who, "Learning Studio: sync", &tree, &parents)
    }
}

impl Remote for GitRemote {
    fn place(&self) -> String {
        self.url.trim_end_matches('/').to_string()
    }

    fn fetch(&mut self) -> Result<Snapshot> {
        let Some(head) = self.head().map_err(failed)? else {
            return Ok(Snapshot::default());
        };
        Ok(Snapshot {
            version: head.to_string(),
            files: self.files(head)?,
        })
    }

    fn publish(&mut self, version: &str, changes: &Changes) -> Result<bool> {
        if let Some(path) = changes.keys().find(|path| !synced(path)) {
            return Err(Error::Refused(format!("{path} is not a synced file")));
        }
        let parent = match version {
            "" => None,
            id => Some(Oid::from_str(id).map_err(failed)?),
        };
        let commit = self.commit(parent, changes).map_err(failed)?;
        let spool = self.folder.join(SPOOL);
        match push(
            &self.repo,
            &self.url,
            &mut self.token,
            spool,
            commit,
            BRANCH,
            |_| {},
        ) {
            Ok(true) => Ok(true),
            Ok(false) => Ok(false),
            // A server may also say no because another push got in first.
            Err(error) => match self.head().map_err(failed)? {
                head if head != parent => Ok(false),
                _ => Err(failed(error)),
            },
        }
    }
}
