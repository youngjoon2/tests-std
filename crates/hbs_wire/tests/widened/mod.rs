//! What contract 29c (S2-C2 row d3) changed in the record codec, and what S2-N12 wrote of it
//! (`hbs_wire.md` 8, 22, `hbs_record.md` 4):
//!
//! - the labels `hbs_record` added are read and written with their spellings, through the
//!   closed tables of `hbs_record`;
//! - a member `hbs_record` added that holds something, and a line kind it added, are written in
//!   their place and read back (before S2-N12 the writer refused them, so that nothing an event
//!   held was dropped from its bytes), and what a line leaves out is neither written nor read.
//!
//! The path segments `step:<k>`, `call:<line>` and `iter:<i>` are in `lines`.

use hbs_record::fixtures::{TEXT_RUN_PASS, events_pass};
use hbs_record::{
    Event, EventBody, Flow, InputKind, IterInfo, LetEvent, LineOutcome, LineThrough, MarkEvent,
    Mode, PackItem, PackPlace, PackRef, PackUnit, ReadCause, ResourceEvent, ResourceOp,
    ResourceOutcome, ScopeKind, StreamEvent, StreamItemLine, StreamRef, SubscribeEvent,
    VerdictNote,
};
use hbs_schema::fixtures::{decimal, name, step, type_name, volts};
use hbs_schema::{
    ClockName, Name, Nanos, Origin, ScopeSeg, SkipReason, UnitDecl, UnitTable, Value,
};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, encode_line};

/// Line `number` (1-based) of the reference record `pass`.
fn pass_line(number: usize) -> &'static str {
    match TEXT_RUN_PASS.lines().nth(number - 1) {
        Some(line) => line,
        None => panic!("pass has no line {number}"),
    }
}

/// The line with `from` replaced by `to`, read with no unknown member.
fn read_changed(number: usize, from: &str, to: &str) -> (String, Event) {
    let line = pass_line(number);
    assert!(line.contains(from), "line {number} holds no {from}");
    let changed = line.replacen(from, to, 1);
    match decode_line(&changed, &UnitTable::product()) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{changed}");
            (changed, received.value)
        }
        Err(error) => panic!("{error:?}: {changed}"),
    }
}

#[test]
fn the_labels_contract_29c_added_are_read_and_written_with_their_spellings() {
    let mut checked = 0;
    let mut check = |number: usize, from: &str, to: &str, holds: &dyn Fn(&EventBody) -> bool| {
        let (changed, event) = read_changed(number, from, to);
        assert!(holds(&event.body), "{to}: {:?}", event.body);
        match encode_line(&event, &UnitTable::product()) {
            Ok(written) => assert_eq!(written, changed, "{to}: written back"),
            Err(error) => panic!("{to}: {error:?}"),
        }
        checked += 1;
    };
    for (spelling, kind) in [
        ("import", InputKind::Import),
        ("procedure", InputKind::Procedure),
        ("listed_dut", InputKind::ListedDut),
    ] {
        check(
            1,
            "\"kind\":\"test\"",
            &format!("\"kind\":\"{spelling}\""),
            &|body| matches!(body, EventBody::Header(header) if header.inputs[0].kind == kind),
        );
    }
    for (spelling, scope) in [
        ("file_setup", ScopeKind::FileSetup),
        ("file_teardown", ScopeKind::FileTeardown),
        ("step", ScopeKind::Step),
        ("call", ScopeKind::Call),
        ("iteration", ScopeKind::Iteration),
    ] {
        let to = format!("\"scope\":\"{spelling}\"");
        check(
            3,
            "\"scope\":\"test\"",
            &to,
            &|body| matches!(body, EventBody::Enter(line) if line.scope == scope),
        );
        check(
            28,
            "\"scope\":\"test\"",
            &to,
            &|body| matches!(body, EventBody::Leave(line) if line.scope == scope),
        );
    }
    for (spelling, flow) in [
        ("stopped_on_watch", Flow::StoppedOnWatch),
        ("skipped", Flow::Skipped),
        ("file_setup_failed", Flow::FileSetupFailed),
    ] {
        check(
            28,
            "\"flow\":\"ran_to_end\"",
            &format!("\"flow\":\"{spelling}\""),
            &|body| matches!(body, EventBody::Leave(line) if line.flow == flow),
        );
    }
    for (spelling, cause) in [
        ("watch", ReadCause::Watch),
        ("let", ReadCause::Let),
        ("wait_until", ReadCause::WaitUntil),
    ] {
        check(
            25,
            "\"cause\":\"line\"",
            &format!("\"cause\":\"{spelling}\""),
            &|body| matches!(body, EventBody::Read(line) if line.cause == cause),
        );
    }
    for (spelling, mode) in [
        ("never", Mode::Never),
        ("watch_always", Mode::WatchAlways),
        ("watch_never", Mode::WatchNever),
        ("let", Mode::Let),
        ("wait_until", Mode::WaitUntil),
    ] {
        check(
            26,
            "\"mode\":\"expect\"",
            &format!("\"mode\":\"{spelling}\""),
            &|body| matches!(body, EventBody::Verdict(line) if line.mode == mode),
        );
    }
    assert_eq!(checked, 3 + 2 * 5 + 3 + 3 + 5);
}

