//! The record lines of version 2 (FX-STOP, `hbs_wire.md` FX-STOP section): a person's stop,
//! a test the stop left unrun, and the control loss of a wrong control line. The bytes are
//! written by hand; each is read to its typed event and the event written back to the same
//! bytes. The shapes no line has are refused by their member. Each test names its slip.

use hbs_record::{
    ControlLoss, ControlLostEvent, Event, EventBody, NotRunEvent, NotRunReason, StopEvent, StopKind,
};
use hbs_schema::fixtures::{digest, step};
use hbs_schema::{ClockName, Nanos, ScopeSeg, Source, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};

const STOP: &str = r#"{"k":"stop","n":7,"kind":"stop","step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":12,"path":["file","test:1"]},"at":5,"clock":"virtual","source":"simulated"}"#;
const SECOND: &str =
    r#"{"k":"stop","n":8,"kind":"second_stop","at":9,"clock":"virtual","source":"simulated"}"#;
const NOT_RUN: &str = r#"{"k":"not_run","n":9,"step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":20,"path":["file","test:2"]},"title":"Output is off","reason":"stopped","source":"simulated"}"#;
const PROTOCOL_FAULT: &str = r#"{"k":"control_lost","n":10,"reason":"protocol_fault","at":9,"clock":"engine","source":"bench"}"#;

fn events() -> Vec<Event> {
    let file = digest('7');
    vec![
        Event {
            n: 7,
            source: Source::Simulated,
            body: EventBody::Stop(StopEvent {
                kind: StopKind::Stop,
                step: Some(step(&file, 12, &[ScopeSeg::File, ScopeSeg::Test(1)])),
                at: Nanos(5),
                clock: ClockName::Virtual,
            }),
            redacted: None,
        },
        Event {
            n: 8,
            source: Source::Simulated,
            body: EventBody::Stop(StopEvent {
                kind: StopKind::SecondStop,
                step: None,
                at: Nanos(9),
                clock: ClockName::Virtual,
            }),
            redacted: None,
        },
        Event {
            n: 9,
            source: Source::Simulated,
            body: EventBody::NotRun(NotRunEvent {
                step: step(&file, 20, &[ScopeSeg::File, ScopeSeg::Test(2)]),
                title: "Output is off".to_owned(),
                reason: NotRunReason::Stopped,
            }),
            redacted: None,
        },
        Event {
            n: 10,
            source: Source::Bench,
            body: EventBody::ControlLost(ControlLostEvent {
                reason: ControlLoss::ProtocolFault,
                step: None,
                engine_release: None,
                at: Nanos(9),
                clock: ClockName::Engine,
            }),
            redacted: None,
        },
    ]
}

/// Catches a member left out or reordered, another spelling of the kind, the reason or the
/// loss, and a step written without its position or invented without one.
#[test]
fn the_lines_of_a_stop_read_and_write_as_their_hand_bytes() {
    let units = UnitTable::product();
    for (line, event) in [STOP, SECOND, NOT_RUN, PROTOCOL_FAULT].iter().zip(events()) {
        let read = decode_line(line, &units).unwrap();
        assert_eq!(read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty(), "{line}");
        assert_eq!(encode_line(&event, &units).unwrap(), *line);
    }
}

/// Catches a reader that takes a kind, a reason or a loss this version does not know, an empty
/// title, a stop without its time or clock, and a writer that writes an empty title.
#[test]
fn the_shapes_no_stop_line_has_are_refused_by_their_member() {
    let units = UnitTable::product();
    let refused = [
        (
            STOP.replace(r#""kind":"stop""#, r#""kind":"first""#),
            WireError::WrongType { field: "kind" },
        ),
        (
            NOT_RUN.replace(r#""reason":"stopped""#, r#""reason":"skipped""#),
            WireError::WrongType { field: "reason" },
        ),
        (
            NOT_RUN.replace(r#""title":"Output is off""#, r#""title":"""#),
            WireError::WrongType { field: "title" },
        ),
        (
            SECOND.replace(r#","clock":"virtual""#, ""),
            WireError::Missing { field: "clock" },
        ),
        (
            SECOND.replace(r#","at":9"#, ""),
            WireError::Missing { field: "at" },
        ),
        (
            PROTOCOL_FAULT.replace("protocol_fault", "protocol"),
            WireError::WrongType { field: "reason" },
        ),
    ];
    for (line, error) in refused {
        assert_eq!(decode_line(&line, &units).unwrap_err(), error, "{line}");
    }
    let mut empty = events().swap_remove(2);
    if let EventBody::NotRun(test) = &mut empty.body {
        test.title.clear();
    }
    assert!(matches!(
        encode_line(&empty, &units),
        Err(WireError::Unencodable { .. })
    ));
}
