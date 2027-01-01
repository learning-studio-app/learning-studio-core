use learning_studio_core::anchors::{self, Place, find};
use learning_studio_core::files::MemoryFiles;
use learning_studio_core::proto::{Anchor, Area};
use learning_studio_core::{Files, notes};

const NOW: i64 = 1_799_107_200_000; // 2027-01-05T00:00:00Z

#[test]
fn creates_reads_and_lists_notes_without_touching_the_body() {
    let mut files = MemoryFiles::default();
    let body = "---\nnot a header\r\n- [ ] 行 and columns, no newline";
    let note = notes::create(&mut files, "rows", &[("topics", "[rows]")], body, NOW, None).unwrap();
    assert_eq!(note.path, "learner_repo/notes/2027/2027-01-05-rows.md");
    assert_eq!(note.page.body(), format!("\n{body}"));
    assert!(notes::create(&mut files, "rows", &[], "", NOW, None).is_err());
    assert!(notes::create(&mut files, "../x", &[], "", NOW, None).is_err());

    notes::set_label(&mut files, &note.id, "mood", "curious").unwrap();
    let read = notes::read(&files, &note.id).unwrap().unwrap();
    assert_eq!(read.page.body(), format!("\n{body}"));
    assert_eq!(read.page.values("topics"), ["rows"]);
    assert_eq!(read.page.label("mood").as_deref(), Some("curious"));

    files
        .write("learner_repo/notes/by-hand.md", "just text")
        .unwrap();
    files
        .write("learner_repo/notes/anchors/x.jsonl", "")
        .unwrap();
    files
        .write("learner_repo/notes/2027/2027-01-05-rows/a.ink", "")
        .unwrap();
    let ids: Vec<String> = notes::list(&files)
        .unwrap()
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, ["2027-01-05-rows", "by-hand"]);
}

#[test]
fn anchors_are_latest_line_wins() {
    let mut files = MemoryFiles::default();
    let mut anchor = Anchor {
        anchor_id: "h1".into(),
        quote: "a row".into(),
        note_id: "n".into(),
        ..Anchor::default()
    };
    anchors::put(&mut files, "paper-1", &anchor).unwrap();
    anchor.note_id.clear();
    anchors::put(&mut files, "paper-1", &anchor).unwrap();
    assert_eq!(anchors::read(&files, "paper-1").unwrap().items, [anchor]);
    anchors::remove(&mut files, "paper-1", "h1").unwrap();
    assert!(anchors::read(&files, "paper-1").unwrap().items.is_empty());
    assert!(anchors::read(&files, "../paper").is_err());
}

fn anchor(quote: &str, before: &str, after: &str) -> Anchor {
    Anchor {
        source_version: "v1".into(),
        quote: quote.into(),
        before: before.into(),
        after: after.into(),
        ..Anchor::default()
    }
}

#[test]
fn finds_the_place_again() {
    let text = "Die Zeile ist flach. The row\nspace is 行空間. The column space is not.";
    let found = |a: &Anchor| match find(a, text, "v2") {
        Place::Text(range) => Some(&text[range]),
        _ => None,
    };
    assert_eq!(found(&anchor("row space", "", "")), Some("row\nspace"));
    assert_eq!(found(&anchor("行空間", "is", ".")), Some("行空間"));
    assert_eq!(found(&anchor("space", "column ", " is not")), Some("space"));
    let Place::Text(range) = find(&anchor("space", "column", "is not"), text, "v2") else {
        panic!("lost")
    };
    assert!(text[..range.start].ends_with("column "));
    // Two places and nothing to tell them apart.
    assert_eq!(
        find(&anchor("space", "zzz", "qqq"), text, "v2"),
        Place::Lost
    );
    assert_eq!(find(&anchor("gone", "The", "."), text, "v2"), Place::Lost);
    assert_eq!(find(&anchor("  ", "", ""), text, "v2"), Place::Lost);

    let on_page = Anchor {
        areas: vec![Area::default()],
        ..anchor("gone", "", "")
    };
    assert_eq!(find(&on_page, text, "v1"), Place::Areas);
    assert_eq!(find(&on_page, text, "v2"), Place::Lost);
}

