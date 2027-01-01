//! The scripted learners in `vectors/teaching/`: what the app and the plugin must say.

use learning_studio_core::context;
use learning_studio_core::proto::{Event, Topic, event::What};
use learning_studio_core::rules::{History, Params, teach};
use learning_studio_core::time::DAY;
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
