//! The `files` branch against a real repository on a local server.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{TOKEN, folder, server};
use learning_studio_core::Error;
use learning_studio_core::sync::{Changes, MAX_FILE, Remote};
use learning_studio_remote_git::{Download, GitRemote, Upload};

fn open(device: &Path, url: &str) -> GitRemote {
    let token = Box::new(|| Some(TOKEN.to_string()));
    GitRemote::open(url, &device.join("git"), token).unwrap()
}

/// A server whose repository has had its first text sync.
fn synced_server() -> (String, PathBuf) {
    let (url, bare) = server();
    let mut remote = open(&folder("first"), &url);
    let changes = Changes::from([("knowledge/topics.jsonl".to_string(), Some(b"{}\n".to_vec()))]);
    assert!(remote.publish("", &changes).unwrap());
    (url, bare)
}

/// A file of `size` bytes that doesn't compress, and a name for its content. The remote
/// trusts the name; the app is what checks it.
fn file(device: &Path, seed: u64, size: u64) -> Upload {
    let mut x = seed.wrapping_mul(0x2545_F491_4F6C_DD1D) | 1;
    let bytes: Vec<u8> = (0..size.div_ceil(8))
        .flat_map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x.to_le_bytes()
        })
        .take(size as usize)
        .collect();
    let path = device.join(format!("{seed}.pdf"));
    std::fs::write(&path, bytes).unwrap();
    Upload {
        sha256: format!("{seed:064x}"),
        extension: "pdf".to_string(),
        path,
    }
}

