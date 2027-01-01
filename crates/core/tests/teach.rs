//! The scripted learners in `vectors/teaching/`: what the app and the plugin must say.

use learning_studio_core::context;
use learning_studio_core::pages::Page;
use learning_studio_core::proto::{Event, Fluency, Topic, event::What};
use learning_studio_core::rules::{Change, History, Params, page_changes, propose_edit, teach};
use learning_studio_core::time::{DAY, timestamp};
use serde::Deserialize;
use serde_json::Value;

const LEARNERS: [&str; 7] = [
    include_str!("../../../vectors/teaching/learner-1.json"),
    include_str!("../../../vectors/teaching/learner-2.json"),
    include_str!("../../../vectors/teaching/learner-3-refresh.json"),
    include_str!("../../../vectors/teaching/learner-3-later.json"),
    include_str!("../../../vectors/teaching/learner-4.json"),
    include_str!("../../../vectors/teaching/learner-5.json"),
    include_str!("../../../vectors/teaching/learner-5-erased.json"),
];

#[derive(Deserialize)]
struct Script {
    about: String,
    topics: Vec<Topic>,
    turns: Vec<Turn>,
}

#[derive(Deserialize)]
struct Turn {
    /// Recorded since the last question.
    events: Vec<Event>,
    ask: String,
    args: Value,
    /// The line ids the answer carries, in the order shown.
    lines: Vec<String>,
    expect: Option<Value>,
}

fn lines(answer: &Value) -> Vec<String> {
    let mut found: Vec<&Value> = Vec::new();
    match answer.get("lines").and_then(Value::as_array) {
        Some(all) => found.extend(all),
        None => found.extend(answer.get("line")),
    }
    found.extend(answer.get("fluency"));
    // Some questions are answered with the line itself, or only its id.
    found.push(answer);
    found
        .into_iter()
        .filter_map(|l| l.as_str().or_else(|| l.get("id")?.as_str()))
        .map(str::to_string)
        .collect()
}

/// Every key listed must match; objects may hold more.
fn check(expected: &Value, actual: &Value, at: &str) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                check(value, &actual[key], &format!("{at}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "{at}"),
    }
}

#[test]
fn the_learners_hear_their_lines_in_order() {
    for text in LEARNERS {
        let script: Script = serde_json::from_str(text).unwrap();
        let mut log = Vec::new();
        for (i, turn) in script.turns.into_iter().enumerate() {
            log.extend(turn.events);
            let history = History::new(&log, &script.topics, &Params::default());
            let answer = teach::ask(&history, &turn.ask, turn.args).unwrap();
            let at = format!("{} turn {i} ({})", script.about, turn.ask);
            assert_eq!(lines(&answer), turn.lines, "{at}: {answer}");
            if let Some(expected) = &turn.expect {
                check(expected, &answer, &at);
            }
        }
    }
}

/// The refreshers learner 3's script records are the ones the rules propose by then.
#[test]
fn the_refreshers_of_learner_three_are_the_rules_own() {
    let mut script: Script = serde_json::from_str(LEARNERS[2]).unwrap();
    let first = script.turns.remove(0);
    let now = first.args["now"].as_i64().unwrap();
    let mut log = first.events;
    log.retain(|e| !matches!(e.what, Some(What::Refresher(_))));
    let history = History::new(&log, &script.topics, &Params::default());
    let proposed: Vec<String> = history
        .propose_refreshers(&["nn.new".to_string()], now)
        .into_iter()
        .map(|p| p.topic_id)
        .collect();
    assert_eq!(proposed, ["nn.t1", "nn.t2", "nn.t3", "nn.t4", "nn.t5"]);
}

