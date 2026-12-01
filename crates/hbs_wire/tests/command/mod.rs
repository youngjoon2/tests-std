use hbs_wire::command::Method;
use hbs_wire::device::Direction;
use serde_json::Value;

const DIALOGUE: &str = include_str!("../../../../fixtures/s5/control/command.transcript");

#[test]
fn opposite_request_ids_can_overlap_and_every_callback_names_its_enclosing_command() {
    let mut lines = DIALOGUE.lines();
    assert_eq!(lines.next(), Some("hbs-transcript 1 bundle D"));
    let frames: Vec<_> = lines
        .map(|line| {
            let (way, json) = line.split_once(' ').unwrap();
            (way, serde_json::from_str::<Value>(json).unwrap())
        })
        .collect();
    assert_eq!(frames.len(), 10);
    for (i, expected) in [
        (0, Method::Run),
        (1, Method::Invoke),
        (3, Method::Wait),
        (5, Method::Record),
        (8, Method::Invoke),
    ] {
        let (way, frame) = &frames[i];
        assert_eq!(
            Method::parse(frame["method"].as_str().unwrap()),
            Some(expected)
        );
        assert_eq!(
            expected.direction(),
            if *way == ">" {
                Direction::HostToAdapter
            } else {
                Direction::AdapterToHost
            }
        );
        if i > 0 {
            assert_eq!(frame["params"]["parent"], frames[0].1["id"]);
            assert_eq!(frame["id"], frames[i + 1].1["id"]);
        }
    }
    assert_eq!(frames[0].1["id"], frames[3].1["id"]);
    assert_eq!(frames[0].1["id"], frames[7].1["id"]);
    assert_eq!(frames[0].1["params"]["roles"]["fan"], "cooler");
    assert_eq!(
        frames[2].1["result"]["values"]["speed"],
        frames[7].1["result"]["outputs"]["speed"]
    );
    assert_eq!(frames[9].1["error"]["data"]["kind"], "rejected");
}

#[test]
fn every_request_result_and_error_matches_the_hand_written_body_bytes() {
    use hbs_wire::{
        command::*,
        device::{Body, Empty, ErrorObject, Invoked},
    };
    use serde_json::value::RawValue;
    fn check<T: Body>(raw: &RawValue) {
        let decoded = T::decode(raw).unwrap();
        assert!(decoded.unknown_fields.is_empty());
        assert_eq!(decoded.value.encode().unwrap().get(), raw.get());
    }
    for (index, line) in DIALOGUE.lines().skip(1).enumerate() {
        let (_, frame) = line.split_once(' ').unwrap();
        let envelope: std::collections::BTreeMap<String, Box<RawValue>> =
            serde_json::from_str(frame).unwrap();
        match index {
            0 => check::<Run>(&envelope["params"]),
            1 | 8 => check::<Invoke>(&envelope["params"]),
            2 => check::<Invoked>(&envelope["result"]),
            3 => check::<Wait>(&envelope["params"]),
            4 | 6 => check::<Empty>(&envelope["result"]),
            5 => check::<Record>(&envelope["params"]),
            7 => check::<Finished>(&envelope["result"]),
            9 => check::<ErrorObject>(&envelope["error"]),
            _ => panic!("unexpected transcript member"),
        }
    }
}

#[test]
fn missing_parent_duplicate_role_and_zero_deadline_are_refused_and_unknown_fields_retained() {
    use hbs_wire::{
        command::{Invoke, Run},
        device::Body,
    };
    use serde_json::value::RawValue;
    fn raw(text: &str) -> Box<RawValue> {
        RawValue::from_string(text.into()).unwrap()
    }
    assert!(Invoke::decode(&raw(r#"{"role":"fan","member":"speed","args":{}}"#)).is_err());
    assert!(
        Run::decode(&raw(
            r#"{"command":"example","args":{},"roles":{"a":"one","a":"two"},"deadline_ms":1}"#
        ))
        .is_err()
    );
    let zero = r#"{"command":"example","args":{},"roles":{},"deadline_ms":0}"#;
    assert!(Run::decode(&raw(zero)).is_err());
    let mut value = Run::decode(&raw(&zero.replace(":0}", ":1}")))
        .unwrap()
        .value;
    value.deadline_ms = 0;
    assert!(value.encode().is_err());
    let req = Invoke::decode(&raw(
        r#"{"parent":"p","role":"fan","member":"speed","args":{},"extra":true}"#,
    ))
    .unwrap();
    assert_eq!(req.unknown_fields, ["extra"]);
}

/// Contract change P2-C (`hbs_wire.md`, "P2-C"): a computed output holds the parts of its
/// value's spelling and no time or clock, and the refusal of a computed command's callback has
/// the contract's detail. Catches a renamed refusal spelling and a computed output that is
/// built as an observed one (the two kinds must stay apart).
#[test]
fn the_computed_output_types_hold_their_parts() {
    use hbs_wire::RawJson;
    use hbs_wire::command::{CALLBACK_REFUSED_COMPUTED, CommandOutput, ComputedValue};

    let raw = serde_json::value::RawValue::from_string("\"0.1\"".to_owned()).unwrap();
    let value = ComputedValue {
        value: RawJson::new(raw),
        unit: Some("V".to_owned()),
        kind: None,
    };
    assert_eq!(value.value.get(), "\"0.1\"");
    let output = CommandOutput::Computed(value.clone());
    assert!(matches!(&output, CommandOutput::Computed(held) if *held == value));
    assert!(!matches!(output, CommandOutput::Observed(_)));
    assert_eq!(CALLBACK_REFUSED_COMPUTED, "computed_command");
}
