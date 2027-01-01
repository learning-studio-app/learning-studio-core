//! The vectors in `vectors/`, and the edges of the rules.

use learning_studio_core::proto::{
    Context, Event, NudgeKind, RefresherReason, RefresherStatus, Topic, TopicState,
};
use learning_studio_core::rules::{
    Beliefs, Params, Verdict, allowed_nudge, backlog, beliefs, expected_recall, offer_refresher,
    propose_refreshers, returning,
};
use learning_studio_core::time::{DAY, Millis, event_time};
use serde::Deserialize;
use serde_json::{Map, Value, json};

const VECTORS: [&str; 6] = [
    include_str!("../../../vectors/jacobian.json"),
    include_str!("../../../vectors/overconfident.json"),
    include_str!("../../../vectors/underconfident.json"),
    include_str!("../../../vectors/fast-fading.json"),
    include_str!("../../../vectors/three-years.json"),
    include_str!("../../../vectors/never-settled.json"),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Vector {
    now: String,
    next_lesson: Vec<String>,
    topics: Vec<Topic>,
    events: Vec<Event>,
    expected: Value,
}

fn millis(rfc3339: &str) -> Millis {
    let event: Event = serde_json::from_value(json!({ "at": rfc3339 })).unwrap();
    event_time(&event).unwrap()
}

fn round4(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

/// The output in the shape of a vector's `expected`.
fn actual(v: &Vector, events: &[Event]) -> Value {
    let (now, params) = (millis(&v.now), Params::default());
    let found = beliefs(events, &v.topics, now, &params);
    let mut topics = Map::new();
    let mut verdicts = Map::new();
    for b in &found.topics {
        let fading = b.fading.as_ref().unwrap();
        let expected_by = serde_json::to_value(fading.expected_by.as_ref().unwrap()).unwrap();
        topics.insert(
            b.topic_id.clone(),
            json!({
                "mastery": b.mastery,
                "recallNow": b.recall_now,
                "state": serde_json::to_value(b.state()).unwrap(),
                "stabilityDays": fading.stability_days,
                "pace": round4(fading.pace),
                "recalls": fading.recalls,
                "expectedBy": &expected_by.as_str().unwrap()[..10],
            }),
        );
        let verdict = returning(events, &v.topics, &b.topic_id, now, &params);
        verdicts.insert(b.topic_id.clone(), json!(verdict.map(|r| r.verdict)));
    }
    let areas: Map<String, Value> = found
        .areas
        .iter()
        .map(|a| {
            let c = &a.calibration;
            let area = json!({
                "sure": c.sure, "sureWrong": c.sure_wrong,
                "unsure": c.unsure, "unsureRight": c.unsure_right,
                "overconfident": a.overconfident,
                "underconfident": a.underconfident,
                "declared": a.declared,
                "shown": a.shown,
                "pace": a.pace,
                "recalls": a.recalls,
            });
            (a.area_id.clone(), area)
        })
        .collect();
    let proposals: Vec<Value> = propose_refreshers(events, &v.topics, &v.next_lesson, now, &params)
        .iter()
        .map(|p| json!([p.topic_id, p.reason]))
        .collect();
    json!({
        "topics": topics,
        "areas": areas,
        "verdicts": verdicts,
        "proposals": proposals,
        "helps": found.helps.iter().map(|h| &h.kind).collect::<Vec<_>>(),
        "mixUps": found.mix_ups.iter().map(|m| &m.topic_id).collect::<Vec<_>>(),
    })
}

/// Every key a vector lists must match; objects may hold more.
fn check(expected: &Value, actual: &Value, path: &str) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                check(value, &actual[key], &format!("{path}.{key}"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn the_vectors_hold_in_any_order_and_with_duplicates() {
    for text in VECTORS {
        let v: Vector = serde_json::from_str(text).unwrap();
        let name = v.events[0].event_id.clone();
        check(&v.expected, &actual(&v, &v.events), &name);

        let mut shuffled: Vec<Event> = v.events.iter().rev().cloned().collect();
        shuffled.extend(v.events.iter().step_by(2).cloned());
        check(&v.expected, &actual(&v, &shuffled), &name);
    }
}

// ---------------------------------------------------------------- edges

const NOON: Millis = 1_798_804_800_000; // 2027-01-01T12:00:00Z

fn event(id: &str, at: Millis, mut body: Value) -> Event {
    let map = body.as_object_mut().unwrap();
    let time = rfc3339(at);
    map.insert("eventId".into(), json!(id));
    map.insert("at".into(), json!(time));
    map.entry("topicIds").or_insert(json!(["t"]));
    serde_json::from_value(body).unwrap()
}

/// For a time within a few years of `NOON`, to the second.
fn rfc3339(at: Millis) -> String {
    let seconds = at.div_euclid(1000);
    let (mut day, second) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let mut year = 1970;
    let length = |y: i64| if y % 4 == 0 { 366 } else { 365 };
    while day >= length(year) {
        day -= length(year);
        year += 1;
    }
    let feb = length(year) - 337;
    let months = [31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut month = 0;
    while day >= months[month] {
        day -= months[month];
        month += 1;
    }
    format!(
        "{year}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        month + 1,
        day + 1,
        second / 3600,
        second / 60 % 60,
        second % 60
    )
}

fn answer(id: &str, day: i64, correct: bool, confidence: &str) -> Event {
    let confidence = format!("CONFIDENCE_{confidence}");
    let body = json!({"answer": {"correct": correct, "confidence": confidence, "attempt": 1}});
    event(id, NOON + day * DAY, body)
}

fn all(events: &[Event], now: Millis) -> Beliefs {
    beliefs(events, &[], now, &Params::default())
}

fn topics(area: &str, ids: &[&str]) -> Vec<Topic> {
    ids.iter()
        .map(|id| Topic {
            topic_id: id.to_string(),
            area_id: area.to_string(),
            ..Topic::default()
        })
        .collect()
}

#[test]
fn no_events_no_claims() {
    let found = all(&[], NOON);
    assert!(found.topics.is_empty() && found.areas.is_empty());
    assert!(found.helps.is_empty() && found.mix_ups.is_empty());
    let params = Params::default();
    assert_eq!(expected_recall(&[], &[], "t", NOON, &params), None);
    assert_eq!(returning(&[], &[], "t", NOON, &params), None);
    assert!(propose_refreshers(&[], &[], &[], NOON, &params).is_empty());
    assert!(backlog(&[]).is_empty());
}

#[test]
fn an_unanswered_topic_has_the_prior_and_no_recall() {
    let asked = event("1", NOON, json!({"question": {"text": "?"}}));
    let found = all(&[asked], NOON);
    let b = &found.topics[0];
    assert_eq!((b.mastery, b.recall_now), (0.3, None));
    assert_eq!(b.state(), TopicState::Unspecified);
    assert!(b.fading.is_none());
}

#[test]
fn an_event_without_a_time_or_id_is_ignored() {
    let mut no_time = answer("1", 0, true, "HIGH");
    no_time.at = None;
    let no_id = answer("", 0, true, "HIGH");
    assert!(all(&[no_time, no_id], NOON).topics.is_empty());
}

#[test]
fn a_correction_sets_earlier_evidence_aside() {
    let events = [
        answer("1", 0, false, "HIGH"),
        answer("2", 1, false, "HIGH"),
        event(
            "3",
            NOON + 2 * DAY,
            json!({"correction": {"claim": "shaky"}}),
        ),
        answer("4", 3, true, "MEDIUM"),
    ];
    let found = all(&events, NOON + 3 * DAY);
    assert_eq!(found.topics[0].mastery, 0.51);
    assert!(found.mix_ups.is_empty());
    let cited: Vec<&String> = found.topics[0]
        .reasons
        .iter()
        .flat_map(|r| &r.event_ids)
        .collect();
    assert_eq!(cited, ["4", "3"]);
}

/// Three right answers on separate days: strong, mastery above 0.8.
fn known() -> Vec<Event> {
    [0, 2, 7]
        .iter()
        .map(|&d| answer(&format!("k{d}"), d, true, "HIGH"))
        .collect()
}

#[test]
fn fading_starts_just_after_expected_by() {
    let events = known();
    let by = all(&events, NOON + 7 * DAY).topics[0]
        .fading
        .and_then(|f| f.expected_by)
        .map(|t| t.seconds * 1000)
        .unwrap();
    let state = |now| all(&events, now).topics[0].state();
    assert_eq!(state(by - DAY / 24), TopicState::Strong);
    assert_eq!(state(by + DAY / 24), TopicState::Fading);
}

#[test]
fn thirty_days_without_use_is_a_return() {
    let events = known();
    let params = Params::default();
    let at = |now| returning(&events, &[], "t", now, &params).map(|r| r.verdict);
    let last = NOON + 7 * DAY;
    assert_eq!(at(last + 30 * DAY - 1), None);
    assert_eq!(at(last + 30 * DAY), Some(Verdict::CheckFirst));
}

#[test]
fn one_miss_after_a_break_is_not_yet_lost() {
    let mut events = known();
    events.push(answer("back", 100, false, "MEDIUM"));
    let params = Params::default();
    let now = NOON + 100 * DAY;
    let verdict = returning(&events, &[], "t", now, &params).unwrap();
    assert_eq!(verdict.verdict, Verdict::Faded);
    assert_eq!(verdict.reasons[0].event_ids, ["k7", "back"]);
}

#[test]
fn calibration_counts_at_its_thresholds() {
    let topics = topics("a", &["t"]);
    let flags = |confidence: &str, right: usize, wrong: usize| {
        let events: Vec<Event> = (0..right + wrong)
            .map(|i| answer(&i.to_string(), 0, i < right, confidence))
            .collect();
        let found = beliefs(&events, &topics, NOON, &Params::default());
        (found.areas[0].overconfident, found.areas[0].underconfident)
    };
    assert_eq!(flags("HIGH", 3, 2), (true, false));
    assert_eq!(flags("HIGH", 4, 1), (false, false));
    assert_eq!(flags("HIGH", 0, 4), (false, false));
    assert_eq!(flags("LOW", 6, 2), (false, true));
    assert_eq!(flags("LOW", 5, 2), (false, false));
}

#[test]
fn pace_waits_for_twenty_recalls() {
    let topics = topics("a", &["t"]);
    let pace = |recalls: i64| {
        let events: Vec<Event> = (0..=recalls)
            .map(|d| answer(&format!("{d:02}"), d * 3, d % 3 != 2, "MEDIUM"))
            .collect();
        let found = beliefs(&events, &topics, NOON + 100 * DAY, &Params::default());
        (found.areas[0].recalls, found.areas[0].pace)
    };
    assert_eq!(pace(19), (19, 1.0));
    let (recalls, value) = pace(20);
    assert_eq!(recalls, 20);
    assert!(value < 1.0, "{value}");
}

#[test]
fn cued_answers_and_second_tries_are_not_recalls() {
    let cued = json!({"answer": {"correct": true, "attempt": 1, "cued": true}});
    let again = json!({"answer": {"correct": true, "attempt": 2}});
    let events = [
        answer("1", 0, true, "MEDIUM"),
        event("2", NOON + DAY, cued),
        event("3", NOON + 2 * DAY, again),
    ];
    let b = &all(&events, NOON + 2 * DAY).topics[0];
    let fading = b.fading.as_ref().unwrap();
    assert_eq!((fading.recalls, fading.stability_days), (0, 3.173));
    assert_eq!(b.mastery, 0.7599);
}

fn refresher(id: &str, at: Millis, status: RefresherStatus, lecture: &str) -> Event {
    let body = json!({
        "context": {"lectureId": lecture},
        "refresher": {
            "refresherId": id,
            "topicId": "t",
            "reason": RefresherReason::Faded,
            "status": status,
            "due": rfc3339(NOON),
        },
    });
    event(&format!("{id}-{at}"), at, body)
}

#[test]
fn the_backlog_holds_one_open_refresher_and_respects_dismissal() {
    let mut events = known();
    let now = NOON + 500 * DAY;
    let params = Params::default();
    let proposed = |events: &[Event], now| propose_refreshers(events, &[], &[], now, &params).len();
    assert_eq!(proposed(&events, now), 1);

    events.push(refresher("r", now, RefresherStatus::Planned, "l1"));
    assert_eq!(proposed(&events, now), 0);

    events.push(refresher("r", now + 1000, RefresherStatus::Dismissed, "l1"));
    assert_eq!(backlog(&events).len(), 1);
    assert_eq!(backlog(&events)[0].status(), RefresherStatus::Dismissed);
    assert_eq!(proposed(&events, now + 30 * DAY), 0);
    assert_eq!(proposed(&events, now + 30 * DAY + 1000), 1);
}

#[test]
fn a_lesson_offers_one_refresher() {
    let lesson = |id: &str| Context {
        lecture_id: id.into(),
        ..Context::default()
    };
    let mut events = vec![
        refresher("a", NOON, RefresherStatus::Planned, ""),
        refresher("b", NOON, RefresherStatus::Planned, ""),
    ];
    let offered = offer_refresher(&events, &lesson("l1"), NOON).unwrap();
    assert_eq!(offered.refresher_id, "a");
    assert_eq!(offer_refresher(&events, &lesson("l1"), NOON - 1), None);

    events.push(refresher("a", NOON + 1000, RefresherStatus::Done, "l1"));
    assert_eq!(offer_refresher(&events, &lesson("l1"), NOON + 2000), None);
    let next = offer_refresher(&events, &lesson("l2"), NOON + 2000).unwrap();
    assert_eq!(next.refresher_id, "b");
}

#[test]
fn an_ignored_nudge_is_dropped_and_a_lesson_gets_one() {
    let nudge = |i: usize, response: &str| {
        let body = json!({
            "context": {"lectureId": format!("l{i}")},
            "nudge": {"kind": "NUDGE_KIND_PLAN", "response": response},
        });
        event(&i.to_string(), NOON, body)
    };
    let lesson = |id: &str| Context {
        lecture_id: id.into(),
        ..Context::default()
    };
    let params = Params::default();
    let allowed =
        |events: &[Event], at: &str| allowed_nudge(events, &lesson(at), NudgeKind::Plan, &params);
    let mut events: Vec<Event> = (0..4).map(|i| nudge(i, "NUDGE_RESPONSE_IGNORED")).collect();
    assert!(allowed(&events, "new"));
    assert!(!allowed(&events, "l0"));

    // Exactly 20% taken is not under 20%.
    events.push(nudge(4, "NUDGE_RESPONSE_TAKEN"));
    assert!(allowed(&events, "new"));
    events.push(nudge(5, "NUDGE_RESPONSE_DECLINED"));
    assert!(!allowed(&events, "new"));
}

#[test]
fn saved_beliefs_load_again_and_show_their_age() {
    let events = known();
    let found = all(&events, NOON + 8 * DAY);
    let text = serde_json::to_string(&found).unwrap();
    let mut loaded: Beliefs = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded, found);
    assert!(loaded.is_current());
    loaded.version += 1;
    assert!(!loaded.is_current());
}
