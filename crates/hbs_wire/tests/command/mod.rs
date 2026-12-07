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

/// The bodies of bundle D as package CALC-N1 widens it (`hbs_wire.md`, "P2-C"):
/// `fixtures/s11/calc/variants.lines`, one body per line, by hand.
const VARIANTS: &str = include_str!("../../../../fixtures/s11/calc/variants.lines");

/// `fixtures/s11/calc/calc.transcript`: a computed difference and a failed ratio, by hand.
const CALC: &str = include_str!("../../../../fixtures/s11/calc/calc.transcript");

/// The lines of the variants after their format line.
fn variant_lines() -> Vec<&'static str> {
    let mut lines = VARIANTS.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 bundle D"));
    let lines: Vec<&str> = lines.collect();
    assert_eq!(lines.len(), 10, "{lines:?}");
    lines
}

fn raw(text: &str) -> Box<serde_json::value::RawValue> {
    serde_json::value::RawValue::from_string(text.to_owned())
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// The five results a computed command may give (a quantity, an integer, a truth value, a word,
/// and a failure with its reason) read as the hand bytes say and are written back byte for
/// byte: a computed output has no time and no clock, a failure its `detail`. The slips: a
/// computed output read as an observed one (it has no `t`), a lost `as`, a detail dropped or
/// moved before `outputs`, an output written with a time.
#[test]
fn the_computed_results_of_the_variants_read_and_write_their_bytes() {
    use hbs_wire::Known;
    use hbs_wire::command::{CommandOutput, Finished};
    use hbs_wire::device::{Body, Outcome, ValueKind};

    let lines = variant_lines();
    let mut read = Vec::new();
    for line in &lines[..5] {
        let decoded = Finished::decode(&raw(line)).unwrap();
        assert!(decoded.unknown_fields.is_empty(), "{line}");
        assert_eq!(decoded.value.encode().unwrap().get(), *line);
        read.push(decoded.value);
    }
    let computed = |finished: &Finished| match finished.outputs.as_slice() {
        [(name, CommandOutput::Computed(value))] if name == "value" => value.clone(),
        other => panic!("not one computed output: {other:?}"),
    };
    let quantity = computed(&read[0]);
    assert_eq!(
        (
            quantity.value.get(),
            quantity.unit.as_deref(),
            &quantity.kind
        ),
        ("\"0.1\"", Some("V"), &None)
    );
    let int = computed(&read[1]);
    assert_eq!(
        (int.value.get(), int.unit.as_deref(), &int.kind),
        ("\"10\"", None, &Some(Known::Known(ValueKind::Int)))
    );
    let flag = computed(&read[2]);
    assert_eq!(
        (flag.value.get(), &flag.kind),
        ("true", &Some(Known::Known(ValueKind::Bool)))
    );
    let word = computed(&read[3]);
    assert_eq!(
        (word.value.get(), word.unit.as_deref(), &word.kind),
        ("\"dec\"", None, &None)
    );
    for done in &read[..4] {
        assert_eq!(done.outcome, Known::Known(Outcome::Done));
        assert_eq!(done.detail, None);
    }
    assert_eq!(read[4].outcome, Known::Known(Outcome::Failed));
    assert!(read[4].outputs.is_empty());
    assert_eq!(read[4].detail.as_deref(), Some("no_capture"));
}

/// The three shapes the host does not understand (`hbs_wire.md`, "P2-C", rule 1): a computed
/// output with a time and a clock, an observed output without them, a `done` result with a
/// `detail`. Each is refused as a whole, naming the member; written, the last is refused too.
/// The slips: a computed value taken with a device time, an observed value taken without one,
/// a failure's reason on a success.
#[test]
fn the_refused_shapes_of_the_variants_are_not_understood() {
    use hbs_wire::command::{CommandOutput, ComputedValue, Finished};
    use hbs_wire::device::{Body, Outcome};
    use hbs_wire::{Known, WireError};

    let lines = variant_lines();
    for (line, field) in [(lines[5], "t"), (lines[6], "t"), (lines[7], "detail")] {
        match Finished::decode(&raw(line)) {
            Err(WireError::WrongType { field: named } | WireError::Missing { field: named }) => {
                assert_eq!(named, field, "{line}")
            }
            other => panic!("{line}: {other:?}"),
        }
    }
    let success_with_reason = Finished {
        outcome: Known::Known(Outcome::Done),
        outputs: vec![(
            "value".to_owned(),
            CommandOutput::Computed(ComputedValue {
                value: hbs_wire::RawJson::new(raw("\"0.1\"")),
                unit: Some("V".to_owned()),
                kind: None,
            }),
        )],
        detail: Some("no_capture".to_owned()),
        artifacts: None,
    };
    assert!(success_with_reason.encode().is_err());
}

/// A computed command's callback and the host's refusal of it (`hbs_wire.md`, "P2-C", rule 3):
/// the callback is an ordinary `host.invoke`, and the refusal is the error `rejected` whose
/// detail is `computed_command`, byte for byte. The slip: another word or kind for the refusal.
#[test]
fn the_refusal_of_a_computed_commands_callback_has_its_bytes() {
    use hbs_wire::Known;
    use hbs_wire::command::{CALLBACK_REFUSED_COMPUTED, Invoke, Method};
    use hbs_wire::device::{Body, ErrorData, ErrorKind, ErrorObject};

    let lines = variant_lines();
    let callback: serde_json::Value = serde_json::from_str(lines[8]).unwrap();
    assert_eq!(callback["method"], Method::Invoke.as_str());
    let params = serde_json::to_string(&callback["params"]).unwrap();
    let invoke = Invoke::decode(&raw(&params)).unwrap();
    assert_eq!(invoke.value.parent, "rpc:2");
    let refusal = ErrorObject {
        code: ErrorKind::Rejected.code(),
        message: ErrorKind::Rejected.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(ErrorKind::Rejected),
            detail: Some(CALLBACK_REFUSED_COMPUTED.to_owned()),
        },
    };
    let encoded = refusal.encode().unwrap();
    let expected = format!(
        "{{\"error\":{},\"id\":\"rpc:1\",\"jsonrpc\":\"2.0\"}}",
        encoded.get()
    );
    assert_eq!(lines[9], expected);
    let answer: serde_json::Value = serde_json::from_str(lines[9]).unwrap();
    assert_eq!(answer["id"], callback["id"]);
}

