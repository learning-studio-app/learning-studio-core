//! Devices syncing through a real repository on a local server.

mod common;

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{TOKEN, folder, server};
use learning_studio_core::sync::{Changes, Options, Remote, Report, Snapshot, Store, Tree, sync};
use learning_studio_core::{Error, Files, Result};
use learning_studio_remote_git::GitRemote;

struct Disk {
    root: PathBuf,
}

fn io(error: std::io::Error) -> Error {
    Error::Files(error.to_string())
}

fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_type().unwrap().is_dir() {
            walk(&entry.path(), found);
        } else {
            found.push(entry.path());
        }
    }
}

impl Files for Disk {
    fn read(&self, path: &str) -> Result<Option<String>> {
        let bytes = self.read_bytes(path)?;
        Ok(bytes.map(|b| String::from_utf8_lossy(&b).into_owned()))
    }

    fn write(&mut self, path: &str, text: &str) -> Result<()> {
        self.write_bytes(path, text.as_bytes())
    }

    fn append(&mut self, path: &str, lines: &str) -> Result<()> {
        let text = self.read(path)?.unwrap_or_default() + lines;
        self.write(path, &text)
    }

    fn remove(&mut self, path: &str) -> Result<()> {
        match std::fs::remove_file(self.root.join(path)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(e)),
            _ => Ok(()),
        }
    }

    fn list(&self, folder: &str) -> Result<Vec<String>> {
        let mut found = Vec::new();
        walk(&self.root.join(folder), &mut found);
        let mut paths: Vec<String> = found
            .iter()
            .map(|p| p.strip_prefix(&self.root).unwrap().to_str().unwrap().into())
            .collect();
        paths.sort();
        Ok(paths)
    }
}

impl Store for Disk {
    fn read_bytes(&self, path: &str) -> Result<Option<Vec<u8>>> {
        match std::fs::read(self.root.join(path)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io(e)),
        }
    }

    fn write_bytes(&mut self, path: &str, bytes: &[u8]) -> Result<()> {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).map_err(io)?;
        std::fs::write(path, bytes).map_err(io)
    }
}

fn device() -> Disk {
    Disk {
        root: folder("learner"),
    }
}

fn remote(device: &Disk, url: &str, token: &'static str) -> GitRemote {
    let cache = device.root.join("local/sync/git");
    GitRemote::open(url, &cache, Box::new(move || Some(token.to_string()))).unwrap()
}

fn run(device: &mut Disk, url: &str) -> Report {
    try_run(device, url, TOKEN).unwrap()
}

fn try_run(device: &mut Disk, url: &str, token: &'static str) -> Result<Report> {
    let mut remote = remote(device, url, token);
    sync(device, &mut remote, &mut |_| None, Options::default())
}

impl Disk {
    fn put(&mut self, path: &str, text: &str) {
        self.write(&format!("learner_repo/{path}"), text).unwrap();
    }

    fn repo(&self) -> Tree {
        let paths = self.list("learner_repo").unwrap().into_iter();
        paths
            .filter(|p| !p.starts_with("learner_repo/.git"))
            .map(|p| {
                let bytes = self.read_bytes(&p).unwrap().unwrap();
                (p.trim_start_matches("learner_repo/").to_string(), bytes)
            })
            .collect()
    }
}

const EVENTS: &str = "knowledge/events/2027-01.jsonl";
const PAGE: &str = "knowledge/wiki/topics/math.md";

fn event(id: &str) -> String {
    format!("{{\"eventId\":\"{id}\",\"at\":\"2027-01-05T10:00:00Z\",\"noteTaken\":{{}}}}\n")
}

fn page(one: &str, two: &str) -> String {
    format!("---\nid: math\n---\n\n## One\n\n{one}\n\n## Two\n\n{two}\n")
}

fn shared(url: &str) -> (Disk, Disk) {
    let (mut a, mut b) = (device(), device());
    a.put(PAGE, &page("alpha", "beta"));
    a.put(EVENTS, &event("e0"));
    run(&mut a, url);
    run(&mut b, url);
    assert_eq!(a.repo(), b.repo());
    (a, b)
}

fn diverge(a: &mut Disk, b: &mut Disk) {
    a.put(PAGE, &page("from A", "beta"));
    b.put(PAGE, &page("alpha", "from B"));
    a.put(EVENTS, &(event("e0") + &event("e1")));
    b.put(EVENTS, &(event("e0") + &event("e2")));
    b.put("notes/2027/n/a.ink", "strokes");
}

fn has_everything(device: &Disk) {
    let repo = device.repo();
    let text = |p: &str| String::from_utf8(repo[p].clone()).unwrap();
    for id in ["e0", "e1", "e2"] {
        assert!(text(EVENTS).contains(id));
    }
    assert!(text(PAGE).contains("from A") && text(PAGE).contains("from B"));
    assert_eq!(text("notes/2027/n/a.ink"), "strokes");
}

#[test]
fn two_devices_converge_in_either_order() {
    for a_first in [true, false] {
        let (url, _) = server();
        let (mut a, mut b) = shared(&url);
        diverge(&mut a, &mut b);
        let (first, second) = if a_first {
            (&mut a, &mut b)
        } else {
            (&mut b, &mut a)
        };
        run(first, &url);
        run(second, &url);
        run(first, &url);
        assert_eq!(a.repo(), b.repo());
        has_everything(&a);
        assert_eq!(run(&mut a, &url), Report::default());
    }
}

/// Lets another device sync between our fetch and our publish.
struct Overtaken<'a> {
    remote: GitRemote,
    other: Option<(&'a mut Disk, &'a str)>,
}

