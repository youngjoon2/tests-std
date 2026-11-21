//! What contract 29c (S2-C2 row d3) changed in the record codec before its wave package
//! (S2-N12) writes the new lines and members (`hbs_wire.md` 8, `hbs_record.md` 4):
//!
//! - the labels `hbs_record` added are read and written with their spellings, through the
//!   closed tables of `hbs_record`;
//! - a member `hbs_record` added that holds something, and a line kind it added, are refused by
//!   the writer, so that nothing an event holds is dropped from its bytes.
//!
//! The path segments `step:<k>`, `call:<line>` and `iter:<i>` are in `lines`.

use hbs_record::fixtures::{TEXT_RUN_PASS, events_pass};
use hbs_record::{
    Event, EventBody, Flow, InputKind, IterInfo, LetEvent, LineOutcome, MarkEvent, Mode, PackItem,
    PackPlace, PackUnit, ReadCause, ResourceEvent, ResourceOp, ResourceOutcome, ScopeKind,
    StreamEvent, StreamRef, SubscribeEvent, VerdictNote,
};
use hbs_schema::fixtures::{decimal, name, step, type_name, volts};
use hbs_schema::{ClockName, Nanos, Origin, ScopeSeg, SkipReason, UnitDecl, UnitTable, Value};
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

/// The writer refuses the event and names the member.
fn refused_naming(context: &str, event: &Event, member: &str) {
    match encode_line(event, &UnitTable::product()) {
        Err(WireError::Unencodable { detail }) => {
            assert!(detail.contains(member), "{context}: {detail}");
        }
        other => panic!("{context}: {other:?}"),
    }
}

#[test]
fn a_member_contract_29c_added_that_holds_something_is_not_written() {
    // The unchanged lines are written: each refusal below comes from its member alone.
    for place in [0, 2, 3, 23, 24, 25, 27] {
        assert!(
            encode_line(&events_pass()[place], &UnitTable::product()).is_ok(),
            "pass {place}"
        );
    }
    let cases: Vec<(&str, Event, &str)> = vec![
        (
            "a pack list",
            pass_event(0, |body| {
                if let EventBody::Header(header) = body {
                    header.packs = vec![PackItem::NotRead {
                        place: PackPlace::User,
                    }];
                }
            }),
            "packs",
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
                            factor: decimal(1, 0),
                        },
                    }];
                }
            }),
            "units",
        ),
        (
            "an enter without a title",
            pass_event(2, |body| {
                if let EventBody::Enter(line) = body {
                    line.title = None;
                }
            }),
            "title",
        ),
        (
            "an enter with a round",
            pass_event(2, |body| {
                if let EventBody::Enter(line) = body {
                    line.iter = Some(IterInfo {
                        index: 1,
                        count: Some(3),
                        vars: Vec::new(),
                    });
                }
            }),
            "iter",
        ),
        (
            "a leave with a reason",
            pass_event(27, |body| {
                if let EventBody::Leave(line) = body {
                    line.flow = Flow::Skipped;
                    line.reason = Some(SkipReason::FeatureMissing);
                }
            }),
            "reason",
        ),
        (
            "an action released by the engine",
            pass_event(3, |body| {
                if let EventBody::Action(line) = body {
                    line.engine_release = true;
                }
            }),
            "release",
        ),
        (
            "a read with arguments",
            pass_event(24, |body| {
                if let EventBody::Read(line) = body {
                    line.args = vec![(name("mask"), Value::Quantity(volts(1, 0)).into())];
                }
            }),
            "args",
        ),
        (
            "a wait without lateness",
            pass_event(23, |body| {
                if let EventBody::Wait(line) = body {
                    line.late = None;
                }
            }),
            "late",
        ),
        (
            "a met wait until",
            pass_event(23, |body| {
                if let EventBody::Wait(line) = body {
                    line.until_met = true;
                }
            }),
            "until",
        ),
        (
            "a verdict with a hold",
            pass_event(25, |body| {
                if let EventBody::Verdict(line) = body {
                    line.hold = Some(1_000_000);
                }
            }),
            "hold",
        ),
        (
            "a verdict with a watermark",
            pass_event(25, |body| {
                if let EventBody::Verdict(line) = body {
                    line.through = Some(Nanos(5));
                }
            }),
            "through",
        ),
        (
            "a verdict with a note",
            pass_event(25, |body| {
                if let EventBody::Verdict(line) = body {
                    line.notes = vec![VerdictNote::StimulusUnconfirmed];
                }
            }),
            "notes",
        ),
    ];
    let unchanged = events_pass();
    for (context, event, member) in &cases {
        assert!(
            !unchanged.contains(event),
            "{context}: the case changed nothing"
        );
        refused_naming(context, event, member);
    }
}

#[test]
fn a_line_kind_contract_29c_added_is_not_written() {
    let at = step(
        &hbs_schema::fixtures::digest('7'),
        12,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
    );
    let bodies = vec![
        EventBody::Subscribe(SubscribeEvent {
            stream: StreamRef(1),
            role: name("uart"),
            reading: name("line"),
            t: None,
            clock: None,
            outcome: LineOutcome::NotSent,
            detail: None,
        }),
        EventBody::Mark(MarkEvent {
            stream: StreamRef(1),
            step: at.clone(),
            mark_seq: None,
            t: None,
            clock: None,
            outcome: LineOutcome::NotSent,
            detail: None,
        }),
        EventBody::Stream(StreamEvent {
            stream: StreamRef(1),
            seq: 0,
            at: Nanos(0),
            clock: ClockName::Virtual,
            items: Vec::new(),
            through: None,
        }),
        EventBody::Let(LetEvent {
            step: at.clone(),
            name: name("v"),
            role: name("main"),
            reading: name("voltage"),
            value: Value::Quantity(volts(12, 0)).into(),
            origin: Origin::Measured,
            evidence: None,
            clock: None,
        }),
        EventBody::Resource(ResourceEvent {
            step: Some(at),
            op: ResourceOp::Stop,
            handle: name("cap"),
            reading: None,
            outcome: ResourceOutcome::NotStarted,
            engine_release: false,
            path: None,
            items: None,
            detail: None,
        }),
    ];
    for body in bodies {
        let event = Event {
            n: 2,
            source: hbs_schema::Source::Simulated,
            body,
        };
        refused_naming("a new line kind", &event, "line kind");
    }
}
