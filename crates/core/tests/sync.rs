//! Two devices and a place, all in memory.

use std::cell::Cell;
use std::collections::BTreeMap;

use learning_studio_core::sync::{
    Changes, Conflict, Options, Remote, Report, Snapshot, Store, Tree, file_path, sync, synced,
    synced_file,
};
use learning_studio_core::{Error, Files, Result, erase};

#[derive(Default, Clone)]
struct Device {
    files: BTreeMap<String, Vec<u8>>,
    /// Writes left before the device "dies".
    writes: Cell<Option<usize>>,
}

impl Device {
    fn alive(&self) -> Result<()> {
        match self.writes.get() {
            Some(0) => Err(Error::Files("cut off".into())),
            left => {
                self.writes.set(left.map(|n| n - 1));
                Ok(())
            }
        }
    }

    fn put(&mut self, path: &str, text: &str) {
        self.files
            .insert(format!("learner_repo/{path}"), text.into());
    }

    fn get(&self, path: &str) -> String {
        let bytes = self.files.get(&format!("learner_repo/{path}"));
        String::from_utf8(bytes.cloned().unwrap_or_default()).unwrap()
    }

    fn repo(&self) -> Tree {
        self.files
            .iter()
            .filter_map(|(p, c)| Some((p.strip_prefix("learner_repo/")?.to_string(), c.clone())))
            .collect()
    }
}

impl Files for Device {
    fn read(&self, path: &str) -> Result<Option<String>> {
        Ok(self
            .files
            .get(path)
            .map(|b| String::from_utf8_lossy(b).into_owned()))
    }

    fn write(&mut self, path: &str, text: &str) -> Result<()> {
        self.write_bytes(path, text.as_bytes())
    }

    fn append(&mut self, path: &str, lines: &str) -> Result<()> {
        self.alive()?;
        self.files
            .entry(path.to_string())
            .or_default()
            .extend_from_slice(lines.as_bytes());
        Ok(())
    }

    fn remove(&mut self, path: &str) -> Result<()> {
        self.alive()?;
        self.files.remove(path);
        Ok(())
    }

    fn list(&self, folder: &str) -> Result<Vec<String>> {
        let prefix = format!("{folder}/");
        let below = self.files.keys().filter(|p| p.starts_with(&prefix));
        Ok(below.cloned().collect())
    }
}

impl Store for Device {
    fn read_bytes(&self, path: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.files.get(path).cloned())
    }

    fn write_bytes(&mut self, path: &str, bytes: &[u8]) -> Result<()> {
        self.alive()?;
        self.files.insert(path.to_string(), bytes.to_vec());
        Ok(())
    }
}

#[derive(Default)]
struct Place {
    files: Tree,
    version: u32,
    /// Another device's publish that lands just before ours.
    meanwhile: Option<(String, String)>,
}

impl Remote for Place {
    fn place(&self) -> String {
        "memory".into()
    }

    fn fetch(&mut self) -> Result<Snapshot> {
        Ok(Snapshot {
            version: self.version.to_string(),
            files: self.files.clone(),
        })
    }

    fn publish(&mut self, version: &str, changes: &Changes) -> Result<bool> {
        if let Some((path, text)) = self.meanwhile.take() {
            self.files.insert(path, text.into());
            self.version += 1;
        }
        if version != self.version.to_string() {
            return Ok(false);
        }
        for (path, content) in changes {
            match content {
                Some(content) => self.files.insert(path.clone(), content.clone()),
                None => self.files.remove(path),
            };
        }
        self.version += 1;
        Ok(true)
    }
}

fn run(device: &mut Device, place: &mut Place) -> Report {
    sync(device, place, &mut |_| None, Options::default()).unwrap()
}

const PAGE: &str = "knowledge/wiki/topics/math.md";
const EVENTS: &str = "knowledge/events/2027-01.jsonl";
const TOPICS: &str = "knowledge/topics.jsonl";
const STATE: &str = "state/s/learner_state.json";

fn event(id: &str, topic: &str) -> String {
    format!(
        "{{\"eventId\":\"{id}\",\"at\":\"2027-01-05T10:00:00Z\",\"topicIds\":[\"{topic}\"],\"noteTaken\":{{}}}}\n"
    )
}

