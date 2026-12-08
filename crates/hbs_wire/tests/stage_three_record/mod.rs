//! Contract 53 against independently authored bytes and values, including invalid shapes.

use hbs_record::{EventBody, fixtures};
use hbs_schema::{Nanos, UnitTable};
use hbs_wire::{
    WireError,
    record::{decode_line, encode_line, unit_table},
};

/// Catches omitted/new fields, wrong states or times and reordering/loss of identity evidence.
#[test]
fn every_stage_three_reference_line_matches_its_independent_typed_event() {
    let units = UnitTable::product();
    let lines: Vec<_> = fixtures::TEXT_VARIANTS_C.lines().skip(1).collect();
    let events = fixtures::line_variants_c();
    assert_eq!(lines.len(), events.len());
    for (line, event) in lines.iter().zip(&events) {
        let read = decode_line(line, &units).unwrap();
        assert_eq!(&read.value, event, "{line}");
        assert!(read.unknown_fields.is_empty(), "{line}");
        assert_eq!(encode_line(event, &units).unwrap(), *line);
    }
    let line = fixtures::TEXT_ARMING_CHECKS.lines().nth(1).unwrap();
    let event = fixtures::arming_checks();
    assert_eq!(decode_line(line, &units).unwrap().value, event);
    assert_eq!(encode_line(&event, &units).unwrap(), line);
}

/// Catches rewriting old preflight spellings or failing to use the record's declared units.
#[test]
fn reissued_static_refusals_and_their_previous_bytes_both_round_trip() {
    for (text, events) in [
        (
            fixtures::TEXT_RUN_S3_LIMIT_STATIC,
            fixtures::events_s3_limit_static(),
        ),
        (
            fixtures::TEXT_RUN_S3_DEMO_FAN_LIMIT,
            fixtures::events_s3_demo_fan_limit(),
        ),
        (
            fixtures::TEXT_RUN_LIMIT_STATIC,
            fixtures::events_limit_static(),
        ),
        (
            fixtures::TEXT_RUN_DEMO_FAN_LIMIT,
            fixtures::events_demo_fan_limit(),
        ),
    ] {
        let EventBody::Header(header) = &events[0].body else {
            panic!("header")
        };
        let (units, problems) = unit_table(header);
        assert!(problems.is_empty());
        assert_eq!(text.lines().count(), events.len());
        for (line, expected) in text.lines().zip(&events) {
            let read = decode_line(line, &units).unwrap();
            assert_eq!(&read.value, expected);
            assert!(read.unknown_fields.is_empty());
            assert_eq!(encode_line(expected, &units).unwrap(), line);
        }
    }
}

/// Catches treating null/empty optionals or invalid state/deadline combinations as absent.
#[test]
fn malformed_new_record_values_are_refused_without_defaults() {
    let units = UnitTable::product();
    for (body, field) in [
        (
            r#""k":"arm","state":"future","at":0,"clock":"engine""#,
            "state",
        ),
        (
            r#""k":"arm","state":"refused","at":0,"clock":"engine""#,
            "reason",
        ),
        (
            r#""k":"arm","state":"disarmed","reason":null,"at":0,"clock":"engine""#,
            "reason",
        ),
        (
            r#""k":"pause","action":"paused","at":1,"clock":"engine""#,
            "until",
        ),
        (
            r#""k":"pause","action":"paused","at":1,"until":0,"clock":"engine""#,
            "until",
        ),
        (
            r#""k":"pause","action":"resumed","at":1,"until":2,"clock":"engine""#,
            "until",
        ),
        (
            r#""k":"ladder","connection":"c1","step":"wait_t2","at":1,"clock":"engine""#,
            "deadline",
        ),
        (
            r#""k":"ladder","connection":"c1","step":"wait_t1","at":1,"deadline":0,"clock":"engine""#,
            "deadline",
        ),
        (
            r#""k":"connection","connection":"c1","action":"lost","at":1,"clock":"future""#,
            "clock",
        ),
        (
            r#""k":"journal_failure","device":"d1","detail":{"kind":"io","text":""},"at":1,"clock":"engine""#,
            "text",
        ),
        (
            r#""k":"end_state","role":"main","channel":"1","state":"unknown","reason":{}"#,
            "reason",
        ),
        (
            r#""k":"event","stream":"s1","seq":1,"at":1,"clock":"engine","items":[],"unknown_fields":[]"#,
            "unknown_fields",
        ),
    ] {
        let line = format!("{{{body},\"n\":1,\"source\":\"simulated\"}}");
        assert!(
            matches!(decode_line(&line, &units), Err(WireError::WrongType { field: found } | WireError::Missing { field: found }) if found == field),
            "{line}"
        );
    }
    let events = fixtures::line_variants_c();
    for event in &events {
        let mut invalid = event.clone();
        match &mut invalid.body {
            EventBody::Arm(arm)
                if matches!(
                    arm.state,
                    hbs_record::ArmState::Refused | hbs_record::ArmState::Disarmed
                ) =>
            {
                arm.reason = None
            }
            EventBody::Pause(pause) => {
                pause.until = if pause.action == hbs_record::PauseAction::Resumed {
                    Some(pause.at)
                } else {
                    None
                }
            }
            EventBody::Ladder(ladder)
                if matches!(
                    ladder.step,
                    hbs_record::LadderStep::WaitT1 | hbs_record::LadderStep::WaitT2
                ) =>
            {
                ladder.at = Nanos(1);
                ladder.deadline = Some(Nanos(0));
            }
            _ => continue,
        }
        assert!(matches!(
            encode_line(&invalid, &units),
            Err(WireError::Unencodable { .. })
        ));
    }
}

