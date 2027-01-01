//! The JSON on disk is the proto JSON shape, and newer files still load.

use learning_studio_core::proto::{Confidence, Event, event::What};

const LINE: &str = r#"{"eventId":"01JGHT0000000000000000000A","at":"2027-01-01T15:00:00+00:00","source":{"deviceId":"ipad","client":"app"},"topicIds":["jacobian-matrix"],"answer":{"checkId":"q1","confidence":"CONFIDENCE_HIGH","attempt":1}}"#;

#[test]
fn an_event_survives_a_round_trip() {
    let event: Event = serde_json::from_str(LINE).unwrap();
    let Some(What::Answer(answer)) = &event.what else {
        panic!("not an answer")
    };
    assert!(!answer.correct);
    assert_eq!(answer.expected_recall, None);
    assert_eq!(answer.confidence(), Confidence::High);
    assert_eq!(serde_json::to_string(&event).unwrap(), LINE);
}

#[test]
fn unknown_fields_are_accepted() {
    let newer = LINE.replacen('{', r#"{"mood":"curious","#, 1);
    let event: Event = serde_json::from_str(&newer).unwrap();
    assert_eq!(event.topic_ids, ["jacobian-matrix"]);
}
