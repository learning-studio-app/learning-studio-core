#![cfg(feature = "search")]

use learning_studio_core::files::MemoryFiles;
use learning_studio_core::search::{Index, Kind};
use learning_studio_core::{Files, pages};

const ROWS: &str = "learner_repo/knowledge/wiki/topics/rows.md";

fn repo() -> MemoryFiles {
    let mut files = MemoryFiles::default();
    files
        .write(ROWS, "---\nid: rows\nname: Row space\nalso called: [Zeilenraum]\n---\n\nSpanned by the rows of a matrix.\n")
        .unwrap();
    files
        .write(
            "learner_repo/notes/2027/2027-01-05-n.md",
            "---\nid: 2027-01-05-n\n---\nA matrix has rows. Über Straßen. Привет мир. 行空間はベクトル。 हिन्दी भाषा\n",
        )
        .unwrap();
    files
        .write(
            "learner_repo/notes/anchors/paper.jsonl",
            "{\"anchorId\":\"h1\",\"quote\":\"the null space\"}\n",
        )
        .unwrap();
    files
        .write(
            "learner_repo/knowledge/events/2027-01.jsonl",
            "{\"eventId\":\"q1\",\"at\":\"2027-01-01T00:00:00Z\",\"question\":{\"text\":\"why is rank equal?\"}}\n",
        )
        .unwrap();
    files
}

fn ids(index: &Index, query: &str, kinds: &[Kind]) -> Vec<String> {
    let hits = index.search(query, kinds, 10).unwrap();
    hits.into_iter().map(|h| h.id).collect()
}

#[test]
fn finds_every_kind_and_ranks_titles_first() {
    let files = repo();
    let mut index = Index::in_memory().unwrap();
    index.update(&files).unwrap();
    assert_eq!(ids(&index, "row", &[]), ["rows", "2027-01-05-n"]);
    assert_eq!(ids(&index, "row", &[Kind::Note]), ["2027-01-05-n"]);
    assert_eq!(ids(&index, "zeilenraum", &[]), ["rows"]);
    assert_eq!(ids(&index, "null spa", &[Kind::Highlight]), ["h1"]);
    assert_eq!(ids(&index, "rank", &[Kind::Question]), ["q1"]);
    let hit = &index.search("spanned", &[], 10).unwrap()[0];
    assert_eq!((hit.kind, hit.title.as_str()), (Kind::Page, "Row space"));
    assert!(hit.snippet.contains("[Spanned]"), "{}", hit.snippet);
    assert_eq!(index.search("row", &[], 1).unwrap().len(), 1);
}

#[test]
fn works_in_other_languages() {
    let mut index = Index::in_memory().unwrap();
    index.update(&repo()).unwrap();
    for query in [
        "uber",
        "Straß",
        "привет",
        "行空間",
        "空間",
        "ベクトル",
        "हिन्दी",
    ] {
        assert_eq!(ids(&index, query, &[]), ["2027-01-05-n"], "{query}");
    }
    // Characters must be next to each other, in order.
    assert!(ids(&index, "間空", &[]).is_empty());
    let snippet = index.search("空間", &[], 1).unwrap().remove(0).snippet;
    assert!(!snippet.contains('\u{200b}'), "{snippet:?}");
}

#[test]
fn no_input_breaks_the_query() {
    let mut index = Index::in_memory().unwrap();
    index.update(&repo()).unwrap();
    for query in [
        "",
        "   ",
        "\"",
        "\"\"\"",
        "*",
        "a*\"",
        "(",
        "row)",
        "NEAR(",
        "AND",
        "OR NOT",
        "title:row",
        "^row",
        "-row",
        "row\0space",
        "{a b}:",
        "'; DROP TABLE docs; --",
        "+",
        "!!!",
        "行\"",
    ] {
        assert!(index.search(query, &[], 10).is_ok(), "{query:?}");
    }
    assert_eq!(ids(&index, "\"row\" (space)", &[]), ["rows"]);
}

#[test]
fn follows_changes_and_survives_reopening() {
    let dir = std::env::temp_dir().join(format!("ls-search-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("index.sqlite");
    let mut files = repo();
    let mut index = Index::open(&path).unwrap();
    index.update(&files).unwrap();
    files
        .write(ROWS, "---\nid: rows\n---\neigenvalue\n")
        .unwrap();
    files
        .remove("learner_repo/notes/anchors/paper.jsonl")
        .unwrap();
    index.update(&files).unwrap();
    index.update(&files).unwrap();
    assert_eq!(ids(&index, "eigen", &[]), ["rows"]);
    assert!(ids(&index, "spanned", &[]).is_empty());
    assert!(ids(&index, "null", &[]).is_empty());
    drop(index);

    let mut index = Index::open(&path).unwrap();
    assert_eq!(ids(&index, "eigen", &[]), ["rows"]);
    index.rebuild(&files).unwrap();
    assert_eq!(ids(&index, "matrix", &[]), ["2027-01-05-n"]);
    drop(index);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_erased_topic_leaves_the_index() {
    let mut files = repo();
    pages::create(&mut files, "cols", "Column space", "").unwrap();
    let mut index = Index::in_memory().unwrap();
    index.update(&files).unwrap();
    let erased = index
        .erase_topic(&mut files, "rows", 1_800_000_000_000)
        .unwrap();
    assert_eq!(erased.removed_files, [ROWS]);
    assert!(ids(&index, "spanned", &[]).is_empty());
    assert_eq!(ids(&index, "column", &[]), ["cols"]);
}

#[test]
fn a_question_that_came_back_is_not_searchable() {
    let mut files = repo();
    let log = "learner_repo/knowledge/events/2027-01.jsonl";
    let asked = "{\"eventId\":\"q2\",\"at\":\"2027-01-01T00:00:00Z\",\"topicIds\":[\"rows\"],\"question\":{\"text\":\"kernel?\"}}\n";
    files.write(log, asked).unwrap();
    let mut index = Index::in_memory().unwrap();
    index.update(&files).unwrap();
    assert_eq!(ids(&index, "kernel", &[]), ["q2"]);
    index
        .erase_topic(&mut files, "rows", 1_800_000_000_000)
        .unwrap();
    files.write(log, asked).unwrap();
    index.update(&files).unwrap();
    assert!(ids(&index, "kernel", &[]).is_empty());
}
