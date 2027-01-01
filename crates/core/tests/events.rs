use learning_studio_core::files::MemoryFiles;
use learning_studio_core::proto::{Event, Topic, event::What};
use learning_studio_core::{Files, erase, events, pages, topics};

const JAN: i64 = 1_798_761_600_000; // 2027-01-01T00:00:00Z
const DAY: i64 = 86_400_000;
const NOW: i64 = JAN + 9 * DAY;

fn line(id: &str, at: &str, topics: &str) -> String {
    format!(
        r#"{{"eventId":"{id}","at":"{at}","topicIds":{topics},"question":{{"text":"why {id}?"}}}}"#
    )
}

fn event(id: &str, at: &str) -> Event {
    serde_json::from_str(&line(id, at, r#"["rows"]"#)).unwrap()
}

#[test]
fn appends_to_the_month_of_the_event() {
    let mut files = MemoryFiles::default();
    events::append(&mut files, &event("b", "2027-02-01T00:00:00Z")).unwrap();
    events::append(&mut files, &event("a", "2027-01-31T23:59:59Z")).unwrap();
    let paths: Vec<&String> = files.0.keys().collect();
    assert_eq!(
        paths,
        [
            "learner_repo/knowledge/events/2027-01.jsonl",
            "learner_repo/knowledge/events/2027-02.jsonl"
        ]
    );
    let all = events::read(&files, None, None).unwrap();
    assert_eq!(all.items[0].event_id, "a");
    assert_eq!(all.items.len(), 2);
    // `from` is included and `to` is not.
    let february = JAN + 31 * DAY;
    let after = events::read(&files, Some(february), None).unwrap();
    assert_eq!(after.items[0].event_id, "b");
    let before = events::read(&files, None, Some(february)).unwrap();
    assert_eq!(before.items[0].event_id, "a");
}

#[test]
fn refuses_events_without_id_time_or_what() {
    let mut files = MemoryFiles::default();
    let good = event("a", "2027-01-01T00:00:00Z");
    for bad in [
        Event {
            event_id: String::new(),
            ..good.clone()
        },
        Event {
            event_id: "a, b".into(),
            ..good.clone()
        },
        Event {
            at: None,
            ..good.clone()
        },
        Event {
            what: None,
            ..good.clone()
        },
    ] {
        assert!(events::append(&mut files, &bad).is_err(), "{bad:?}");
    }
    assert!(files.0.is_empty());
}

#[test]
fn damaged_lines_are_counted_and_kept() {
    let mut files = MemoryFiles::default();
    let path = "learner_repo/knowledge/events/2027-01.jsonl";
    let damaged = "{\"eventId\":\"half\n<<<<<<< HEAD\n{\"eventId\":\"x\"}";
    files.write(path, damaged).unwrap();
    // The file lost its last newline; the new line must not join it.
    events::append(&mut files, &event("a", "2027-01-01T00:00:00Z")).unwrap();
    let all = events::read(&files, None, None).unwrap();
    assert_eq!((all.items.len(), all.unreadable), (1, 3));
    assert!(files.0[path].starts_with(damaged));
}

#[test]
fn a_merge_is_a_union_and_reading_dedupes() {
    let a = line("a", "2027-01-01T00:00:00Z", r#"["rows","cols"]"#);
    let b = line("b", "2027-01-02T00:00:00Z", r#"["rows"]"#);
    let erased = line("a", "2027-01-01T00:00:00Z", r#"["rows"]"#);
    let ours = format!("{b}\r\n{a}\r\n");
    let theirs = format!("{a}\njunk\n{erased}");
    let merged = events::merge(&ours, &theirs);
    assert_eq!(merged, format!("{b}\r\n{a}\r\njunk\n{erased}\n"));
    assert_eq!(events::merge(&merged, &ours), merged);
    let read = events::parse(&merged);
    assert_eq!(read.items.len(), 2);
    assert_eq!(read.items[0].topic_ids, ["rows"]);
    assert_eq!(
        read.items,
        events::parse(&events::merge(&theirs, &ours)).items
    );
}

fn topic(id: &str, prerequisites: &[&str]) -> Topic {
    Topic {
        topic_id: id.into(),
        name: id.to_uppercase(),
        prerequisites: prerequisites.iter().map(|p| p.to_string()).collect(),
        ..Topic::default()
    }
}

#[test]
fn the_latest_topic_line_wins_and_keeps_newer_fields() {
    let mut files = MemoryFiles::default();
    files
        .write(
            topics::PATH,
            "{\"topicId\":\"rows\",\"name\":\"Old\",\"areaId\":\"la\",\"colour\":\"red\"}\nnoise\n",
        )
        .unwrap();
    topics::put(&mut files, &topic("rows", &[])).unwrap();
    let last = files.0[topics::PATH].lines().last().unwrap().to_string();
    assert!(last.contains(r#""colour":"red""#), "{last}");
    assert!(
        !last.contains("areaId"),
        "a cleared field came back: {last}"
    );
    let read = topics::read(&files).unwrap();
    assert_eq!((read.items[0].name.as_str(), read.unreadable), ("ROWS", 1));

    topics::remove(&mut files, "rows").unwrap();
    assert!(topics::read(&files).unwrap().items.is_empty());
    topics::put(&mut files, &topic("rows", &[])).unwrap();
    assert!(
        !files.0[topics::PATH]
            .lines()
            .last()
            .unwrap()
            .contains("red")
    );
}

#[test]
fn unsafe_ids_are_refused() {
    let mut files = MemoryFiles::default();
    for bad in [
        "", ".", "..", ".a", "a.", "a..b", "a/b", "a\\b", "a b", "c:d", "con", "nul.x", "com1",
        "lpt9.a", "Math.x", "Ü",
    ] {
        assert!(topics::put(&mut files, &topic(bad, &[])).is_err(), "{bad}");
        assert!(pages::path(bad).is_err(), "{bad}");
        assert!(erase::topic(&mut files, bad, NOW).is_err(), "{bad}");
    }
    for good in [
        "matrices-2_ünï",
        "math.chain_rule",
        "a.con",
        "console",
        "com10",
    ] {
        assert!(pages::path(good).is_ok(), "{good}");
    }
    let only_id = Topic {
        topic_id: "rows".into(),
        ..Topic::default()
    };
    assert!(topics::put(&mut files, &only_id).is_err());
}

#[test]
fn erasing_a_topic_removes_it_everywhere() {
    let mut files = MemoryFiles::default();
    let log = "learner_repo/knowledge/events/2027-01.jsonl";
    let shared = line("b", "2027-01-02T00:00:00Z", r#"["secret","rows"]"#);
    let edit = r#"{"eventId":"c","at":"2027-01-02T00:00:00Z","pageEdit":{"pageId":"secret","newText":"private"}}"#;
    let note = r#"{"eventId":"d","at":"2027-01-02T00:00:00Z","topicIds":["secret"],"noteTaken":{"noteId":"n","anchorId":"h1"}}"#;
    let other = line("e", "2027-01-02T00:00:00Z", r#"["rows"]"#);
    let only = line("a", "2027-01-01T00:00:00Z", r#"["secret"]"#);
    files
        .write(
            log,
            &format!("{only}\n{shared}\n{edit}\n{note}\n{other}\nbroken secret\n"),
        )
        .unwrap();
    let anchors = "learner_repo/notes/anchors/lesson-1.jsonl";
    files
        .write(
            anchors,
            "{\"anchorId\":\"h1\",\"quote\":\"q\"}\n{\"anchorId\":\"h2\",\"quote\":\"r\"}\n",
        )
        .unwrap();
    topics::put(&mut files, &topic("secret", &[])).unwrap();
    topics::put(&mut files, &topic("rows", &["secret"])).unwrap();
    pages::create(&mut files, "secret", "Secret", "").unwrap();
    pages::create(&mut files, "rows", "Rows", "").unwrap();
    pages::write_index(&mut files).unwrap();
    let my_note = "learner_repo/notes/2027/2027-01-02-n.md";
    files
        .write(my_note, "---\ntopics: [secret, rows]\n---\nmine\n")
        .unwrap();
    files.write("local/beliefs.json", "{}").unwrap();

    let erased = erase::topic(&mut files, "secret", NOW).unwrap();

    assert_eq!((erased.events_removed, erased.events_edited), (3, 1));
    assert_eq!(erased.unreadable_mentions, 1);
    assert_eq!(erased.anchors_left, ["h1"]);
    assert_eq!(erased.notes_left, [my_note]);
    assert_eq!(
        erased.removed_files,
        ["learner_repo/knowledge/wiki/topics/secret.md"]
    );
    assert!(erased.changed_files.contains(&log.to_string()));
    let left = events::read(&files, None, None).unwrap().items;
    let ids: Vec<&str> = left.iter().map(|e| e.event_id.as_str()).collect();
    assert_eq!(ids, ["b", "e"]);
    assert_eq!(left[0].topic_ids, ["rows"]);
    assert!(matches!(left[0].what, Some(What::Question(_))));
    assert!(files.0[log].contains(&other));
    assert!(files.0[anchors].contains("h1"));
    let topics_left = topics::read(&files).unwrap().items;
    assert_eq!(topics_left.len(), 1);
    assert!(topics_left[0].prerequisites.is_empty());
    assert!(!files.0[topics::PATH].contains("secret"));
    assert!(!files.0["learner_repo/knowledge/wiki/index.md"].contains("secret"));
    assert!(!files.0.contains_key("local/beliefs.json"));

    let again = erase::topic(&mut files, "secret", NOW).unwrap();
    assert_eq!((again.events_removed, again.events_edited), (0, 0));
}

#[test]
fn erasing_keeps_every_highlight_and_drawing_and_only_takes_the_topic_off() {
    let mut files = MemoryFiles::default();
    let path = "learner_repo/notes/anchors/paper.jsonl";
    let anchor = |id: &str, topics: &str| {
        format!(
            "{{\"anchorId\":\"{id}\",\"quote\":\"q\",\"inkFile\":\"{id}.ink\",\"topicIds\":{topics}}}\n"
        )
    };
    let text = [
        anchor("only", r#"["secret"]"#),
        anchor("both", r#"["secret","rows"]"#),
        anchor("moved", r#"["secret"]"#),
        anchor("moved", r#"["rows"]"#),
        anchor("gone", r#"["secret"]"#),
        "{\"anchorId\":\"gone\"}\n".to_string(),
    ];
    files.write(path, &text.concat()).unwrap();
    let before = learning_studio_core::anchors::read(&files, "paper")
        .unwrap()
        .items;

    let erased = erase::topic(&mut files, "secret", NOW).unwrap();

    assert_eq!(erased.anchors_left, ["both", "only"]);
    assert!(!files.0[path].contains("secret"), "{}", files.0[path]);
    assert_eq!(files.0[path].lines().count(), text.len());
    let mut expected = before;
    for a in &mut expected {
        a.topic_ids.retain(|t| t != "secret");
    }
    let left = learning_studio_core::anchors::read(&files, "paper").unwrap();
    assert_eq!(left.items, expected);

    let all = erase::all(&mut files, NOW).unwrap();
    assert_eq!(all.anchors_left, ["both", "moved", "only"]);
    assert_eq!(files.0[path].lines().count(), text.len());
}

#[test]
fn an_offset_beyond_14_hours_is_refused_and_the_month_is_utc() {
    let mut files = MemoryFiles::default();
    let mut late = event("a", "2027-01-31T23:00:00Z");
    for bad in [841, -841, i32::MIN] {
        late.utc_offset_minutes = Some(bad);
        assert!(events::append(&mut files, &late).is_err(), "{bad}");
        assert!(events::append_all(&mut files, std::slice::from_ref(&late)).is_err());
    }
    assert!(files.0.is_empty());
    late.utc_offset_minutes = Some(840);
    events::append(&mut files, &late).unwrap();
    assert!(files.0.contains_key(LOG));
    let read = events::read(&files, None, None).unwrap().items;
    assert_eq!(read[0].utc_offset_minutes, Some(840));
}

/// Counts what is read and written, by path.
#[derive(Default)]
struct Counted {
    files: MemoryFiles,
    reads: std::cell::RefCell<Vec<String>>,
    writes: Vec<String>,
}

impl Files for Counted {
    fn read(&self, path: &str) -> learning_studio_core::Result<Option<String>> {
        self.reads.borrow_mut().push(path.to_string());
        self.files.read(path)
    }
    fn write(&mut self, path: &str, text: &str) -> learning_studio_core::Result<()> {
        self.writes.push(path.to_string());
        self.files.write(path, text)
    }
    fn append(&mut self, path: &str, lines: &str) -> learning_studio_core::Result<()> {
        self.writes.push(path.to_string());
        self.files.append(path, lines)
    }
    fn remove(&mut self, path: &str) -> learning_studio_core::Result<()> {
        self.files.remove(path)
    }
    fn list(&self, folder: &str) -> learning_studio_core::Result<Vec<String>> {
        self.files.list(folder)
    }
}

const LOG: &str = "learner_repo/knowledge/events/2027-01.jsonl";

#[test]
fn a_single_append_does_not_read_the_month() {
    let mut files = Counted::default();
    events::append(&mut files, &event("a", "2027-01-01T00:00:00Z")).unwrap();
    assert!(!files.reads.borrow().iter().any(|p| p == LOG));
}

#[test]
fn appending_many_writes_each_month_once_or_nothing() {
    let mut files = Counted::default();
    let many: Vec<Event> = (0..3000)
        .map(|i| {
            let month = 1 + i % 3;
            event(&format!("e{i:04}"), &format!("2027-0{month}-02T00:00:00Z"))
        })
        .collect();
    let mut bad = many.clone();
    bad.push(Event::default());
    assert!(events::append_all(&mut files, &bad).is_err());
    assert!(files.writes.is_empty());

    events::append_all(&mut files, &many).unwrap();
    assert_eq!(files.writes.len(), 3);
    assert_eq!(files.reads.borrow().iter().filter(|p| *p == LOG).count(), 1);
    assert_eq!(events::read(&files, None, None).unwrap().items.len(), 3000);
    // Converting the same journal again adds nothing.
    events::append_all(&mut files, &many).unwrap();
    assert_eq!(files.writes.len(), 3);
}

/// What the old plugin journal turns into, each time it is converted.
fn journal() -> Vec<Event> {
    let about = |id: &str, topics: &str| {
        serde_json::from_str(&line(id, "2027-01-03T00:00:00Z", topics)).unwrap()
    };
    let edit = r#"{"eventId":"p","at":"2027-01-03T00:00:00Z","pageEdit":{"pageId":"secret","newText":"private words"}}"#;
    vec![
        about("a", r#"["secret"]"#),
        about("b", r#"["secret","rows"]"#),
        serde_json::from_str(edit).unwrap(),
    ]
}

fn ids(files: &dyn Files) -> Vec<String> {
    let found = events::read(files, None, None).unwrap().items;
    found
        .iter()
        .map(|e| format!("{}:{}", e.event_id, e.topic_ids.join("+")))
        .collect()
}

fn topic_ids(files: &dyn Files) -> Vec<String> {
    let found = topics::read(files).unwrap().items;
    found.into_iter().map(|t| t.topic_id).collect()
}

fn load_course(files: &mut MemoryFiles) {
    topics::put(files, &topic("rows", &["secret"])).unwrap();
    topics::put(files, &topic("secret", &[])).unwrap();
}

fn erased_repo() -> MemoryFiles {
    let mut files = MemoryFiles::default();
    load_course(&mut files);
    events::append_all(&mut files, &journal()).unwrap();
    erase::topic(&mut files, "secret", NOW).unwrap();
    files
}

#[test]
fn converting_the_journal_again_brings_nothing_back() {
    let mut files = erased_repo();
    let before = files.clone();
    events::append_all(&mut files, &journal()).unwrap();
    assert_eq!(files, before);
    for old in journal() {
        events::append(&mut files, &old).unwrap();
    }
    assert_eq!(ids(&files), ["b:rows"]);
    assert!(!files.0[LOG].contains("secret"), "{}", files.0[LOG]);
    assert!(!files.0[LOG].contains("private"));
}

#[test]
fn loading_the_course_again_brings_no_topic_back_until_there_is_new_evidence() {
    let mut files = erased_repo();
    load_course(&mut files);
    let once = files.clone();
    load_course(&mut files);
    assert_eq!(files, once, "a second load grew the file");
    assert_eq!(topic_ids(&files), ["rows"]);
    assert!(
        topics::read(&files).unwrap().items[0]
            .prerequisites
            .is_empty()
    );

    // The learner takes the topic up again; only what is new counts.
    let new = serde_json::from_str(&line("n", "2027-01-20T00:00:00Z", r#"["secret"]"#)).unwrap();
    events::append(&mut files, &new).unwrap();
    events::append_all(&mut files, &journal()).unwrap();
    assert_eq!(ids(&files), ["b:rows", "n:secret"]);
    assert_eq!(topic_ids(&files), ["rows", "secret"]);
    assert_eq!(
        topics::read(&files).unwrap().items[0].prerequisites,
        ["secret"]
    );
}

/// A device that never heard of the erasure.
fn other_device() -> MemoryFiles {
    let mut files = MemoryFiles::default();
    load_course(&mut files);
    events::append_all(&mut files, &journal()).unwrap();
    files
}

#[test]
fn a_union_merge_of_events_brings_nothing_back() {
    let mut files = erased_repo();
    let merged = events::merge(&files.0[LOG], &other_device().0[LOG]);
    assert!(merged.contains("private words"));
    files.write(LOG, &merged).unwrap();
    assert_eq!(ids(&files), ["b:rows"]);

    let mut swept = files.clone();
    erase::sweep(&mut swept).unwrap();
    assert!(!swept.0[LOG].contains("secret") && !swept.0[LOG].contains("private"));
    assert_eq!(ids(&swept), ["b:rows"]);
    assert_eq!(erase::sweep(&mut swept).unwrap(), erase::Erased::default());

    // A bulk write cleans the months it touches.
    events::append_all(&mut files, &[event("z", "2027-01-30T00:00:00Z")]).unwrap();
    assert!(!files.0[LOG].contains("secret"));
}

#[test]
fn a_union_merge_of_topics_brings_nothing_back() {
    let old = other_device().0[topics::PATH].clone();
    // Also after the course was loaded again, whichever side Git puts first.
    for reloaded in [false, true] {
        for theirs_first in [false, true] {
            let mut files = erased_repo();
            if reloaded {
                load_course(&mut files);
            }
            let ours = files.0.get(topics::PATH).cloned().unwrap_or_default();
            let merged = if theirs_first {
                events::merge(&old, &ours)
            } else {
                events::merge(&ours, &old)
            };
            files.write(topics::PATH, &merged).unwrap();
            assert_eq!(topic_ids(&files), ["rows"], "{reloaded} {theirs_first}");
            erase::sweep(&mut files).unwrap();
            let left = files.0.get(topics::PATH).cloned().unwrap_or_default();
            assert!(!left.contains(r#""topicId":"secret","#) || reloaded);
            assert_eq!(topic_ids(&files), ["rows"]);
        }
    }
}

#[test]
fn the_record_of_erasures_merges_by_union_and_the_latest_counts() {
    let mut files = erased_repo();
    let earlier = r#"{"at":"2026-01-01T00:00:00Z","topicId":"secret"}"#;
    let merged = events::merge(&files.0[erase::RECORD], earlier);
    files.write(erase::RECORD, &merged).unwrap();
    events::append_all(&mut files, &journal()).unwrap();
    assert_eq!(ids(&files), ["b:rows"]);
}

#[test]
fn erasing_everything_lasts() {
    let mut files = other_device();
    pages::create(&mut files, "rows", "Rows", "").unwrap();
    pages::create(&mut files, pages::ABOUT_ME, "About me", "").unwrap();
    pages::write_index(&mut files).unwrap();
    let mine = "learner_repo/notes/2027/2027-01-02-n.md";
    files.write(mine, "mine").unwrap();
    let old = files.clone();

    let erased = erase::all(&mut files, NOW).unwrap();

    assert_eq!(erased.events_removed, 3);
    assert_eq!(erased.notes_left, [mine]);
    let left: Vec<&str> = files.0.keys().map(String::as_str).collect();
    assert_eq!(left, [erase::RECORD, mine]);

    events::append_all(&mut files, &journal()).unwrap();
    load_course(&mut files);
    assert!(ids(&files).is_empty() && topic_ids(&files).is_empty());
    files.write(LOG, &old.0[LOG]).unwrap();
    files.write(topics::PATH, &old.0[topics::PATH]).unwrap();
    assert!(ids(&files).is_empty() && topic_ids(&files).is_empty());
    erase::sweep(&mut files).unwrap();
    assert!(!files.0.contains_key(LOG) && !files.0.contains_key(topics::PATH));

    // Starting over works.
    load_course(&mut files);
    events::append(&mut files, &event("n", "2027-01-20T00:00:00Z")).unwrap();
    assert_eq!(ids(&files), ["n:rows"]);
    assert_eq!(topic_ids(&files), ["rows"]);
}
