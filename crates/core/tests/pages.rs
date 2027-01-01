use learning_studio_core::Files;
use learning_studio_core::files::MemoryFiles;
use learning_studio_core::pages::{self, Kind, MAX_TEACHER_SENTENCES, Page, merge};
use learning_studio_core::proto::{Event, PageEdit, Question, event::What};

/// Events the tests can point to, and the page edits made so far.
struct Log(Vec<Event>);

impl Log {
    fn new() -> Log {
        let asked = Event {
            event_id: "e1".into(),
            what: Some(What::Question(Question::default())),
            ..Event::default()
        };
        Log(vec![asked])
    }

    fn edit(
        &mut self,
        page: &mut Page,
        section: &str,
        old: &str,
        new: &str,
    ) -> learning_studio_core::Result<PageEdit> {
        let edit = page.edit(section, old, new, &["e1".into()], &self.0)?;
        self.0.push(Event {
            event_id: format!("p{:03}", self.0.len()),
            what: Some(What::PageEdit(edit.clone())),
            ..Event::default()
        });
        Ok(edit)
    }

    fn teacher(&self, page: &Page) -> Vec<String> {
        let sentences = page.sentences(&self.0).into_iter();
        sentences.filter(|s| s.teacher).map(|s| s.text).collect()
    }
}

fn assert_round_trip(text: &str) {
    let page = Page::parse(text);
    assert_eq!(page.text(), text);
    let joined: String = page.blocks().iter().map(|b| b.raw).collect();
    assert_eq!(joined, text);
    let _ = (page.labels(), page.sentences(&[]), page.body());
}

#[test]
fn any_text_survives_byte_for_byte() {
    let nasty = [
        "",
        "\n",
        "---",
        "---\n",
        "---\nid: a\n",
        "---\r\nid: a\r\n---\r\ntext\r\n",
        "\u{feff}---\nid: a\n---",
        "```\n---\n[^1]\n",
        "~~~~\n```\n~~~\n~~~~\n[^1]: event e1",
        "<!-- open\n- a\n",
        "no final newline[^1]",
        "[^\n[^]\n[^a]:\n`[^1]\n\\",
        "#\n###### x\n####### y\n",
        "1. a\n2) b\n*\n* c\n   d\n",
        "中文 ü — [^é]: x\r",
    ];
    for text in nasty {
        assert_round_trip(text);
    }
    let pieces = [
        "-", "--", "---", "\n", "\r\n", " ", "    ", "`", "```", "~~~", "[^", "1", "]", ":",
        "event ", "e1", "#", "<!--", "-->", "1.", "ü", "中", "a", "\\", ">", "|", "id",
    ];
    // A fixed seed, so a failure repeats.
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let mut log = Log::new();
    for _ in 0..4000 {
        let text: String = (0..next(40)).map(|_| pieces[next(pieces.len())]).collect();
        assert_round_trip(&text);
        let other = format!("{text}{}", pieces[next(pieces.len())]);
        merge(
            &text,
            &other,
            &format!("{}{text}", pieces[next(pieces.len())]),
        );
        // Editing an arbitrary page either works or is refused, never panics.
        let mut page = Page::parse(format!("---\nid: x\n---\n{text}"));
        let before = page.clone();
        match log.edit(&mut page, "S", "", "Added here.") {
            Ok(_) => assert!(
                log.teacher(&page).contains(&"Added here.".into()),
                "{text:?}"
            ),
            Err(_) => assert_eq!(page, before),
        }
        log.0.truncate(1);
    }
}