/// A page, an event and a topic that both devices have.
fn shared() -> (Device, Device, Place) {
    let (mut a, mut place) = (Device::default(), Place::default());
    a.put(
        PAGE,
        "---\nid: math\n---\n\n# Math\n\n## One\n\nalpha\n\n## Two\n\nbeta\n",
    );
    a.put(EVENTS, &event("e0", "math"));
    a.put(TOPICS, "{\"topicId\":\"math\",\"name\":\"Math\"}\n");
    a.put(STATE, "{\"version\":1}");
    run(&mut a, &mut place);
    let mut b = Device::default();
    run(&mut b, &mut place);
    assert_eq!(a.repo(), b.repo());
    (a, b, place)
}

fn edit(device: &mut Device, path: &str, from: &str, to: &str) {
    let text = device.get(path);
    assert!(text.contains(from));
    device.put(path, &text.replace(from, to));
}

fn append(device: &mut Device, path: &str, line: &str) {
    let text = device.get(path) + line;
    device.put(path, &text);
}

/// Each device does its own things while apart.
fn diverge(a: &mut Device, b: &mut Device) {
    edit(a, PAGE, "alpha", "alpha from A");
    edit(b, PAGE, "beta", "beta from B");
    append(a, EVENTS, &event("e1", "math"));
    append(b, EVENTS, &event("e2", "math"));
    append(a, TOPICS, "{\"topicId\":\"math\",\"name\":\"Maths\"}\n");
    append(b, TOPICS, "{\"topicId\":\"code\",\"name\":\"Code\"}\n");
    b.put("notes/2027/2027-01-05-x/a.ink", "strokes");
    b.put("conversations/s/l.jsonl", "{}\n");
}

#[test]
fn two_devices_end_with_the_same_files_whatever_the_order() {
    for a_first in [true, false] {
        let (mut a, mut b, mut place) = shared();
        diverge(&mut a, &mut b);
        let (first, second) = if a_first {
            (&mut a, &mut b)
        } else {
            (&mut b, &mut a)
        };
        run(first, &mut place);
        run(second, &mut place);
        run(first, &mut place);
        assert_eq!(a.repo(), b.repo());
        assert_eq!(a.repo(), place.files);
        for (path, want) in [
            (PAGE, "alpha from A"),
            (PAGE, "beta from B"),
            (EVENTS, "\"e1\""),
            (EVENTS, "\"e2\""),
            (TOPICS, "Maths"),
            (TOPICS, "Code"),
        ] {
            assert!(a.get(path).contains(want), "{want}: {}", a.get(path));
        }
        assert!(!a.get(PAGE).contains("both kept"));
        let quiet = run(&mut a, &mut place);
        assert_eq!(quiet, Report::default());
    }
}

#[test]
fn a_sync_cut_off_anywhere_is_finished_by_the_next() {
    let (mut a, mut b, mut place) = shared();
    diverge(&mut a, &mut b);
    // The same paragraph on both, to show a repeat adds no second mark.
    edit(&mut a, PAGE, "beta", "beta from A");
    run(&mut a, &mut place);
    let (mut clean, mut clean_place) = (b.clone(), Place::default());
    clean_place.files.clone_from(&place.files);
    run(&mut clean, &mut clean_place);

    for writes in 0.. {
        let mut device = b.clone();
        let mut there = Place {
            files: place.files.clone(),
            ..Place::default()
        };
        device.writes.set(Some(writes));
        let done = sync(&mut device, &mut there, &mut |_| None, Options::default()).is_ok();
        device.writes.set(None);
        run(&mut device, &mut there);
        assert_eq!(device.repo(), clean.repo(), "cut after {writes} writes");
        assert_eq!(there.files, clean_place.files, "cut after {writes} writes");
        if done {
            break;
        }
    }
}

#[test]
fn the_same_paragraph_keeps_both_and_says_so_once() {
    let (mut a, mut b, mut place) = shared();
    edit(&mut a, PAGE, "alpha", "from A");
    edit(&mut b, PAGE, "alpha", "from B");
    run(&mut a, &mut place);
    assert_eq!(run(&mut b, &mut place).both_kept, [PAGE]);
    assert!(run(&mut a, &mut place).both_kept.is_empty());
    assert!(a.get(PAGE).contains("from A") && a.get(PAGE).contains("from B"));
    assert_eq!(a.repo(), b.repo());
}