/// The event at `place` of `pass`, changed.
fn pass_event(place: usize, change: impl FnOnce(&mut EventBody)) -> Event {
    let mut event = events_pass()[place].clone();
    change(&mut event.body);
    event
}

/// The event written, its bytes holding `bytes` (the member in its place), and read back as
/// itself with no unknown member.
fn written_in_place(context: &str, event: &Event, bytes: &str) {
    let line = match encode_line(event, &UnitTable::product()) {
        Ok(line) => line,
        Err(error) => panic!("{context}: {error:?}"),
    };
    assert!(line.contains(bytes), "{context}: {line}");
    match decode_line(&line, &UnitTable::product()) {
        Ok(received) => {
            assert_eq!(received.unknown_fields, Vec::<String>::new(), "{context}");
            assert_eq!(&received.value, event, "{context}: {line}");
        }
        Err(error) => panic!("{context}: {error:?}: {line}"),
    }
}

/// Every member contract 29c added, holding something, in its place of the table of
/// `hbs_record.md` 4.2 (S2-N12; the members were refused before it).
/// Catches: a member dropped from the bytes, written in another place or spelling, or not read
/// back as itself.
#[test]
fn a_member_contract_29c_added_is_written_in_its_place_and_read_back() {
    let unchanged = events_pass();
    let cases: Vec<(&str, Event, &str)> = vec![
        (
            "a pack list",
            pass_event(0, |body| {
                if let EventBody::Header(header) = body {
                    header.packs = vec![
                        PackItem::Pack(PackRef {
                            id: type_name("std"),
                            version: "0.2.0".to_owned(),
                            digest: hbs_schema::fixtures::digest('c'),
                            state: "product_unverified".to_owned(),
                        }),
                        PackItem::NotRead {
                            place: PackPlace::User,
                        },
                    ];
                }
            }),
            r#""flags":[],"packs":[{"id":"std","version":"0.2.0","digest":"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","state":"product_unverified"},{"place":"user","state":"not_read"}],"source""#,
        ),
        (
            "unit declarations",
            pass_event(0, |body| {
                if let EventBody::Header(header) = body {
                    header.units = vec![PackUnit {
                        pack: type_name("demo"),
                        unit: UnitDecl {
                            symbol: "rpm".to_owned(),
                            dimension: "demo.rotation".to_owned(),
                            factor: decimal(10, 1),
                        },
                    }];
                }
            }),
            r#""flags":[],"units":[{"pack":"demo","symbol":"rpm","dimension":"demo.rotation","factor":"1.0"}],"source""#,
        ),
        (
            "an enter without a title",
            pass_event(2, |body| {
                if let EventBody::Enter(line) = body {
                    line.scope = ScopeKind::Step;
                    line.title = None;
                }
            }),
            r#""scope":"step","at":0,"clock":"virtual","source""#,
        ),
        (
            "an enter with a round",
            pass_event(2, |body| {
                if let EventBody::Enter(line) = body {
                    line.scope = ScopeKind::Iteration;
                    line.title = None;
                    line.iter = Some(IterInfo {
                        index: 2,
                        count: Some(3),
                        vars: vec![(name("level"), Value::Word(name("high")).into())],
                    });
                }
            }),
            r#""clock":"virtual","iter":{"index":2,"count":3,"vars":{"level":{"value":"high"}}},"source""#,
        ),
        (
            "a leave with a reason",
            pass_event(27, |body| {
                if let EventBody::Leave(line) = body {
                    line.flow = Flow::Skipped;
                    line.reason = Some(SkipReason::FeatureMissing);
                }
            }),
            r#""flow":"skipped","at":1100000000,"clock":"virtual","reason":"feature_missing","source""#,
        ),
        (
            "an action released by the engine",
            pass_event(26, |body| {
                if let EventBody::Action(line) = body {
                    line.engine_release = true;
                }
            }),
            r#""outcome":"done","release":"engine","source""#,
        ),
        (
            "a read with arguments",
            pass_event(24, |body| {
                if let EventBody::Read(line) = body {
                    line.args = vec![(name("mask"), Value::Int(255).into())];
                }
            }),
            r#""reading":"main.output","args":{"mask":{"value":"255","as":"int"}},"cause":"line""#,
        ),
        (
            "a wait without lateness",
            pass_event(23, |body| {
                if let EventBody::Wait(line) = body {
                    line.late = None;
                }
            }),
            r#""clock":"virtual","source""#,
        ),
        (
            "a met wait until",
            pass_event(23, |body| {
                if let EventBody::Wait(line) = body {
                    line.late = None;
                    line.until_met = true;
                }
            }),
            r#""clock":"virtual","until":"met","source""#,
        ),
        (
            "a verdict with a hold, a watermark and a note",
            pass_event(25, |body| {
                if let EventBody::Verdict(line) = body {
                    line.mode = Mode::Never;
                    line.window = Some(hbs_schema::TimeSpan {
                        start: Nanos(0),
                        end: Nanos(9),
                    });
                    line.hold = Some(1_000_000);
                    line.gap = Some(4);
                    line.through = Some(Nanos(5));
                    line.notes = vec![VerdictNote::StimulusUnconfirmed];
                }
            }),
            r#""mode":"never","window":[0,9],"hold":1000000,"evidence":[1100000000,1100000000],"clock":"virtual","value":{"value":"on"},"origin":"setpoint_readback","samples":1,"gap":4,"through":5,"verdict":"pass","notes":["stimulus_unconfirmed"],"source""#,
        ),
    ];
    for (context, event, bytes) in &cases {
        assert!(
            !unchanged.contains(event),
            "{context}: the case changed nothing"
        );
        written_in_place(context, event, bytes);
    }
}