#[test]
fn reads_labels_and_who_wrote_what() {
    let text = "---\nid: rows\nalso called: [row space, \"lines\"]\ntags:\n  - a\n  - b\nodd line\n---\n\n# Rows\n\nI think rows matter.[^mine]\n\n- A row is horizontal.[^1]\n- by me\n\n[^1]: event e1\n[^mine]: a book\n";
    let page = Page::parse(text);
    assert_eq!(page.id().as_deref(), Some("rows"));
    assert_eq!(page.values("also called"), ["row space", "lines"]);
    assert_eq!(page.values("tags"), ["a", "b"]);
    let mut log = Log::new();
    assert!(
        log.teacher(&page).is_empty(),
        "no PageEdit, so the learner's"
    );
    log.0.push(Event {
        event_id: "p1".into(),
        what: Some(What::PageEdit(PageEdit {
            page_id: "rows".into(),
            new_text: "A row is horizontal.".into(),
            ..PageEdit::default()
        })),
        ..Event::default()
    });
    assert_eq!(log.teacher(&page), ["A row is horizontal."]);
    let reworded = Page::parse(text.replace("horizontal", "flat"));
    assert!(log.teacher(&reworded).is_empty());
    let sentences = page.sentences(&log.0);
    assert!(sentences.iter().all(|s| s.section == "Rows"));
    assert_eq!(sentences.len(), 3);
}

#[test]
fn creates_saves_and_indexes_pages() {
    let mut files = MemoryFiles::default();
    let page = pages::create(&mut files, "rows", "Row space", "linear algebra").unwrap();
    assert!(pages::create(&mut files, "rows", "Again", "").is_err());
    assert_eq!(pages::load(&files, "rows").unwrap(), Some(page.clone()));
    assert!(pages::save(&mut files, "cols", &page).is_err());
    let about = pages::create(&mut files, pages::ABOUT_ME, "About me", "").unwrap();
    assert!(
        files
            .0
            .contains_key("learner_repo/knowledge/wiki/about-me.md")
    );
    assert_eq!(about.id().as_deref(), Some("about-me"));
    files
        .write("learner_repo/knowledge/wiki/topics/bare.md", "# Bare [1]\n")
        .unwrap();
    pages::write_index(&mut files).unwrap();
    assert_eq!(
        files.0["learner_repo/knowledge/wiki/index.md"],
        "<!-- generated: changes here are overwritten -->\n\n# Topics\n\n## Other\n\n- [Bare 1](topics/bare.md)\n\n## linear algebra\n\n- [Row space](topics/rows.md)\n"
    );
}

const PAGE: &str = "---\nid: rows\n---\n\n# Rows\n\nMy own words, with `[^a-z]`.\n\n## How it works\n\n- my item\n\n## Links\n\nA book.\n";

#[test]
fn the_teacher_adds_replaces_and_removes() {
    let mut log = Log::new();
    let mut page = Page::parse(PAGE);
    let edit = log
        .edit(&mut page, "How it works", "", "Rows run across.")
        .unwrap();
    assert_eq!(edit.page_id, "rows");
    assert_eq!(edit.evidence, ["e1"]);
    assert_eq!(
        page.text(),
        PAGE.replace("- my item\n\n", "- my item\n\nRows run across.[^1]\n\n")
            + "\n[^1]: event e1\n"
    );
    log.edit(
        &mut page,
        "How it works",
        "Rows run across.",
        "Rows go sideways.",
    )
    .unwrap();
    assert_eq!(log.teacher(&page), ["Rows go sideways."]);
    assert!(
        page.text().ends_with("A book.\n\n[^2]: event e1\n"),
        "{}",
        page.text()
    );
    assert!(!page.text().contains("[^1]"));

    log.edit(&mut page, "Mix-ups", "", "Not the columns.")
        .unwrap();
    assert!(
        page.text()
            .contains("A book.\n\n## Mix-ups\n\nNot the columns.[^1]\n\n[^2]")
    );

    log.edit(&mut page, "How it works", "Rows go sideways.", "")
        .unwrap();
    log.edit(&mut page, "Mix-ups", "Not the columns.", "")
        .unwrap();
    assert_eq!(page.text(), format!("{PAGE}\n## Mix-ups\n"));
}

#[test]
fn edits_keep_crlf_and_list_markers() {
    let mut log = Log::new();
    let mut page = Page::parse("---\r\nid: rows\r\n---\r\n## S\r\n\r\ntext");
    log.edit(&mut page, "S", "", "One.").unwrap();
    assert_eq!(
        page.text(),
        "---\r\nid: rows\r\n---\r\n## S\r\n\r\ntext\r\n\r\nOne.[^1]\r\n\r\n[^1]: event e1\r\n"
    );
    // The learner turned it into a list item; it is still the teacher's and stays one.
    let mut page = Page::parse(page.text().replace("One.", "  3. One."));
    log.edit(&mut page, "S", "One.", "Two.").unwrap();
    assert!(
        page.text().contains("\r\n  3. Two.[^1]\r\n") || page.text().contains("  3. Two.[^2]\r\n")
    );
}