#[test]
fn progress_is_the_hosts_to_merge_and_theirs_is_never_lost() {
    let (mut a, mut b, mut place) = shared();
    let journal = "state/s/gap_journal.jsonl";
    a.put(STATE, "{\"version\":2,\"by\":\"a\"}");
    b.put(STATE, "{\"version\":2,\"by\":\"b\"}");
    a.put(journal, "a\n");
    b.put(journal, "b\n");
    run(&mut a, &mut place);

    let mut unresolved = b.clone();
    let mut there = Place {
        files: place.files.clone(),
        ..Place::default()
    };
    let report = run(&mut unresolved, &mut there);
    assert_eq!(unresolved.get(STATE), "{\"version\":2,\"by\":\"b\"}");
    assert_eq!(report.set_aside.len(), 2);
    let copies: Vec<_> = report
        .set_aside
        .iter()
        .map(|p| unresolved.read(p).unwrap().unwrap())
        .collect();
    assert!(copies.contains(&"a\n".to_string()));
    assert!(copies.contains(&"{\"version\":2,\"by\":\"a\"}".to_string()));
    assert!(there.files.keys().all(|p| !p.contains("conflicts")));

    let mut replay = |conflict: &Conflict| {
        let both = [conflict.theirs, conflict.ours].map(|tree| tree[journal].clone());
        Some(match conflict.path {
            STATE => b"{\"version\":3}".to_vec(),
            _ => both.concat(),
        })
    };
    let report = sync(&mut b, &mut place, &mut replay, Options::default()).unwrap();
    assert!(report.set_aside.is_empty());
    assert_eq!(b.get(journal), "a\nb\n");
    run(&mut a, &mut place);
    assert_eq!(a.repo(), b.repo());
}

#[test]
fn erasing_wins_over_an_older_copy() {
    let (mut a, mut b, mut place) = shared();
    erase::topic(&mut a, "math", 1_830_000_000_000).unwrap();
    edit(&mut b, PAGE, "alpha", "still here");
    append(&mut b, EVENTS, &event("e2", "math"));
    run(&mut a, &mut place);
    run(&mut b, &mut place);
    run(&mut a, &mut place);
    assert_eq!(a.repo(), b.repo());
    assert!(!a.repo().contains_key(PAGE));
    for path in [EVENTS, TOPICS] {
        assert!(!b.get(path).contains("math"), "{}", b.get(path));
    }
}

#[test]
fn pictures_changed_on_both_sides_are_both_kept() {
    let (mut a, mut b, mut place) = shared();
    let ink = "notes/2027/n/a.ink";
    a.put(ink, "mine");
    b.put(ink, "yours");
    run(&mut a, &mut place);
    run(&mut b, &mut place);
    run(&mut a, &mut place);
    assert_eq!(a.repo(), b.repo());
    let inks: Vec<_> = a
        .repo()
        .into_iter()
        .filter(|(p, _)| p.ends_with(".ink"))
        .collect();
    assert_eq!(inks.len(), 2, "{inks:?}");
}

#[test]
fn an_empty_or_different_place_deletes_nothing() {
    let (mut a, _, place) = shared();
    let before = a.repo();
    // The repository was deleted and made again under the same name.
    let mut empty = Place::default();
    run(&mut a, &mut empty);
    assert_eq!(a.repo(), before);
    assert_eq!(empty.files, place.files);
    // And a device that lost its files takes them back.
    let mut lost = a.clone();
    lost.files.retain(|p, _| !p.starts_with("learner_repo/"));
    run(&mut lost, &mut empty);
    assert_eq!(lost.repo(), before);
}

#[test]
fn a_publish_that_lost_the_race_is_merged_again() {
    let (mut a, _, mut place) = shared();
    append(&mut a, EVENTS, &event("e1", "math"));
    place.meanwhile = Some((
        EVENTS.to_string(),
        event("e0", "math") + &event("e2", "math"),
    ));
    assert!(run(&mut a, &mut place).published);
    for id in ["e0", "e1", "e2"] {
        assert!(a.get(EVENTS).contains(id));
    }
    assert_eq!(a.repo(), place.files);
}

#[test]
fn only_known_files_leave_the_device() {
    let (mut a, _, mut place) = shared();
    let secrets = [".env", "notes/.token", "token.txt", "knowledge/key.pem"];
    for path in secrets {
        a.put(path, "secret");
    }
    a.files.insert("local/beliefs.json".into(), "x".into());
    a.put("conversations/s/l.jsonl", "{}\n");
    let options = Options {
        conversations: false,
    };
    sync(&mut a, &mut place, &mut |_| None, options).unwrap();
    assert!(!place.files.keys().any(|p| p.starts_with("conversations")));
    run(&mut a, &mut place);
    assert!(place.files.contains_key("conversations/s/l.jsonl"));
    for path in secrets {
        assert!(!place.files.contains_key(path), "{path}");
    }
    assert!(!place.files.keys().any(|p| p.contains("beliefs")));

    for path in [
        "knowledge/wiki/topics/a.b.md",
        "notes/s.jsonl",
        "state/s/learner_state.json",
        "overlays/s/lessons/SUP-a-00000000.json",
        "papers/p1/code/a.py",
        "propositions/standalone.jsonl",
    ] {
        assert!(synced(path), "{path}");
    }
    for path in [
        "../local/x.md",
        "local/beliefs.json",
        "courses/s/course.json",
        "papers/p1/paper.pdf",
        "state/s/txn.json",
        "notes/a.tmp",
        ".git/config",
    ] {
        assert!(!synced(path), "{path}");
    }
}

