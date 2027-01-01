//! Faults found in use, one test each.

use learning_studio_core::files::MemoryFiles;
use learning_studio_core::proto::{Event, Topic};
use learning_studio_core::rules::{History, Params, teach};
use learning_studio_core::time::{DAY, timestamp};
use learning_studio_core::{Files, erase};
use serde_json::{Value, json};

const T0: i64 = 1_790_000_000_000;

fn event(id: &str, at: i64, mut body: Value) -> Event {
    body["eventId"] = json!(id);
    let mut event: Event = serde_json::from_value(body).unwrap();
    event.at = Some(timestamp(at));
    event
}

fn answer(id: &str, day: i64, topics: &[&str], check: &str, right: bool) -> Event {
    let body = json!({"topicIds": topics, "context": {"lectureId": "L1"},
        "answer": {"checkId": check, "correct": right, "confidence": "CONFIDENCE_HIGH", "attempt": 1}});
    event(id, T0 + day * DAY + id.len() as i64, body)
}

/// Four right answers on four days: a strong topic.
fn known(topic: &str) -> Vec<Event> {
    [0, 1, 2, 4]
        .map(|d| {
            answer(
                &format!("{topic}{d}"),
                d,
                &[topic],
                &format!("{topic}{d}"),
                true,
            )
        })
        .to_vec()
}

fn topics(list: &[(&str, &str, &[&str])]) -> Vec<Topic> {
    list.iter()
        .map(|(id, area, below)| {
            serde_json::from_value(json!({"topicId": id, "name": format!("Name {id}"),
                "areaId": area, "prerequisites": below}))
            .unwrap()
        })
        .collect()
}

fn planned(id: &str, topic: &str, due: i64) -> Event {
    let mut e = event(
        id,
        due,
        json!({"topicIds": [topic], "refresher": {"refresherId": id, "topicId": topic,
            "reason": "REFRESHER_REASON_FADED", "minutes": 2, "status": "REFRESHER_STATUS_PLANNED"}}),
    );
    if let Some(learning_studio_core::proto::event::What::Refresher(r)) = &mut e.what {
        r.due = Some(timestamp(due));
    }
    e
}

fn ask(log: &[Event], topics: &[Topic], question: &str, now: i64, mut args: Value) -> Value {
    args["now"] = json!(now);
    args["nudges"] = json!(true);
    if args.get("lesson").is_none() {
        args["lesson"] = json!({"lectureId": "L2", "stepId": "s1"});
    }
    let history = History::new(log, topics, &Params::default());
    teach::ask(&history, question, args).unwrap()
}

#[test]
fn no_time_away_line_for_a_topic_used_today() {
    let all = topics(&[("t", "x", &[]), ("n", "x", &["t"])]);
    let mut log = vec![
        answer("a", 0, &["t"], "a", false),
        answer("b", 3, &["t"], "b", false),
    ];
    log.push(planned("r", "t", T0 + 3 * DAY));
    let args = json!({"lessonTopics": ["n"]});
    let weak = ask(&log, &all, "today", T0 + 3 * DAY + 100, args.clone());
    assert_eq!(weak["line"]["id"], "W1", "{weak}");
    let opening = ask(&log, &all, "opening", T0 + 3 * DAY + 100, args.clone());
    assert_eq!(opening["lines"][0]["id"], "W1", "{opening}");

    // Not weak, and used today: nothing to say about time.
    let mut log = known("t");
    log.push(planned("r", "t", T0 + 4 * DAY));
    let today = ask(&log, &all, "today", T0 + 4 * DAY + 100, args.clone());
    assert!(
        today["line"].is_null() && today["refresher"].is_null(),
        "{today}"
    );
}