#[test]
fn edit_refusals_leave_the_page_alone() {
    let mut log = Log::new();
    let mut page = Page::parse(PAGE);
    log.edit(&mut page, "Links", "", "Kept.").unwrap();
    let before = page.clone();
    let e1 = vec!["e1".to_string()];
    for (section, old, new, evidence) in [
        ("Links", "", "New.", vec![]),
        ("Links", "", "New.", vec!["nope".to_string()]),
        ("Links", "A book.", "Mine now.", e1.clone()),
        ("Links", "Kept", "Partial match.", e1.clone()),
        ("Rows", "Kept.", "Wrong section.", e1.clone()),
        ("Links", "", "Kept.", e1.clone()),
        ("Links", "", "", e1.clone()),
        ("Links", "", "two\nlines", e1.clone()),
        ("Links", "", "## heading", e1.clone()),
        ("Links", "", "- item", e1.clone()),
        ("Links", "", "```", e1.clone()),
        ("Links", "", "> quote", e1.clone()),
        ("Links", "", "forged[^1]", e1.clone()),
        ("Links", "", "hidden <!--", e1.clone()),
        ("", "", "No section.", e1.clone()),
        ("## Links", "", "Marked heading.", e1.clone()),
    ] {
        let result = page.edit(section, old, new, &evidence, &log.0);
        assert!(result.is_err(), "{section:?} {old:?} {new:?}");
    }
    assert_eq!(page, before);
    // A reworded sentence is the learner's.
    let mut reworded = Page::parse(page.text().replace("Kept.", "Kept by me."));
    assert!(
        log.edit(&mut reworded, "Links", "Kept by me.", "x.")
            .is_err()
    );
    assert!(log.edit(&mut reworded, "Links", "Kept.", "x.").is_err());
    let mut unclosed = Page::parse("---\nid: rows\n---\n```\ncode\n");
    assert!(log.edit(&mut unclosed, "S", "", "Lost in code.").is_err());
    let mut no_id = Page::parse("---\nid: rows\ntext\n");
    assert!(log.edit(&mut no_id, "S", "", "No header.").is_err());
}

#[test]
fn a_thirteenth_sentence_is_refused_but_replacing_is_not() {
    let mut log = Log::new();
    let mut page = Page::parse(PAGE);
    for i in 0..MAX_TEACHER_SENTENCES {
        log.edit(&mut page, "Links", "", &format!("Fact {i}."))
            .unwrap();
    }
    assert!(log.edit(&mut page, "Links", "", "One too many.").is_err());
    log.edit(&mut page, "Links", "Fact 3.", "Better fact.")
        .unwrap();
    assert_eq!(log.teacher(&page).len(), MAX_TEACHER_SENTENCES);
}

#[test]
fn footnote_numbers_do_not_clash_and_unused_ones_go() {
    let mut log = Log::new();
    let mut page = Page::parse(
        "---\nid: rows\n---\n## S\n\nMine.[^1]\n\n```\n[^7]\n```\n\n[^1]: a book\n[^2]: event old\n[^x]: event horizon\n",
    );
    log.edit(&mut page, "S", "", "New.").unwrap();
    assert!(page.text().contains("New.[^3]"), "{}", page.text());
    // The unused definition of event ids went; the learner's own stay.
    assert!(!page.text().contains("event old"));
    assert!(page.text().contains("[^x]: event horizon"));
    assert!(page.text().contains("[^1]: a book"));
}

fn section<'a>(page: &'a str, title: &str) -> &'a str {
    let from = page.find(title).unwrap();
    let rest = &page[from..];
    &rest[..rest[2..].find("## ").map_or(rest.len(), |i| i + 2)]
}