/// A place of the header's pack list that was not read is `{place, state}` whose state is
/// `not_read` and nothing else (`hbs_record.md` 4.2, 4.3; `hbs_wire.md` 16 row 51). The writer
/// always writes `not_read`, so only bytes written by hand show the reader's check.
/// Catches: a place with another state read as a place that was not read (the state dropped), a
/// place without its state read, a place outside the table read.
#[test]
fn a_place_that_was_not_read_has_the_state_not_read_only() {
    let header = pass_line(1);
    assert_eq!(header.matches("\"flags\":[]").count(), 1, "{header}");
    let with = |items: &str| {
        header.replacen(
            "\"flags\":[]",
            &format!("\"flags\":[],\"packs\":[{items}]"),
            1,
        )
    };
    let read = match decode_line(
        &with(r#"{"place":"project","state":"not_read"}"#),
        &UnitTable::product(),
    ) {
        Ok(received) => received.value,
        Err(error) => panic!("{error:?}"),
    };
    assert!(
        matches!(&read.body, EventBody::Header(line) if line.packs == [PackItem::NotRead { place: PackPlace::Project }]),
        "{read:?}"
    );
    for (items, error) in [
        (
            r#"{"place":"user","state":"loaded"}"#,
            WireError::WrongType { field: "state" },
        ),
        (
            r#"{"place":"user","state":"Not_read"}"#,
            WireError::WrongType { field: "state" },
        ),
        (r#"{"place":"user"}"#, WireError::Missing { field: "state" }),
        (
            r#"{"place":"elsewhere","state":"not_read"}"#,
            WireError::WrongType { field: "place" },
        ),
    ] {
        let line = with(items);
        assert_eq!(
            decode_line(&line, &UnitTable::product()).err(),
            Some(error),
            "{line}"
        );
    }
}

/// What a line kind, scope, flow or outcome leaves out is not written and not read
/// (`hbs_record.md` 4.2: `iter` only in an iteration, `reason` only when skipped, `until` and
/// `late` not together; `hbs_wire.md` 22).
/// Catches: a member written where its line cannot hold it, read back as a line no engine
/// writes.
#[test]
fn a_member_its_line_leaves_out_is_neither_written_nor_read() {
    let round = pass_event(2, |body| {
        if let EventBody::Enter(line) = body {
            line.iter = Some(IterInfo {
                index: 1,
                count: None,
                vars: Vec::new(),
            });
        }
    });
    assert!(matches!(
        encode_line(&round, &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    ));
    let reason = pass_event(27, |body| {
        if let EventBody::Leave(line) = body {
            line.reason = Some(SkipReason::NotApplicable);
        }
    });
    assert!(matches!(
        encode_line(&reason, &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    ));
    let both = pass_event(23, |body| {
        if let EventBody::Wait(line) = body {
            line.until_met = true;
        }
    });
    assert!(matches!(
        encode_line(&both, &UnitTable::product()),
        Err(WireError::Unencodable { .. })
    ));
    let end = ",\"source\":\"simulated\"}";
    for (number, member, field) in [
        (3, ",\"iter\":{\"index\":1,\"vars\":{}}", "iter"),
        (28, ",\"reason\":\"not_applicable\"", "reason"),
        (24, ",\"until\":\"met\"", "late"),
        (24, ",\"until\":\"never\"", "until"),
        (27, ",\"release\":\"engineer\"", "release"),
        (26, ",\"notes\":[\"other\"]", "notes"),
    ] {
        let line = pass_line(number).replacen(end, &format!("{member}{end}"), 1);
        assert_eq!(
            decode_line(&line, &UnitTable::product()).err(),
            Some(WireError::WrongType { field }),
            "{line}"
        );
    }
}

/// Every line kind contract 29c added, written in the member order of `hbs_record.md` 4.2 and
/// read back (S2-N12; the kinds were refused before it). Each expected line is written by
/// hand.
/// Catches: a member of a new line kind written in another order or spelling, left out, or read
/// into the wrong field.
#[test]
fn a_line_kind_contract_29c_added_is_written_and_read_back() {
    let at = step(
        &hbs_schema::fixtures::digest('7'),
        12,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
    );
    let step_text = r#""step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":12,"path":["file","test:1","step:1"]}"#;
    let cases = vec![
        (
            EventBody::Subscribe(SubscribeEvent {
                stream: StreamRef(1),
                role: name("uart"),
                reading: name("line"),
                t: None,
                clock: None,
                outcome: LineOutcome::NotSent,
                detail: Some(hbs_schema::Detail {
                    kind: "stdout_closed".to_owned(),
                    text: None,
                }),
            }),
            r#"{"k":"subscribe","n":2,"stream":"s1","reading":"uart.line","outcome":"not_sent","detail":{"kind":"stdout_closed"},"source":"simulated"}"#.to_owned(),
        ),
        (
            EventBody::Mark(MarkEvent {
                stream: StreamRef(1),
                step: at.clone(),
                mark_seq: Some(0),
                t: Some(hbs_schema::TimeSpan {
                    start: Nanos(0),
                    end: Nanos(0),
                }),
                clock: Some(ClockName::Virtual),
                outcome: LineOutcome::Done,
                detail: None,
            }),
            format!(
                r#"{{"k":"mark","n":2,"stream":"s1",{step_text},"mark_seq":0,"t":[0,0],"clock":"virtual","outcome":"done","source":"simulated"}}"#
            ),
        ),
        (
            EventBody::Stream(StreamEvent {
unknown_fields: Vec::new(),

                stream: StreamRef(2),
                seq: 3,
                at: Nanos(400),
                clock: ClockName::Virtual,
                items: vec![
                    StreamItemLine::Raw("42".to_owned()),
                    StreamItemLine::Understood {
                        t: hbs_schema::TimeInterval {
                            earliest: None,
                            latest: Nanos(400),
                        },
                        clock: ClockName::Adapter,
                        origin: Origin::Measured,
                        data: vec![(name("id"), Value::Int(291).into())],
                    },
                ],
                through: Some(LineThrough::Understood {
                    ns: Nanos(1000),
                    clock: ClockName::Adapter,
                }),
            }),
            r#"{"k":"event","n":2,"stream":"s2","seq":3,"at":400,"clock":"virtual","items":[{"raw":"42"},{"t":[null,400],"clock":"adapter","origin":"measured","data":{"id":{"value":"291","as":"int"}}}],"through":[1000,"adapter"],"source":"simulated"}"#.to_owned(),
        ),
        (
            EventBody::Stream(StreamEvent {
unknown_fields: Vec::new(),

                stream: StreamRef(2),
                seq: 4,
                at: Nanos(600),
                clock: ClockName::Virtual,
                items: Vec::new(),
                through: Some(LineThrough::Raw {
                    ns: Nanos(600),
                    clock: "monotonic".to_owned(),
                }),
            }),
            r#"{"k":"event","n":2,"stream":"s2","seq":4,"at":600,"clock":"virtual","items":[],"through_raw":[600,"monotonic"],"source":"simulated"}"#.to_owned(),
        ),
        (
            EventBody::Let(LetEvent {
                step: at.clone(),
                name: name("v"),
                source: hbs_record::LetSource::Reading {
                    role: name("main"),
                    reading: name("voltage"),
                },
                value: Value::Quantity(volts(12, 0)).into(),
                origin: Some(Origin::Measured),
                computed_from: None,
                evidence: Some(hbs_schema::TimeInterval {
                    earliest: None,
                    latest: Nanos(7),
                }),
                clock: Some(ClockName::Virtual),
            }),
            format!(
                r#"{{"k":"let","n":2,{step_text},"name":"v","reading":"main.voltage","value":{{"value":"12","unit":"V"}},"origin":"measured","evidence":[null,7],"clock":"virtual","source":"simulated"}}"#
            ),
        ),
        (
            EventBody::Resource(ResourceEvent {
                step: Some(at.clone()),
                op: ResourceOp::Start,
                handle: name("cap"),
                reading: Some((name("bus"), name("log"))),
                outcome: ResourceOutcome::Failed,
                engine_release: false,
                path: None,
                items: None,
                detail: Some(hbs_schema::Detail {
                    kind: "failed".to_owned(),
                    text: Some("capture refused".to_owned()),
                }),
                session: None,
            }),
            format!(
                r#"{{"k":"resource","n":2,{step_text},"op":"start","handle":"cap","reading":"bus.log","outcome":"failed","detail":{{"kind":"failed","text":"capture refused"}},"source":"simulated"}}"#
            ),
        ),
        (
            EventBody::Resource(ResourceEvent {
                step: None,
                op: ResourceOp::Attach,
                handle: name("cap"),
                reading: None,
                outcome: ResourceOutcome::Done,
                engine_release: true,
                path: Some("attachments/cap.jsonl".to_owned()),
                items: Some(6),
                detail: None,
                session: None,
            }),
            r#"{"k":"resource","n":2,"op":"attach","handle":"cap","outcome":"done","release":"engine","path":"attachments/cap.jsonl","items":6,"source":"simulated"}"#.to_owned(),
        ),
    ];
    for (body, expected) in cases {
        let event = Event {
            n: 2,
            source: hbs_schema::Source::Simulated,
            body,
            redacted: None,
        };
        assert_eq!(
            encode_line(&event, &UnitTable::product()).as_deref(),
            Ok(expected.as_str()),
            "{event:?}"
        );
        assert_eq!(
            decode_line(&expected, &UnitTable::product()).map(|received| received.value),
            Ok(event),
            "{expected}"
        );
    }
}

/// What a new line kind leaves out is neither written nor read: `mark_seq` only with `done`,
/// `reading` only with `start`, `path` only with `attach` and never empty, `items` not with
/// `start`, `through` and `through_raw` not together, a watermark whose clock is no spelling of
/// this version only as `through_raw` (`hbs_record.md` 4.2, 19.2; `hbs_wire.md` 8, 22).
/// Catches: a member its line cannot hold written or read, an empty `path` written (a line the
/// store appends and cannot read back), an unknown clock read as a label.
#[test]
fn a_member_a_new_line_kind_leaves_out_is_neither_written_nor_read() {
    let at = step(
        &hbs_schema::fixtures::digest('7'),
        12,
        &[ScopeSeg::File, ScopeSeg::Test(1)],
    );
    let mark = EventBody::Mark(MarkEvent {
        stream: StreamRef(1),
        step: at.clone(),
        mark_seq: Some(3),
        t: None,
        clock: None,
        outcome: LineOutcome::NotSent,
        detail: None,
    });
    let stop = |reading: Option<(Name, Name)>, path: Option<String>| {
        EventBody::Resource(ResourceEvent {
            step: Some(at.clone()),
            op: ResourceOp::Stop,
            handle: name("cap"),
            reading,
            outcome: ResourceOutcome::Done,
            engine_release: false,
            path,
            items: None,
            detail: None,
            session: None,
        })
    };
    // An `attach` whose path is the empty text: read back, `"path":""` is a member written
    // empty in place of nothing, which the reader refuses (`hbs_wire.md` 8 "없음은 없다").
    let empty_path = EventBody::Resource(ResourceEvent {
        step: None,
        op: ResourceOp::Attach,
        handle: name("cap"),
        reading: None,
        outcome: ResourceOutcome::Done,
        engine_release: true,
        path: Some(String::new()),
        items: Some(6),
        detail: None,
        session: None,
    });
    for body in [
        mark,
        stop(Some((name("bus"), name("log"))), None),
        stop(None, Some("attachments/cap.jsonl".to_owned())),
        empty_path,
    ] {
        let event = Event {
            n: 2,
            source: hbs_schema::Source::Simulated,
            body,
            redacted: None,
        };
        assert!(
            matches!(
                encode_line(&event, &UnitTable::product()),
                Err(WireError::Unencodable { .. })
            ),
            "{event:?}"
        );
    }
    let step_text = r#""step":{"in":"sha256:7777777777777777777777777777777777777777777777777777777777777777","line":12,"path":["file","test:1"]}"#;
    for (line, field) in [
        (
            format!(
                r#"{{"k":"mark","n":2,"stream":"s1",{step_text},"mark_seq":3,"outcome":"not_sent","source":"simulated"}}"#
            ),
            "mark_seq",
        ),
        (
            format!(
                r#"{{"k":"resource","n":2,{step_text},"op":"stop","handle":"cap","reading":"bus.log","outcome":"done","source":"simulated"}}"#
            ),
            "reading",
        ),
        (
            format!(
                r#"{{"k":"resource","n":2,{step_text},"op":"start","handle":"cap","outcome":"done","items":2,"source":"simulated"}}"#
            ),
            "items",
        ),
        (
            r#"{"k":"event","n":2,"stream":"s1","seq":1,"at":0,"clock":"virtual","items":[],"through":[5,"virtual"],"through_raw":[5,"wall"],"source":"simulated"}"#.to_owned(),
            "through_raw",
        ),
        (
            r#"{"k":"event","n":2,"stream":"s1","seq":1,"at":0,"clock":"virtual","items":[],"through":[5,"wall"],"source":"simulated"}"#.to_owned(),
            "through",
        ),
        (
            r#"{"k":"event","n":2,"stream":"x1","seq":1,"at":0,"clock":"virtual","items":[],"source":"simulated"}"#.to_owned(),
            "stream",
        ),
        (
            r#"{"k":"resource","n":2,"op":"attach","handle":"cap","outcome":"done","release":"engine","path":"","items":6,"source":"simulated"}"#.to_owned(),
            "path",
        ),
    ] {
        assert_eq!(
            decode_line(&line, &UnitTable::product()).err(),
            Some(WireError::WrongType { field }),
            "{line}"
        );
    }
}
