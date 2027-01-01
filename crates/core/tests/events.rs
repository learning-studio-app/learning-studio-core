use learning_studio_core::files::MemoryFiles;
use learning_studio_core::proto::{Event, Topic, event::What};
use learning_studio_core::{Files, erase, events, pages, topics};

const JAN: i64 = 1_798_761_600_000; // 2027-01-01T00:00:00Z
const DAY: i64 = 86_400_000;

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
    for bad in ["", "..", "a/b", "a\\b", "a b", "x.md", "c:d"] {
        assert!(topics::put(&mut files, &topic(bad, &[])).is_err(), "{bad}");
        assert!(pages::path(bad).is_err(), "{bad}");
        assert!(erase::topic(&mut files, bad).is_err(), "{bad}");
    }
    assert!(pages::path("matrices-2_Ünï").is_ok());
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

    let erased = erase::topic(&mut files, "secret").unwrap();

    assert_eq!((erased.events_removed, erased.events_edited), (3, 1));
    assert_eq!((erased.anchors_removed, erased.unreadable_mentions), (1, 1));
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
    assert!(!files.0[anchors].contains("h1"));
    let topics_left = topics::read(&files).unwrap().items;
    assert_eq!(topics_left.len(), 1);
    assert!(topics_left[0].prerequisites.is_empty());
    assert!(!files.0[topics::PATH].contains("secret"));
    assert!(!files.0["learner_repo/knowledge/wiki/index.md"].contains("secret"));
    assert!(!files.0.contains_key("local/beliefs.json"));

    let again = erase::topic(&mut files, "secret").unwrap();
    assert_eq!((again.events_removed, again.events_edited), (0, 0));
}