#[test]
fn merge_takes_changes_from_both_sides() {
    let ours = PAGE.replace("My own words", "My better words");
    let theirs = PAGE
        .replace("- my item", "- my item\n- another")
        .replace("id: rows", "id: rows\nname: Rows");
    let merged = merge(PAGE, &ours, &theirs);
    assert!(merged.contains("My better words"));
    assert!(merged.contains("- my item\n- another\n\n## Links"));
    assert!(merged.starts_with("---\nid: rows\nname: Rows\n---\n"));
    assert!(!merged.contains("both kept"));
    assert_eq!(merge(PAGE, &ours, PAGE), ours);
    assert_eq!(merge(PAGE, PAGE, &theirs), theirs);
}

#[test]
fn merge_keeps_both_when_one_block_changed_twice() {
    let ours = PAGE.replace("A book.", "Our book.");
    let theirs = PAGE.replace("A book.", "Their book.");
    let merged = merge(PAGE, &ours, &theirs);
    assert_eq!(
        section(&merged, "## Links"),
        "## Links\n\nOur book.\n\n<!-- both kept -->\n\nTheir book.\n"
    );
    // A change beats a deletion, without a marker.
    let deleted = PAGE.replace("\n\nA book.", "");
    assert!(merge(PAGE, &deleted, &theirs).contains("Their book."));
    assert!(!merge(PAGE, &deleted, PAGE).contains("A book."));
}

#[test]
fn merge_separates_footnotes_added_on_two_devices() {
    let mut base_log = Log::new();
    let mut base = Page::parse(PAGE);
    base_log.edit(&mut base, "Rows", "", "Shared.").unwrap();

    let mut log = Log::new();
    log.0.extend_from_slice(&base_log.0[1..]);
    let (mut ours, mut theirs) = (base.clone(), base.clone());
    ours.edit("Links", "", "From the laptop.", &["e1".into()], &log.0)
        .unwrap();
    log.edit(&mut theirs, "How it works", "", "From the tablet.")
        .unwrap();
    // Same number, different events.
    let theirs = theirs.text().replace("[^2]: event e1", "[^2]: event e9");
    let merged = merge(base.text(), ours.text(), &theirs);
    assert!(merged.contains("From the laptop.[^2]"), "{merged}");
    assert!(merged.contains("From the tablet.[^3]"), "{merged}");
    assert!(
        merged.contains("[^1]: event e1\n[^2]: event e1\n[^3]: event e9\n"),
        "{merged}"
    );
    assert!(!merged.contains("both kept"));
}

#[test]
fn merge_drops_the_footnote_of_a_replaced_sentence() {
    let mut log = Log::new();
    let mut base = Page::parse(PAGE);
    log.edit(&mut base, "Links", "", "Old fact.").unwrap();
    let mut ours = base.clone();
    log.edit(&mut ours, "Links", "Old fact.", "New fact.")
        .unwrap();
    let theirs = base.text().replace("my item", "their item");
    let merged = merge(base.text(), ours.text(), &theirs);
    assert!(merged.contains("New fact.[^2]") && merged.contains("their item"));
    assert!(!merged.contains("[^1]"), "{merged}");
    assert_eq!(log.teacher(&Page::parse(merged)), ["New fact."]);
}

#[test]
fn blocks_name_what_they_are() {
    let page = Page::parse("# T\n```\n# no\n```\n- a\n[^1]: x\n");
    let kinds: Vec<Kind> = page.blocks().iter().map(|b| b.kind).collect();
    assert_eq!(
        kinds,
        [
            Kind::Heading(1),
            Kind::Code(true),
            Kind::Item,
            Kind::Definition
        ]
    );
}

#[test]
fn a_teacher_sentence_is_short_plain_and_cites_something() {
    let mut log = Log::new();
    let mut page = Page::parse(PAGE);
    let longest = "é".repeat(pages::MAX_SENTENCE_LENGTH);
    let e1 = vec!["e1".to_string()];
    for bad in [
        format!("{longest}é"),
        "x".repeat(10_000),
        "# Heading".into(),
        "text <!-- comment -->".into(),
        "text[^9]".into(),
        "one\ntwo".into(),
    ] {
        assert!(page.edit("Links", "", &bad, &e1, &log.0).is_err(), "{bad}");
    }
    for empty in [vec![String::new()], vec!["e1".into(), " ".into()]] {
        assert!(page.edit("Links", "", "Short.", &empty, &log.0).is_err());
    }
    assert_eq!(page.text(), PAGE);
    log.edit(&mut page, "Links", "", &longest).unwrap();
    assert_eq!(log.teacher(&page), [longest]);
}