/// Catches turning failed metadata into an empty/default successful observation.
#[test]
fn malformed_header_metadata_is_never_silently_discarded() {
    let units = UnitTable::product();
    let header = fixtures::TEXT_VARIANTS_C.lines().nth(1).unwrap();
    for (before, after, field) in [
        (r#""level":"declared""#, r#""level":"future""#, "level"),
        (r#""in_job":true"#, r#""in_job":null"#, "in_job"),
        (
            r#"{"error":"example membership failure"}"#,
            r#"{"error":false}"#,
            "error",
        ),
        (
            r#""kind":"base""#,
            r#""kind":"base","group":"extra""#,
            "group",
        ),
        (
            r#""kind":"group","group":"protection""#,
            r#""kind":"group""#,
            "group",
        ),
        (r#""state":"matched""#, r#""state":"future""#, "state"),
        (
            r#"{"kind":"no_query"}"#,
            r#"{"kind":"no_query","raw":"extra"}"#,
            "raw",
        ),
        (
            r#"{"kind":"absent"}"#,
            r#"{"kind":"absent","fields":[]}"#,
            "fields",
        ),
        (r#"{"kind":"absent"}"#, r#"{"kind":"future"}"#, "kind"),
    ] {
        assert!(header.contains(before));
        let input = header.replacen(before, after, 1);
        assert!(
            matches!(decode_line(&input, &units), Err(WireError::WrongType { field: found } | WireError::Missing { field: found }) if found == field),
            "{field}: {input}"
        );
    }
}

/// Catches swallowing unknown nested members or rejecting raw recorded message values.
#[test]
fn unknown_record_members_are_named_in_received_order_and_raw_values_remain_verbatim() {
    let line = r#"{"k":"arm","n":0,"first":1,"state":"armed","reason":{"kind":"arming_checks","inner":{"a":1}},"at":0,"clock":"engine","last":false,"source":"simulated"}"#;
    let read = decode_line(line, &UnitTable::product()).unwrap();
    assert_eq!(read.unknown_fields, ["first", "reason.inner", "last"]);
    let events = fixtures::line_variants_c();
    for event in events {
        if let EventBody::Stream(stream) = &event.body {
            if stream.unknown_fields.is_empty() {
                continue;
            }
            let written = encode_line(&event, &UnitTable::product()).unwrap();
            assert_eq!(
                decode_line(&written, &UnitTable::product()).unwrap().value,
                event
            );
        }
    }
}

#[test]
fn a_virtual_simulation_can_hold_without_a_deadline_and_a_bench_cannot() {
    use hbs_record::{Event, PauseAction, PauseEvent};
    use hbs_schema::{ClockName, Source};
    let reference = include_str!("../../../../fixtures/s5/control/virtual-pause.lines");
    let mut rows = reference.lines();
    assert_eq!(rows.next(), Some("hbs-lines 1 record"));
    let units = UnitTable::product();
    for (number, action) in [(11, PauseAction::Paused), (12, PauseAction::Resumed)] {
        let expected = Event {
            n: number,
            source: Source::Simulated,
            body: EventBody::Pause(PauseEvent {
                action,
                clock: ClockName::Virtual,
                at: Nanos(0),
                until: None,
            }),
            redacted: None,
        };
        let line = rows.next().unwrap();
        assert_eq!(decode_line(line, &units).unwrap().value, expected);
        assert_eq!(encode_line(&expected, &units).unwrap(), line);
        if action == PauseAction::Paused {
            for (source, clock, action) in [
                (Source::Bench, ClockName::Virtual, PauseAction::Paused),
                (Source::Simulated, ClockName::Engine, PauseAction::Paused),
                (Source::Simulated, ClockName::Virtual, PauseAction::Kept),
            ] {
                let invalid = Event {
                    n: number,
                    source,
                    body: EventBody::Pause(PauseEvent {
                        action,
                        clock,
                        at: Nanos(0),
                        until: None,
                    }),
                    redacted: None,
                };
                let bytes = line
                    .replace("simulated", source.as_str())
                    .replace("virtual", clock.as_str())
                    .replace("paused", action.as_str());
                assert_eq!(
                    decode_line(&bytes, &units),
                    Err(WireError::Missing { field: "until" })
                );
                assert!(encode_line(&invalid, &units).is_err());
            }
        }
    }
    assert_eq!(rows.next(), None);
}