#[test]
fn a_note_is_dated_where_the_learner_is() {
    let mut files = MemoryFiles::default();
    let mut id = |slug, now, offset| {
        notes::create(&mut files, slug, &[], "", now, offset)
            .unwrap()
            .path
    };
    // One hour before and after midnight UTC.
    assert_eq!(
        id("east", NOW - 3_600_000, Some(330)),
        "learner_repo/notes/2027/2027-01-05-east.md"
    );
    assert_eq!(
        id("west", NOW + 3_600_000, Some(-480)),
        "learner_repo/notes/2027/2027-01-04-west.md"
    );
    // 2027-01-01T02:00:00Z is still the old year in the Americas.
    assert_eq!(
        id("year", 1_798_768_800_000, Some(-300)),
        "learner_repo/notes/2026/2026-12-31-year.md"
    );
}

#[test]
fn highlights_spanning_pages_are_kept() {
    let mut files = MemoryFiles::default();
    let spanning = Anchor {
        anchor_id: "h".into(),
        source_version: "v1".into(),
        areas: [3, 4]
            .map(|page| Area {
                page,
                width: 0.5,
                height: 0.1,
                ..Area::default()
            })
            .to_vec(),
        ink_file: "h.ink".into(),
        ..Anchor::default()
    };
    anchors::put(&mut files, "paper", &spanning).unwrap();
    assert_eq!(
        anchors::read(&files, "paper").unwrap().items,
        std::slice::from_ref(&spanning)
    );
    assert_eq!(find(&spanning, "", "v1"), Place::Areas);
}

#[test]
fn dots_work_and_a_second_name_differing_in_case_is_refused() {
    let mut files = MemoryFiles::default();
    let note = notes::create(&mut files, "math.svd.md", &[], "x", NOW, None).unwrap();
    assert_eq!(note.id, "2027-01-05-math.svd.md");
    assert!(notes::read(&files, &note.id).unwrap().is_some());
    assert!(notes::create(&mut files, "Math.SVD.md", &[], "y", NOW, None).is_err());

    let anchor = Anchor {
        anchor_id: "h".into(),
        quote: "q".into(),
        ..Anchor::default()
    };
    anchors::put(&mut files, "2307.03172", &anchor).unwrap();
    anchors::put(&mut files, "Paper.v2", &anchor).unwrap();
    anchors::put(&mut files, "Paper.v2", &anchor).unwrap();
    assert!(anchors::put(&mut files, "paper.v2", &anchor).is_err());
}

#[test]
fn a_note_and_an_anchor_keep_the_full_time_and_offset() {
    let mut files = MemoryFiles::default();
    let at = NOW + 14 * 3_600_000 + 7;
    let mut created = |slug, offset| {
        let note = notes::create(
            &mut files,
            slug,
            &[("created", "yesterday")],
            "",
            at,
            offset,
        );
        note.unwrap().page.label("created").unwrap()
    };
    assert_eq!(created("a", Some(-300)), "2027-01-05T09:00:00.007-05:00");
    assert_eq!(created("b", Some(345)), "2027-01-05T19:45:00.007+05:45");
    assert_eq!(created("c", Some(0)), "2027-01-05T14:00:00.007+00:00");
    assert_eq!(created("d", None), "2027-01-05T14:00:00.007Z");
    assert!(notes::create(&mut files, "e", &[], "", at, Some(900)).is_err());

    let mut anchor = Anchor {
        anchor_id: "h".into(),
        quote: "q".into(),
        created: Some(learning_studio_core::time::timestamp(at)),
        utc_offset_minutes: Some(-300),
        ..Anchor::default()
    };
    anchors::put(&mut files, "paper", &anchor).unwrap();
    // A later put that does not know when it was made keeps what is there.
    let update = Anchor {
        quote: "r".into(),
        created: None,
        utc_offset_minutes: None,
        ..anchor.clone()
    };
    anchors::put(&mut files, "paper", &update).unwrap();
    anchor.quote = "r".into();
    assert_eq!(
        anchors::read(&files, "paper").unwrap().items,
        [anchor.clone()]
    );
    anchor.utc_offset_minutes = Some(-900);
    assert!(anchors::put(&mut files, "paper", &anchor).is_err());
}
