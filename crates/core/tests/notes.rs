use learning_studio_core::anchors::{self, Place, find};
use learning_studio_core::files::MemoryFiles;
use learning_studio_core::proto::{Anchor, Area};
use learning_studio_core::{Files, notes};

const NOW: i64 = 1_799_107_200_000; // 2027-01-05T00:00:00Z

#[test]
fn creates_reads_and_lists_notes_without_touching_the_body() {
    let mut files = MemoryFiles::default();
    let body = "---\nnot a header\r\n- [ ] 行 and columns, no newline";
    let note = notes::create(&mut files, "rows", &[("topics", "[rows]")], body, NOW).unwrap();
    assert_eq!(note.path, "learner_repo/notes/2027/2027-01-05-rows.md");
    assert_eq!(note.page.body(), format!("\n{body}"));
    assert!(notes::create(&mut files, "rows", &[], "", NOW).is_err());
    assert!(notes::create(&mut files, "../x", &[], "", NOW).is_err());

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