#[test]
fn an_opening_says_one_thing_the_refresher_first() {
    let all = topics(&[("t", "x", &[]), ("m", "x", &[]), ("n", "y", &["t"])]);
    let mut log = known("t");
    log.push(answer("m1", 1, &["m"], "m1", false));
    log.push(answer("m2", 2, &["m"], "m2", false));
    log.push(planned("r", "t", T0 + 40 * DAY));
    let args = json!({"lessonTopics": ["n", "m"]});
    let found = ask(&log, &all, "opening", T0 + 40 * DAY, args);
    assert_eq!(found["lines"].as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found["lines"][0]["id"], "O1", "{found}");
    assert!(found["fluency"].is_null(), "{found}");
}

#[test]
fn every_subject_of_an_answer_is_looked_at() {
    let all = topics(&[("a", "x", &[]), ("b", "y", &[])]);
    let mut log: Vec<Event> = (0..6)
        .map(|i| answer(&format!("w{i}"), 0, &["b"], &format!("w{i}"), false))
        .collect();
    log.push(event(
        "d",
        T0,
        json!({"declared": {"areaId": "y", "level": "FLUENCY_FLUENT"}}),
    ));
    log.push(answer("q", 1, &["a", "b"], "q", false));
    let now = T0 + DAY + 100;
    let args = json!({"topics": ["a", "b"], "confidence": "CONFIDENCE_HIGH"});
    let before = ask(&log, &all, "beforeReveal", now, args);
    assert_eq!(before["areaId"], "y", "{before}");
    let after = ask(
        &log,
        &all,
        "afterAnswer",
        now,
        json!({"answerEventId": "q"}),
    );
    assert_eq!(after["line"]["id"], "M1", "{after}");
}

#[test]
fn before_this_is_said_once_a_lesson_for_a_topic() {
    let all = topics(&[("p", "x", &[]), ("n", "x", &["p"])]);
    let args =
        |step: &str| json!({"stepTopics": ["n"], "lesson": {"lectureId": "L2", "stepId": step}});
    let mut log = vec![];
    assert_eq!(ask(&log, &all, "step", T0, args("s1"))["beforeThis"], "p");
    log.push(event(
        "b",
        T0,
        json!({"topicIds": ["p"],
        "context": {"lectureId": "L2", "stepId": "s1"}, "told": {"lineId": "BeforeThis"}}),
    ));
    assert_eq!(ask(&log, &all, "step", T0, args("s1"))["beforeThis"], "p");
    assert!(ask(&log, &all, "step", T0, args("s2"))["beforeThis"].is_null());
}

#[test]
fn a_refresher_planned_just_after_the_clock_was_read_counts() {
    let all = topics(&[("t", "x", &[]), ("n", "x", &["t"])]);
    let mut log = known("t");
    let now = T0 + 40 * DAY;
    log.push(planned("r", "t", now + 40));
    let found = ask(&log, &all, "today", now, json!({"lessonTopics": ["n"]}));
    assert_eq!(found["line"]["id"], "A1", "{found}");
}

#[test]
fn no_check_first_without_a_check() {
    let all = topics(&[("t", "x", &[])]);
    let log = known("t");
    let now = T0 + 4 * DAY + 100;
    let without = ask(&log, &all, "step", now, json!({"stepTopics": ["t"]}));
    assert_eq!(without["checkFirst"], false, "{without}");
    assert!(without["line"].is_null(), "{without}");
    let with = ask(
        &log,
        &all,
        "step",
        now,
        json!({"stepTopics": ["t"], "hasCheck": true}),
    );
    assert_eq!(with["checkFirst"], true, "{with}");
}