fn git(bare: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("--git-dir")
        .arg(bare)
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn on_branch(bare: &Path) -> Vec<String> {
    let listed = git(bare, &["ls-tree", "-r", "--name-only", "files"]);
    listed.lines().map(str::to_string).collect()
}

fn fetch(device: &Path, url: &str, uploads: &[&Upload]) -> Vec<String> {
    let wanted: Vec<Download> = uploads
        .iter()
        .map(|u| Download {
            sha256: u.sha256.clone(),
            to: device.join("in").join(&u.sha256),
        })
        .collect();
    let written = open(device, url)
        .fetch_files(&wanted, &mut |_| true)
        .unwrap();
    for upload in uploads.iter().filter(|u| written.contains(&u.sha256)) {
        let there = std::fs::read(device.join("in").join(&upload.sha256)).unwrap();
        assert!(there == std::fs::read(&upload.path).unwrap());
    }
    written
}

fn push(device: &Path, url: &str, files: &[Upload]) -> Vec<String> {
    open(device, url).push_files(files, &mut |_| true).unwrap()
}

#[test]
fn files_go_and_come_once_each_and_a_deleted_one_stays_in_history() {
    let (url, bare) = synced_server();
    let (a, b) = (folder("a"), folder("b"));
    let same = file(&a, 1, 3_000_000);
    let of_a = file(&a, 2, 1000);
    let of_b = file(&b, 3, 1000);

    // Nothing there yet.
    assert!(fetch(&b, &url, &[&of_a]).is_empty());

    assert_eq!(push(&a, &url, &[same.clone(), of_a.clone()]).len(), 2);
    assert_eq!(push(&b, &url, &[same.clone(), of_b.clone()]).len(), 2);
    assert_eq!(on_branch(&bare).len(), 3);
    assert!(on_branch(&bare).contains(&format!("files/00/{}.pdf", same.sha256)));

    let wanted = vec![(of_a.sha256.clone(), 1000), ("f".repeat(64), 7)];
    let status = open(&b, &url).files_status(&wanted, &mut |_| true).unwrap();
    assert_eq!(status.have, std::slice::from_ref(&of_a.sha256));
    assert_eq!(status.missing, [("f".repeat(64), 7)]);
    assert_eq!(status.stored, 3_002_000);

    assert_eq!(
        fetch(&a, &url, &[&of_b]),
        std::slice::from_ref(&of_b.sha256)
    );
    assert_eq!(fetch(&b, &url, &[&of_a, &same]).len(), 2);

    open(&a, &url)
        .drop_files(std::slice::from_ref(&of_a.sha256))
        .unwrap();
    assert_eq!(on_branch(&bare).len(), 2);
    assert!(fetch(&folder("c"), &url, &[&of_a]).is_empty());
    let old = format!("files~1:files/00/{}.pdf", of_a.sha256);
    assert_eq!(git(&bare, &["cat-file", "-s", &old]).trim(), "1000");
    // The text branch never holds a file.
    let main = git(&bare, &["log", "--name-only", "--format=", "main"]);
    assert!(!main.contains("files/"), "{main}");
}

#[test]
fn an_interrupted_push_goes_on_where_it_stopped() {
    let (url, bare) = synced_server();
    let a = folder("a");
    // Three batches: two files, two files, one.
    let files: Vec<Upload> = (1..=5).map(|n| file(&a, n, 45_000_000)).collect();

    let mut remote = open(&a, &url);
    let sent = remote.push_files(&files, &mut |sent| sent == 0).unwrap();
    assert_eq!(sent.len(), 2);
    assert_eq!(on_branch(&bare).len(), 2);
    drop(remote);

    assert_eq!(push(&a, &url, &files).len(), 5);
    assert_eq!(on_branch(&bare).len(), 5);
    assert_eq!(git(&bare, &["rev-list", "--count", "files"]).trim(), "3");
    // The body of a push is on disk while it runs, and gone after.
    assert_eq!(std::fs::read_dir(a.join("git/spool")).unwrap().count(), 0);
    // Nearly half a gigabyte of test files.
    std::fs::remove_dir_all(a).unwrap();
    std::fs::remove_dir_all(bare).unwrap();
}

#[test]
fn a_push_that_lost_the_race_is_made_again() {
    let (url, bare) = synced_server();
    let (a, b) = (folder("a"), folder("b"));
    let of_a = file(&a, 1, 1000);
    let of_b = file(&b, 2, 1000);
    push(&a, &url, &[file(&a, 3, 10)]);

    let mut calls = 0;
    let mut remote = open(&a, &url);
    let sent = remote
        .push_files(std::slice::from_ref(&of_a), &mut |_| {
            calls += 1;
            // After a looked at the branch and before it sends.
            if calls == 2 {
                push(&b, &url, std::slice::from_ref(&of_b));
            }
            true
        })
        .unwrap();
    assert_eq!(sent, std::slice::from_ref(&of_a.sha256));
    assert_eq!(on_branch(&bare).len(), 3);
}

#[test]
fn large_files_and_unsynced_repositories_are_refused() {
    let (url, _) = server();
    let a = folder("a");
    let small = file(&a, 1, 10);
    let early = open(&a, &url).push_files(std::slice::from_ref(&small), &mut |_| true);
    assert!(matches!(early, Err(Error::Remote(why)) if why.contains("synced")));

    let large = file(&a, 2, MAX_FILE + 1);
    let refused = open(&a, &url).push_files(&[large], &mut |_| true);
    assert!(matches!(refused, Err(Error::Refused(_))));
    let odd = Upload {
        sha256: "../x".to_string(),
        ..small
    };
    let refused = open(&a, &url).push_files(&[odd], &mut |_| true);
    assert!(matches!(refused, Err(Error::Refused(_))));
}

/// In a process of its own, so that the peak is this work's alone.
#[cfg(target_os = "linux")]
#[test]
fn the_largest_file_is_synced_within_the_memory_ceiling() {
    const CEILING_KB: u64 = 150 * 1024;
    let status = |key: &str| -> u64 {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let line = status.lines().find_map(|l| l.strip_prefix(key)).unwrap();
        line.trim_end_matches("kB").trim().parse().unwrap()
    };
    if let (Ok(step), Ok(url)) = (std::env::var("STEP"), std::env::var("URL")) {
        let device = PathBuf::from(std::env::var("DEVICE").unwrap());
        let idle = status("VmRSS:");
        let mut remote = open(&device, &url);
        if step == "push" {
            let upload = Upload {
                sha256: "a".repeat(64),
                extension: "pdf".to_string(),
                path: device.join("1.pdf"),
            };
            remote.push_files(&[upload], &mut |_| true).unwrap();
        } else {
            let download = Download {
                sha256: "a".repeat(64),
                to: device.join("1.pdf"),
            };
            assert_eq!(
                remote
                    .fetch_files(&[download], &mut |_| true)
                    .unwrap()
                    .len(),
                1
            );
        }
        let over = status("VmHWM:") - idle;
        println!("{step}: peak {} MB over idle", over / 1024);
        assert!(over < CEILING_KB, "{step}: {over} kB");
        return;
    }
    let (url, _) = synced_server();
    let (a, b) = (folder("a"), folder("b"));
    file(&a, 1, MAX_FILE);
    for (step, device) in [("push", &a), ("fetch", &b)] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["the_largest_file", "--nocapture"])
            .env("STEP", step)
            .env("URL", &url)
            .env("DEVICE", device)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&output.stdout);
        println!("{said}");
        assert!(output.status.success(), "{said}");
    }
    assert!(std::fs::read(a.join("1.pdf")).unwrap() == std::fs::read(b.join("1.pdf")).unwrap());
    std::fs::remove_dir_all(a).unwrap();
    std::fs::remove_dir_all(b).unwrap();
}

#[test]
fn an_upload_reports_what_has_gone_out_not_what_is_packed() {
    let (url, _bare) = synced_server();
    let a = folder("progress");
    let size = 3_000_000;
    let upload = file(&a, 7, size);
    let mut told = Vec::new();
    let sent = open(&a, &url)
        .push_files(std::slice::from_ref(&upload), &mut |n| {
            told.push(n);
            true
        })
        .unwrap();
    assert_eq!(sent, std::slice::from_ref(&upload.sha256));
    assert!(told.is_sorted(), "{told:?}");
    assert_eq!(told.last(), Some(&size));
    // Many small steps on the way, the first of them near the start.
    let between: Vec<u64> = told
        .iter()
        .copied()
        .filter(|n| *n > 0 && *n < size)
        .collect();
    assert!(between.len() > 5, "{told:?}");
    assert!(between[0] < size / 4, "{told:?}");
}