impl Remote for Overtaken<'_> {
    fn place(&self) -> String {
        self.remote.place()
    }

    fn fetch(&mut self) -> Result<Snapshot> {
        self.remote.fetch()
    }

    fn publish(&mut self, version: &str, changes: &Changes) -> Result<bool> {
        if let Some((other, url)) = self.other.take() {
            run(other, url);
            assert!(!self.remote.publish(version, changes)?);
            return Ok(false);
        }
        self.remote.publish(version, changes)
    }
}

#[test]
fn a_race_is_merged_not_overwritten() {
    let (url, _) = server();
    let (mut a, mut b) = shared(&url);
    diverge(&mut a, &mut b);
    let mut overtaken = Overtaken {
        remote: remote(&a, &url, TOKEN),
        other: Some((&mut b, &url)),
    };
    sync(&mut a, &mut overtaken, &mut |_| None, Options::default()).unwrap();
    drop(overtaken);
    run(&mut b, &url);
    assert_eq!(a.repo(), b.repo());
    has_everything(&a);
}

#[test]
fn a_wrong_token_or_no_network_changes_nothing() {
    let (url, _) = server();
    let (mut a, mut b) = shared(&url);
    diverge(&mut a, &mut b);
    run(&mut b, &url);
    let before = a.repo();

    let refused = try_run(&mut a, &url, "wrong-token").unwrap_err();
    assert!(matches!(&refused, Error::Remote(why) if why.contains("refused the token")));
    assert!(!refused.to_string().contains("wrong-token"));

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let nowhere = format!("http://{}/learner.git", closed.local_addr().unwrap());
    drop(closed);
    assert!(matches!(
        try_run(&mut a, &nowhere, TOKEN),
        Err(Error::Remote(_))
    ));
    assert_eq!(a.repo(), before);

    run(&mut a, &url);
    has_everything(&a);
}

#[test]
fn the_token_is_in_no_file_of_the_device() {
    let (url, _) = server();
    let (a, _) = shared(&url);
    let mut files = Vec::new();
    walk(&a.root, &mut files);
    for file in files {
        let bytes = std::fs::read(&file).unwrap();
        let found = bytes.windows(TOKEN.len()).any(|w| w == TOKEN.as_bytes());
        assert!(!found, "{}", file.display());
    }
}

#[test]
fn locks_left_by_a_dead_process_do_not_stop_it() {
    let (url, _) = server();
    let (mut a, _) = shared(&url);
    let cache = a.root.join("local/sync/git");
    let refs = cache.join("repository/refs");
    for lock in ["remotes/origin/main.lock", "heads/outgoing.lock"] {
        std::fs::create_dir_all(refs.join(lock).parent().unwrap()).unwrap();
        std::fs::write(refs.join(lock), "").unwrap();
    }
    a.put(EVENTS, &(event("e0") + &event("e1")));
    assert!(run(&mut a, &url).published);

    // A running sync is not disturbed.
    let running = remote(&a, &url, TOKEN);
    let second = GitRemote::open(&url, &cache, Box::new(|| None));
    assert!(matches!(second, Err(Error::Refused(_))));
    drop(running);

    // A half-made cache is made again.
    std::fs::remove_file(cache.join("repository/HEAD")).unwrap();
    a.put(EVENTS, &(event("e0") + &event("e1") + &event("e2")));
    assert!(run(&mut a, &url).published);
}

fn git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(folder)
        .args(["-c", "user.name=p", "-c", "user.email=p@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let why = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {args:?}: {why}");
    text
}

/// The plugin's repository: plain Git, with an ignore file and courses as submodules.
#[test]
fn a_repository_written_with_plain_git_keeps_working() {
    let (url, bare) = server();
    let plugin = folder("plugin");
    git(&plugin, &["init", "-q", "-b", "main"]);
    std::fs::write(plugin.join(".gitignore"), "*.tmp\n").unwrap();
    std::fs::create_dir_all(plugin.join("state/s")).unwrap();
    std::fs::write(plugin.join("state/s/learner_state.json"), "{}").unwrap();
    git(&plugin, &["add", "-A"]);
    let course = "160000,1111111111111111111111111111111111111111,courses/s";
    git(&plugin, &["update-index", "--add", "--cacheinfo", course]);
    git(&plugin, &["commit", "-qm", "Learning Studio: start"]);
    git(&plugin, &["push", "-q", bare.to_str().unwrap(), "main"]);

    let mut a = device();
    run(&mut a, &url);
    assert_eq!(
        a.repo().keys().collect::<Vec<_>>(),
        ["state/s/learner_state.json"]
    );
    a.put(EVENTS, &event("e1"));
    assert!(run(&mut a, &url).published);

    git(
        &plugin,
        &["pull", "-q", "--ff-only", bare.to_str().unwrap(), "main"],
    );
    let listed = git(&plugin, &["ls-files", "-s"]);
    assert!(listed.contains("160000 1111111111111111111111111111111111111111"));
    assert!(listed.contains(".gitignore"));
    assert!(listed.contains("100644") && listed.contains(EVENTS));
    assert_eq!(
        git(&plugin, &["log", "-1", "--format=%s"]).trim(),
        "Learning Studio: sync"
    );

    // And what the plugin adds next arrives.
    std::fs::write(plugin.join("state/s/learner_state.json"), "{\"version\":2}").unwrap();
    git(&plugin, &["commit", "-qam", "Learning Studio: checkpoint"]);
    git(&plugin, &["push", "-q", bare.to_str().unwrap(), "main"]);
    assert_eq!(run(&mut a, &url).changed, ["state/s/learner_state.json"]);
}