/// The hand transcript of a computed difference and a failed ratio: every request and result
/// body reads and is written back byte for byte (the masked `@HASH@` and version `*` stay as
/// written). The slips: a computed result that does not survive the codec, a failure's detail
/// lost, a request of the run changed by the widening.
#[test]
fn the_calc_transcript_bodies_read_and_write_their_bytes() {
    use hbs_wire::command::{CommandOutput, Finished, Run};
    use hbs_wire::device::{Body, Initialize, Initialized};
    use serde_json::value::RawValue;

    fn check<T: Body>(raw: &RawValue) -> T {
        let decoded = T::decode(raw).unwrap();
        assert!(decoded.unknown_fields.is_empty(), "{}", raw.get());
        assert_eq!(decoded.value.encode().unwrap().get(), raw.get());
        decoded.value
    }
    let mut lines = CALC.lines();
    assert!(lines.next().unwrap().starts_with("hbs-transcript 1 "));
    let mut finished = Vec::new();
    for (index, line) in lines.enumerate() {
        let (_, frame) = line.split_once(' ').unwrap();
        let envelope: std::collections::BTreeMap<String, Box<RawValue>> =
            serde_json::from_str(frame).unwrap();
        match index {
            0 => drop(check::<Initialize>(&envelope["params"])),
            1 => drop(check::<Initialized>(&envelope["result"])),
            2 | 4 => drop(check::<Run>(&envelope["params"])),
            3 | 5 => finished.push(check::<Finished>(&envelope["result"])),
            _ => panic!("unexpected transcript line {index}"),
        }
    }
    assert!(matches!(
        finished[0].outputs.as_slice(),
        [(_, CommandOutput::Computed(_))]
    ));
    assert_eq!(finished[1].detail.as_deref(), Some("division_by_zero"));
}
