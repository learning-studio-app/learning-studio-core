//! The transport on its own.

mod common;

use std::net::TcpListener;
use std::path::Path;

use common::{TOKEN, folder, server};
use git2::{FetchOptions, PushOptions, Repository, Signature};
use learning_studio_remote_git::{address, callbacks};

fn device() -> Repository {
    Repository::init(folder("device")).unwrap()
}

fn commit(repo: &Repository, path: &str, content: &[u8]) -> git2::Oid {
    std::fs::write(repo.workdir().unwrap().join(path), content).unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new(path)).unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let who = Signature::now("Learning Studio", "studio@example.invalid").unwrap();
    let parent = repo.head().ok().map(|h| h.peel_to_commit().unwrap());
    let parents: Vec<_> = parent.iter().collect();
    repo.commit(
        Some("HEAD"),
        &who,
        &who,
        "Learning Studio: save",
        &tree,
        &parents,
    )
    .unwrap()
}

fn push(repo: &Repository, url: &str, token: &str) -> Result<(), git2::Error> {
    let mut remote = repo.remote_anonymous(&address(url)?)?;
    let mut refused = None;
    let mut callbacks = callbacks(|| Some(token.to_owned()));
    callbacks.push_update_reference(|_, status| {
        refused = status.map(str::to_owned);
        Ok(())
    });
    let head = repo.head()?.name()?.to_owned();
    let mut options = PushOptions::new();
    options.remote_callbacks(callbacks);
    remote.push(&[format!("{head}:refs/heads/main")], Some(&mut options))?;
    drop(options);
    match refused {
        Some(why) => Err(git2::Error::from_str(&why)),
        None => Ok(()),
    }
}

fn fetch(repo: &Repository, url: &str, token: &str) -> Result<git2::Oid, git2::Error> {
    let mut remote = repo.remote_anonymous(&address(url)?)?;
    let mut options = FetchOptions::new();
    options.remote_callbacks(callbacks(|| Some(token.to_owned())));
    remote.fetch(
        &["+refs/heads/main:refs/remotes/origin/main"],
        Some(&mut options),
        None,
    )?;
    repo.refname_to_id("refs/remotes/origin/main")
}

#[test]
fn pushes_and_fetches_with_the_token() {
    let (url, _) = server();
    let first = device();
    // Large and hard to compress, so the request and the answer span many reads.
    let noise: Vec<u8> = (0..600_000u64)
        .map(|i| (i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33) as u8)
        .collect();
    let one = commit(&first, "ink.bin", &noise);
    push(&first, &url, TOKEN).unwrap();

    let second = device();
    assert_eq!(fetch(&second, &url, TOKEN).unwrap(), one);

    let two = commit(&first, "page.md", b"more\n");
    push(&first, &url, TOKEN).unwrap();
    assert_eq!(fetch(&second, &url, TOKEN).unwrap(), two);

    // A push that is not a descendant of the server's branch changes nothing.
    let stale = device();
    commit(&stale, "other.md", b"other\n");
    assert!(push(&stale, &url, TOKEN).is_err());
    assert_eq!(fetch(&second, &url, TOKEN).unwrap(), two);
}

#[test]
fn says_why_it_failed_and_never_says_the_token() {
    let (url, _) = server();
    let base = url.trim_end_matches("/learner.git").to_owned();
    let repo = device();
    commit(&repo, "a.md", b"a\n");

    let wrong = push(&repo, &format!("{base}/learner.git"), "wrong-token").unwrap_err();
    assert!(wrong.message().contains("refused the token"), "{wrong}");
    assert!(!wrong.message().contains("wrong-token"));

    let moved = fetch(&repo, &format!("{base}/moved/learner.git"), TOKEN).unwrap_err();
    assert!(moved.message().contains("redirected"), "{moved}");

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/learner.git", closed.local_addr().unwrap());
    drop(closed);
    let offline = fetch(&repo, &url, TOKEN).unwrap_err();
    assert!(offline.message().contains("cannot reach"), "{offline}");
}

#[test]
fn only_safe_addresses() {
    assert!(address("https://github.com/a/b.git").is_ok());
    for url in [
        "http://github.com/a/b.git",
        "https://user:pass@github.com/a/b.git",
        "https://github.com/a/b.git?x=1",
        "https://github.com/a/b.git#x",
        "ssh://github.com/a/b.git",
        "git@github.com:a/b.git",
        "/home/a/b.git",
    ] {
        assert!(address(url).is_err(), "{url}");
    }
}