#[test]
fn a_done_refresher_is_listed_as_done_lately() {
    let script: Script = serde_json::from_str(LEARNERS[2]).unwrap();
    let now = script.turns[2].args["now"].as_i64().unwrap();
    let log: Vec<Event> = script
        .turns
        .into_iter()
        .take(3)
        .flat_map(|t| t.events)
        .collect();
    let history = History::new(&log, &script.topics, &Params::default());
    let done = |now| {
        let list = context::refresher_list(&history, &[], now, None);
        list.done_lately
            .into_iter()
            .map(|r| r.refresher_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(done(now), ["r1"]);
    assert!(done(now + 31 * DAY).is_empty());
}

fn learner(index: usize, turns: usize) -> (Vec<Event>, Vec<Topic>, Value) {
    let script: Script = serde_json::from_str(LEARNERS[index]).unwrap();
    let args = script.turns[turns - 1].args.clone();
    let log = script.turns.into_iter().take(turns).flat_map(|t| t.events);
    (log.collect(), script.topics, args)
}

fn event(id: &str, at: i64, rest: Value) -> Event {
    let mut body = serde_json::json!({"eventId": id});
    body.as_object_mut()
        .unwrap()
        .extend(rest.as_object().unwrap().clone());
    let mut event: Event = serde_json::from_value(body).unwrap();
    event.at = Some(timestamp(at));
    event
}

#[test]
fn asking_to_keep_the_explanations_holds_for_that_lesson() {
    // Learner 2 at the end: shown working, so a new topic offers the check first.
    let script: Script = serde_json::from_str(LEARNERS[1]).unwrap();
    let last = script.turns.len();
    let (mut log, topics, args) = learner(1, last);
    let moment: teach::Moment = serde_json::from_value(args.clone()).unwrap();
    let step = ["la.norm".to_string()];
    let plan = |log: &[Event], moment: &teach::Moment| {
        let history = History::new(log, &topics, &Params::default());
        teach::step(&history, moment, &step, true)
    };
    assert!(plan(&log, &moment).check_first);

    let told = serde_json::json!({
        "context": args["lesson"],
        "told": {"lineId": "M2", "areaId": "la", "choice": "keep_explaining"},
    });
    log.push(event("keep", moment.now, told));
    let kept = plan(&log, &moment);
    assert!(!kept.check_first && kept.line.is_none(), "{kept:?}");
    let history = History::new(&log, &topics, &Params::default());
    assert!(teach::opening(&history, &moment).lines.is_empty());
    let answer = log
        .iter()
        .rfind(|e| matches!(e.what, Some(What::Answer(_))));
    let note = teach::after_answer(&history, &moment, &answer.unwrap().event_id, true, false);
    assert!(!note.fold_explanation && note.line.is_none());

    // The next lesson is not held to it.
    let mut next = moment.clone();
    next.lesson.lecture_id = "L02".into();
    assert!(plan(&log, &next).check_first);
}

/// Makes the changes the way a host does, appending each edit's event.
fn keep(
    log: &mut Vec<Event>,
    topics: &[Topic],
    moment: &teach::Moment,
    line: Option<&teach::Line>,
    page: &mut Page,
) -> Vec<String> {
    let history = History::new(log, topics, &Params::default());
    let changes = page_changes(&history, moment, "nn.t1", line, Some(page));
    for change in changes {
        let edit = page
            .edit(
                &change.section,
                &change.old_text,
                &change.new_text,
                &change.evidence,
                log,
            )
            .unwrap();
        let id = format!("z{:04}", log.len());
        let mut made = event(&id, moment.now, serde_json::json!({}));
        made.what = Some(What::PageEdit(edit));
        log.push(made);
    }
    let mine = page.sentences(log).into_iter().filter(|s| s.teacher);
    mine.map(|s| s.text).collect()
}

#[test]
fn a_return_is_written_on_the_page_once_and_replaces_what_was_there() {
    // Learner 3's second path, to the end: V2 on nn.t1.
    let script: Script = serde_json::from_str(LEARNERS[3]).unwrap();
    let last = script.turns.len();
    let (mut log, topics, args) = learner(3, last);
    let moment: teach::Moment = serde_json::from_value(args.clone()).unwrap();
    let line = {
        let history = History::new(&log, &topics, &Params::default());
        let id = args["answerEventId"].as_str().unwrap();
        teach::after_answer(&history, &moment, id, false, false).line
    };
    let mut page = Page::parse("---\nid: nn.t1\n---\n\n# t1\n\nMine.\n");
    let said = keep(&mut log, &topics, &moment, line.as_ref(), &mut page);
    assert_eq!(
        said,
        [
            "Came back after 6 weeks on 13 Feb: wrong first, right after the bridge. Faded, not lost."
        ]
    );
    assert!(page.text().contains("## What I've seen") && page.text().contains("Mine."));
    assert!(keep(&mut log, &topics, &moment, line.as_ref(), &mut page).len() == 1);
}

#[test]
fn a_full_page_gets_the_new_sentence_in_place_of_the_oldest() {
    let (mut log, topics, args) = learner(2, 2);
    let moment: teach::Moment = serde_json::from_value(args).unwrap();
    let mut page = Page::parse("---\nid: nn.t1\n---\n");
    let seen = log[1].event_id.clone();
    for i in 0..12 {
        let text = format!("Seen number {i}.");
        let edit = page
            .edit(
                "What I've seen",
                "",
                &text,
                std::slice::from_ref(&seen),
                &log,
            )
            .unwrap();
        let mut made = event(&format!("p{i:02}"), moment.now, serde_json::json!({}));
        made.what = Some(What::PageEdit(edit));
        log.push(made);
    }
    let history = History::new(&log, &topics, &Params::default());
    let closing = teach::closing(&history, &moment, "nn.t1");
    let said = keep(&mut log, &topics, &moment, closing.as_ref(), &mut page);
    // A return consolidates: what was there gives way.
    assert_eq!(said.len(), 1, "{said:?}");
}

#[test]
fn the_subject_says_how_long_it_lasts_and_what_the_next_level_takes() {
    let (log, topics, args) = learner(2, 1);
    let history = History::new(&log, &topics, &Params::default());
    let now = args["now"].as_i64().unwrap();
    let found = history.beliefs(now);
    let area = &found.areas[0];
    assert!(area.lasting_days.is_some_and(|d| d > 7), "{area:?}");
    assert!(area.next_level.is_none(), "already the highest");
    let (log, topics, args) = learner(0, 10);
    let history = History::new(&log, &topics, &Params::default());
    let found = history.beliefs(args["now"].as_i64().unwrap());
    let area = &found.areas[0];
    assert_eq!(area.lasting_days, None);
    let next = area.next_level.unwrap();
    // Four answers: one more shows a first level.
    assert_eq!(
        (area.shown, next.level),
        (Fluency::Unspecified, Fluency::New)
    );
    assert_eq!((next.answers, next.topics, next.right), (1, 0, 0));
}

#[test]
fn checks_are_asked_never_answered_first() {
    let answer = |id: &str, at, check: &str| {
        let body = serde_json::json!({"answer": {"checkId": check}});
        event(id, at, body)
    };
    let log = [answer("1", 2000, "a"), answer("2", 1000, "b")];
    let history = History::new(&log, &[], &Params::default());
    let checks: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
    assert_eq!(teach::check_order(&history, &checks), ["c", "b", "a"]);
}

#[test]
fn a_model_may_propose_two_sentences_about_what_happened_in_the_lesson() {
    let lesson = serde_json::json!({"lectureId": "L01"});
    let moment = teach::Moment {
        lesson: serde_json::from_value(lesson.clone()).unwrap(),
        lesson_topics: vec!["t".into()],
        now: 5000,
        ..Default::default()
    };
    let answer = |id: &str, topic: &str, lecture: &str| {
        let body = serde_json::json!({
            "topicIds": [topic], "context": {"lectureId": lecture}, "answer": {"checkId": "c"},
        });
        event(id, 1000, body)
    };
    let mut log = vec![
        answer("a", "t", "L01"),
        answer("other-topic", "u", "L01"),
        answer("other-lesson", "t", "L02"),
    ];
    let mut page = Page::parse("---\nid: t\n---\n");
    let mut propose = |log: &mut Vec<Event>, text: &str, cited: &str| {
        let change = Change {
            new_text: text.into(),
            evidence: vec![cited.into()],
            ..Default::default()
        };
        let history = History::new(log, &[], &Params::default());
        let edit = propose_edit(&history, &moment, &mut page, &change)?;
        let body = serde_json::json!({"context": lesson});
        let mut made = event(&format!("p{}", log.len()), 2000, body);
        made.what = Some(What::PageEdit(edit));
        log.push(made);
        Ok::<_, learning_studio_core::Error>(())
    };
    for (text, cited) in [
        ("Saw it on 1 Jan.", "other-topic"),
        ("Saw it on 1 Jan.", "other-lesson"),
        ("See https://a.example on 1 Jan.", "a"),
        ("Ran `x` on 1 Jan.", "a"),
        ("Wrote @@ on 1 Jan.", "a"),
        (
            "Right first time on 2 different days, the last on 1 Jan.",
            "a",
        ),
        ("", "a"),
    ] {
        assert!(propose(&mut log, text, cited).is_err(), "{text} {cited}");
    }
    // A fixed sentence does not use up the lesson's two.
    let body = serde_json::json!({"context": lesson, "pageEdit": {
        "pageId": "t", "newText": "Wrong when sure on 1 Jan and 2 Jan.",
    }});
    log.push(event("fixed", 1500, body));
    propose(&mut log, "Drew the shapes once on 1 Jan.", "a").unwrap();
    propose(&mut log, "Named the rows once on 1 Jan.", "a").unwrap();
    assert!(propose(&mut log, "Asked about columns once on 1 Jan.", "a").is_err());
}