#[test]
fn only_pdfs_and_pictures_of_papers_are_kept_by_checksum() {
    assert!(synced_file("local/papers/arxiv-1706.03762.pdf"));
    assert!(synced_file("local/papers/p.heic"));
    for path in [
        "local/beliefs.json",
        "local/papers/p.tmp",
        "local/papers/.p.pdf",
        "local/papers/a/p.pdf",
        "local/sync/files.json",
        "learner_repo/papers/p/paper.pdf",
    ] {
        assert!(!synced_file(path), "{path}");
    }
    let sha = "ab".repeat(32);
    assert_eq!(file_path(&sha, "pdf"), Some(format!("files/ab/{sha}.pdf")));
    for (sha, extension) in [(&sha[1..], "pdf"), (&sha, "exe"), ("../x", "pdf")] {
        assert_eq!(file_path(sha, extension), None);
    }
    // The text sync never carries them.
    assert!(!synced(&file_path(&sha, "pdf").unwrap()));
}

const PAPER: &str = "papers/p1/paper.json";

const RECORD: &str = r#"{"paper_id":"p1","title":"Attention","sections":[],"updated_at":"2027-01-01T10:00:00Z","reading_progress":{"status":"queued","current_page":1,"total_pages":null,"completed_sections":[]}}"#;

/// One device removes a paper both have while the other writes `now` over its record. Says
/// what each device then holds, which must be the same, whichever synced first.
fn removed_against(record: &str, now: &str) -> Option<String> {
    let mut results = Vec::new();
    for remover_first in [true, false] {
        let (mut a, mut b, mut place) = shared();
        a.put(PAPER, record);
        run(&mut a, &mut place);
        run(&mut b, &mut place);
        a.files.remove(&format!("learner_repo/{PAPER}"));
        b.put(PAPER, now);
        let (first, second) = if remover_first {
            (&mut a, &mut b)
        } else {
            (&mut b, &mut a)
        };
        run(first, &mut place);
        run(second, &mut place);
        run(first, &mut place);
        assert_eq!(a.repo(), b.repo());
        assert_eq!(a.repo(), place.files);
        results.push(a.repo().contains_key(PAPER).then(|| a.get(PAPER)));
    }
    assert_eq!(results[0], results[1]);
    results.remove(0)
}

#[test]
fn a_paper_stays_removed_when_the_other_device_only_read_it() {
    // Opened, read to page 7, marks numbered, and the file's facts filled in.
    let read = r#"{"paper_id":"p1","title":"Attention","pages":15,"sha256":"ab","bytes":10,"sections":[{"section_id":"sec-1","title":"Intro","page":1}],"mark_numbers":{"h1":1},"updated_at":"2027-01-02T09:00:00Z","reading_progress":{"status":"reading","current_page":7,"total_pages":15,"completed_sections":[]}}"#;
    assert_eq!(removed_against(RECORD, read), None);
}

#[test]
fn a_real_change_to_a_paper_still_beats_removing_it() {
    for (from, to) in [
        (r#""title":"Attention""#, r#""title":"Attention, again""#),
        (r#""status":"queued""#, r#""status":"studied""#),
        (
            r#""completed_sections":[]"#,
            r#""completed_sections":["sec-1"]"#,
        ),
        (r#""sections":[]"#, r#""sections":[],"pins":[{"id":"h1"}]"#),
    ] {
        let now = RECORD.replace(from, to);
        assert_ne!(now, RECORD);
        assert_eq!(removed_against(RECORD, &now), Some(now));
    }
    // Another file under the same record is not a fact being filled in.
    let before = RECORD.replace(r#""sections":[]"#, r#""sha256":"ab""#);
    let after = before.replace(r#""sha256":"ab""#, r#""sha256":"cd""#);
    assert_eq!(removed_against(&before, &after), Some(after));
    // Nor is a record that can't be read taken as unchanged.
    assert_eq!(removed_against(RECORD, "{"), Some("{".to_string()));
}