#[test]
fn a_repeated_check_gives_no_verdict_and_a_run_gives_one() {
    let all = topics(&[("t", "x", &[])]);
    let now = T0 + 60 * DAY + 100;
    let after = |log: &[Event], id: &str, more: bool| {
        let args = json!({"answerEventId": id, "moreChecks": more,
            "lesson": {"lectureId": "L1"}});
        ask(log, &all, "afterAnswer", now, args)
    };
    let mut log = known("t");
    log.push(answer("r1", 60, &["t"], "c", false));
    let missed = after(&log, "r1", false);
    assert!(
        missed["line"].is_null() && missed["askAgain"] == true,
        "{missed}"
    );
    // The same check again, right under its own answer: not a verdict.
    log.push(answer("r1x", 60, &["t"], "c", true));
    let again = after(&log, "r1x", false);
    assert!(again["line"].is_null(), "{again}");

    // Another check decides.
    log.push(answer("r1xx", 60, &["t"], "d", false));
    assert_eq!(after(&log, "r1xx", false)["line"]["id"], "V3");

    let mut log = known("t");
    log.push(answer("r1", 60, &["t"], "c", true));
    assert!(after(&log, "r1", true)["line"].is_null());
    log.push(answer("r1x", 60, &["t"], "d", true));
    assert_eq!(after(&log, "r1x", false)["line"]["id"], "V1");

    let mut log = known("t");
    log.push(answer("r1", 60, &["t"], "c", true));
    log.push(answer("r1x", 60, &["t"], "d", false));
    assert_eq!(after(&log, "r1x", false)["line"]["id"], "V2");
}

#[test]
fn refresher_reasons_say_what_sets_them_apart() {
    let all = topics(&[("t", "x", &[]), ("u", "x", &[]), ("n", "x", &["t"])]);
    let mut log = known("t");
    log.extend(known("u"));
    let history = History::new(&log, &all, &Params::default());
    let found = history.propose_refreshers(&["n".into()], T0 + 60 * DAY);
    let texts: Vec<&str> = found.iter().map(|p| p.reasons[0].text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "the next lesson builds on it; last used 56 days ago; 4 of 4 answers right",
            "last used 56 days ago; 4 of 4 answers right",
        ]
    );
}

#[test]
fn erasing_takes_the_belief_lines_out_of_conversations() {
    let mut files = MemoryFiles::default();
    let path = "learner_repo/conversations/c/L1.jsonl";
    let line = |kind: &str, concept: &str, ts: &str| {
        let mut line = json!({"msg_id": kind, "ts": ts, "kind": kind, "text_md": "words"});
        if !concept.is_empty() {
            line["why_concept_id"] = json!(concept);
        }
        format!("{line}\n")
    };
    let old = "2026-09-01T00:00:00Z";
    let talk = line("ask", "t", old) + &line("reply", "", old);
    let (about_t, about_u) = (line("belief", "c.t", old), line("belief", "u", old));
    let subject = line("belief", "", old);
    files
        .write(
            "learner_repo/knowledge/topics.jsonl",
            "{\"topicId\":\"t\",\"name\":\"T\",\"concepts\":[{\"conceptId\":\"c.t\"}]}\n",
        )
        .unwrap();
    let all = format!("{talk}{about_t}{about_u}{subject}");
    files.write(path, &all).unwrap();
    erase::topic(&mut files, "t", T0).unwrap();
    assert_eq!(
        files.read(path).unwrap().unwrap(),
        format!("{talk}{about_u}")
    );

    // An old copy comes back; one said after the erasure stays.
    let later = line("belief", "t", "2027-10-01T00:00:00Z");
    files.write(path, &format!("{all}{later}")).unwrap();
    erase::sweep(&mut files).unwrap();
    assert!(files.read(path).unwrap().unwrap().contains("2027-10"));

    erase::all(&mut files, T0 + 400 * DAY).unwrap();
    assert_eq!(files.read(path).unwrap().unwrap(), talk);
}

#[test]
fn a_subject_is_never_named_by_its_id() {
    use learning_studio_core::topics::subject_name;
    let all = topics(&[("b", "tfm", &[]), ("a", "tfm", &[])]);
    assert_eq!(
        subject_name(&all, "tfm", Some("Transformers")),
        "Transformers"
    );
    assert_eq!(subject_name(&all, "tfm", None), "Name b and related topics");
    assert_eq!(subject_name(&all, "zz", None), "this subject");
}
