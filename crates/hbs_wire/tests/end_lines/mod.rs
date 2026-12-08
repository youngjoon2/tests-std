//! The record lines record version 2 widens for FX-ENG4 (`hbs_wire.md`, the FX-ENG4 section):
//! a test any end of the run left unrun, with that end's reason, and the `let` of a code
//! command's output (`command`) and of a copied name (`from`). The bytes are written by hand;
//! each is read to its typed event and the event written back to the same bytes. The shapes no
//! line has are refused by their member. Each test names its slip.

use hbs_record::{Event, EventBody, LetEvent, LetSource, LineValue, NotRunEvent, NotRunReason};
use hbs_schema::fixtures::{digest, name, step};
use hbs_schema::{ClockName, Nanos, Origin, ScopeSeg, Source, TimeInterval, UnitTable, Value};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};

const STEP: &str = r#""step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":15,"path":["file","test:1"]}"#;

fn at_line(line: u32, k: u32) -> hbs_schema::StepRef {
    step(&digest('7'), line, &[ScopeSeg::File, ScopeSeg::Test(k)])
}

/// The `not_run` line of each new reason, by hand. Catches another spelling of a reason, and a
/// reader that takes only `stopped` (the FX-STOP table).
#[test]
fn a_test_left_unrun_by_any_end_reads_and_writes_as_its_hand_bytes() {
    let units = UnitTable::product();
    for (reason, text) in [
        (NotRunReason::SafetyRequested, "safety_requested"),
        (NotRunReason::ControlLost, "control_lost"),
        (NotRunReason::PortLost, "port_lost"),
        (NotRunReason::IdleExpired, "idle_expired"),
        (NotRunReason::PauseExpired, "pause_expired"),
        (NotRunReason::SafePlanUnstored, "safe_plan_unstored"),
        (NotRunReason::Suspended, "suspended"),
        (NotRunReason::IdentityMismatch, "identity_mismatch"),
        (NotRunReason::RunError, "run_error"),
    ] {
        let line = format!(
            r#"{{"k":"not_run","n":9,"step":{{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":20,"path":["file","test:2"]}},"title":"Output is off","reason":"{text}","source":"bench"}}"#
        );
        let event = Event {
            n: 9,
            source: Source::Bench,
            body: EventBody::NotRun(NotRunEvent {
                step: at_line(20, 2),
                title: "Output is off".to_owned(),
                reason,
            }),
            redacted: None,
        };
        let read = decode_line(&line, &units).unwrap();
        assert_eq!(read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty());
        assert_eq!(encode_line(&event, &units).unwrap(), line);
    }
}

/// `let s = call demo.spin_sample …` and `let w = $s`: the `command` object (the id as the
/// `command_value` line spells it, the output) and the `from` name in the place of `reading`;
/// a copy of a name without an origin (a loop variable) has none, and no time. Catches a member
/// left out or reordered, the source written as a reading, an origin invented for a copy.
#[test]
fn the_let_of_a_command_output_and_of_a_copy_read_and_write_as_their_hand_bytes() {
    let units = UnitTable::product();
    let cases = [
        (
            format!(
                r#"{{"k":"let","n":4,{STEP},"name":"s","command":{{"id":"demo.spin_sample@1","output":"speed"}},"value":{{"value":"7","as":"int"}},"origin":"acknowledged","evidence":[3,5],"clock":"engine","source":"bench"}}"#
            ),
            LetEvent {
                step: at_line(15, 1),
                name: name("s"),
                source: LetSource::Command {
                    command: "demo.spin_sample@1".to_owned(),
                    output: name("speed"),
                },
                value: LineValue::Known(Value::Int(7)),
                origin: Some(Origin::Acknowledged),
                computed_from: None,
                evidence: Some(TimeInterval {
                    earliest: Some(Nanos(3)),
                    latest: Nanos(5),
                }),
                clock: Some(ClockName::Engine),
            },
        ),
        (
            format!(
                r#"{{"k":"let","n":4,{STEP},"name":"w","from":"s","value":{{"value":"7","as":"int"}},"origin":"acknowledged","source":"bench"}}"#
            ),
            LetEvent {
                step: at_line(15, 1),
                name: name("w"),
                source: LetSource::From(name("s")),
                value: LineValue::Known(Value::Int(7)),
                origin: Some(Origin::Acknowledged),
                computed_from: None,
                evidence: None,
                clock: None,
            },
        ),
        (
            format!(
                r#"{{"k":"let","n":4,{STEP},"name":"l","from":"level","value":{{"value":"7","as":"int"}},"source":"bench"}}"#
            ),
            LetEvent {
                step: at_line(15, 1),
                name: name("l"),
                source: LetSource::From(name("level")),
                value: LineValue::Known(Value::Int(7)),
                origin: None,
                computed_from: None,
                evidence: None,
                clock: None,
            },
        ),
    ];
    for (line, binding) in cases {
        let event = Event {
            n: 4,
            source: Source::Bench,
            body: EventBody::Let(binding),
            redacted: None,
        };
        let read = decode_line(&line, &units).unwrap();
        assert_eq!(read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty(), "{line}");
        assert_eq!(encode_line(&event, &units).unwrap(), line);
    }
}

/// The shapes no `let` line has: no source, two sources, a reading or a command output without
/// an origin, a `from` that is no name (`$s`), a command without its output. Catches a reader
/// that takes a line that is no line, or picks one of two sources, and a writer that leaves
/// out the origin of a measured value.
#[test]
fn a_let_without_one_source_or_without_its_origin_is_refused() {
    let units = UnitTable::product();
    let value = r#""value":{"value":"7","as":"int"}"#;
    for (members, error) in [
        (
            format!(r#""name":"s",{value},"origin":"measured""#),
            WireError::Missing { field: "reading" },
        ),
        (
            format!(
                r#""name":"s","reading":"main.voltage","from":"v",{value},"origin":"measured""#
            ),
            WireError::WrongType { field: "from" },
        ),
        (
            format!(
                r#""name":"s","reading":"main.voltage","command":{{"id":"x","output":"y"}},{value},"origin":"measured""#
            ),
            WireError::WrongType { field: "command" },
        ),
        (
            format!(r#""name":"s","reading":"main.voltage",{value}"#),
            WireError::Missing { field: "origin" },
        ),
        (
            format!(r#""name":"s","command":{{"id":"x","output":"y"}},{value}"#),
            WireError::Missing { field: "origin" },
        ),
        (
            format!(r#""name":"s","from":"$v",{value}"#),
            WireError::WrongType { field: "from" },
        ),
        (
            format!(r#""name":"s","command":{{"id":"x"}},{value},"origin":"measured""#),
            WireError::Missing { field: "output" },
        ),
    ] {
        let line = format!(r#"{{"k":"let","n":4,{STEP},{members},"source":"bench"}}"#);
        assert_eq!(
            decode_line(&line, &units).map(|read| read.value),
            Err(error),
            "{line}"
        );
    }
    let measured = Event {
        n: 4,
        source: Source::Bench,
        body: EventBody::Let(LetEvent {
            step: at_line(15, 1),
            name: name("s"),
            source: LetSource::Command {
                command: "demo.spin_sample@1".to_owned(),
                output: name("speed"),
            },
            value: LineValue::Known(Value::Int(7)),
            origin: None,
            computed_from: None,
            evidence: None,
            clock: None,
        }),
        redacted: None,
    };
    assert!(matches!(
        encode_line(&measured, &units),
        Err(WireError::Unencodable { .. })
    ));
}