#[test]
fn level_words_are_refused_but_maths_terms_pass() {
    let mut log = Log::new();
    let mut page = Page::parse(PAGE);
    let e1 = vec!["e1".to_string()];
    for bad in [
        "Weak at rows.",
        "A STRONG week.",
        "Now _mastered_.",
        "Said I’ve met it.",
        "Marked 'New to me' on 2 Jan.",
        "Was slow twice.",
        "Strong, duality aside.x weak",
    ] {
        let refused = page.edit("Links", "", bad, &e1, &log.0).unwrap_err();
        assert!(refused.to_string().contains("level"), "{bad}: {refused}");
    }
    for good in [
        "Proved weak duality on 3 Jan.",
        "Used strong convexity twice.",
        "Read the strong law of 2 sums.",
        "Weakly slower masters: 2 slowly strongest.",
    ] {
        log.edit(&mut page, "Links", "", good).unwrap();
    }
}

#[test]
fn dotted_ids_name_pages() {
    let mut files = MemoryFiles::default();
    pages::create(&mut files, "math.chain_rule", "Chain rule", "").unwrap();
    assert!(pages::load(&files, "math.chain_rule").unwrap().is_some());
    pages::write_index(&mut files).unwrap();
    assert!(
        files.0["learner_repo/knowledge/wiki/index.md"].contains("(topics/math.chain_rule.md)")
    );
}

#[test]
fn an_erased_page_that_comes_back_is_left_out_and_a_new_one_is_kept() {
    use learning_studio_core::{Files, erase, files::MemoryFiles, pages};
    let mut files = MemoryFiles::default();
    let now = 1_798_804_800_000;
    let old: Vec<(String, String)> = ["jacobian", "about-me"]
        .map(|id| {
            pages::create(&mut files, id, "Old", "").unwrap();
            let path = pages::path(id).unwrap();
            (path.clone(), files.read(&path).unwrap().unwrap())
        })
        .to_vec();
    erase::all(&mut files, now).unwrap();
    // An older export, or a merge, puts the files back.
    for (path, text) in &old {
        files.write(path, text).unwrap();
    }
    assert!(pages::load(&files, "jacobian").unwrap().is_none());
    assert!(pages::load(&files, "about-me").unwrap().is_none());
    assert_eq!(erase::sweep(&mut files).unwrap().removed_files.len(), 2);

    // Started again: stamped, and neither a sweep nor an old copy takes it away.
    pages::create(&mut files, "jacobian", "New", "").unwrap();
    let path = pages::path("jacobian").unwrap();
    let mine = files.read(&path).unwrap().unwrap() + "\nMine.\n";
    files.write(&path, &mine).unwrap();
    let merged = pages::merge_current(&files, "jacobian", "", &mine, &old[0].1).unwrap();
    assert_eq!(merged.as_deref(), Some(mine.as_str()));
    assert_eq!(
        pages::merge_current(&files, "jacobian", "", &old[0].1, &old[0].1).unwrap(),
        None
    );
    // A page the learner writes by hand, without the header, is theirs.
    let hand = pages::path("by-hand").unwrap();
    files.write(&hand, "Just words.\n").unwrap();
    assert!(erase::sweep(&mut files).unwrap().removed_files.is_empty());
    assert_eq!(files.read(&path).unwrap().unwrap(), mine);
    assert!(pages::load(&files, "by-hand").unwrap().is_some());

    // Erasing the topic alone does the same for its page, and not for about-me.
    pages::create(&mut files, "about-me", "About", "").unwrap();
    erase::topic(&mut files, "jacobian", now + 1000).unwrap();
    files.write(&path, &mine).unwrap();
    assert!(pages::load(&files, "jacobian").unwrap().is_none());
    assert!(pages::load(&files, "about-me").unwrap().is_some());
}
