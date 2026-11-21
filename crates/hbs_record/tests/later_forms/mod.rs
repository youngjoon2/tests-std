//! The stage stub of the fold (section 6.4 of the description document): every line of a form
//! contract 29c adds is `NotInThisStage` at its number, after the checks of number, source and
//! tail and before the check of its place. Each case is one hand-built line in an otherwise
//! stage-1 record of one test.

use hbs_record::{
    ActionOutcome, EventBody, Flow, FoldError, IterInfo, LetEvent, LineOutcome, LineThrough,
    MarkEvent, Mode, ReadCause, ResourceEvent, ResourceOp, ResourceOutcome, ScopeKind, StreamEvent,
    StreamItemLine, StreamRef, SubscribeEvent, VerdictNote, fold,
};
use hbs_schema::fixtures::{name, step, volts};
use hbs_schema::{
    ClockName, Nanos, Origin, ScopeSeg, SkipReason, Source, StepRef, TimeInterval, Value, Verdict,
};

use crate::support::record::{
    act, done, enter, file, in_body, judged, leave, numbered, read, record, wait,
};

/// A body line of test 1 whose path goes one segment deeper than the test.
fn deeper(segment: ScopeSeg) -> StepRef {
    step(&file(), 14, &[ScopeSeg::File, ScopeSeg::Test(1), segment])
}

/// The three segments of a later contract, each once.
fn later_segments() -> [ScopeSeg; 3] {
    [ScopeSeg::Step(1), ScopeSeg::Call(14), ScopeSeg::Iter(2)]
}

fn enter_with(change: impl FnOnce(&mut hbs_record::Enter)) -> EventBody {
    let EventBody::Enter(mut line) = enter(1) else {
        panic!("enter() gives an enter line");
    };
    change(&mut line);
    EventBody::Enter(line)
}

fn leave_with(change: impl FnOnce(&mut hbs_record::Leave)) -> EventBody {
    let EventBody::Leave(mut line) = leave(1, Flow::RanToEnd) else {
        panic!("leave() gives a leave line");
    };
    change(&mut line);
    EventBody::Leave(line)
}

fn action_with(change: impl FnOnce(&mut hbs_record::ActionEvent)) -> EventBody {
    let EventBody::Action(mut line) = done(in_body(1, 2)) else {
        panic!("done() gives an action line");
    };
    change(&mut line);
    EventBody::Action(line)
}

fn read_with(change: impl FnOnce(&mut hbs_record::ReadEvent)) -> EventBody {
    let EventBody::Read(mut line) = read(in_body(1, 3), ReadCause::Line, LineOutcome::Done) else {
        panic!("read() gives a read line");
    };
    change(&mut line);
    EventBody::Read(line)
}

fn wait_with(change: impl FnOnce(&mut hbs_record::WaitEvent)) -> EventBody {
    let EventBody::Wait(mut line) = wait(in_body(1, 4), 0) else {
        panic!("wait() gives a wait line");
    };
    change(&mut line);
    EventBody::Wait(line)
}

fn verdict_with(change: impl FnOnce(&mut hbs_record::VerdictEvent)) -> EventBody {
    let EventBody::Verdict(mut line) = judged(in_body(1, 5), Verdict::Pass) else {
        panic!("judged() gives a verdict line");
    };
    change(&mut line);
    EventBody::Verdict(line)
}

/// One line of each new kind.
fn new_kinds() -> Vec<EventBody> {
    let instant = TimeInterval {
        earliest: Some(Nanos(5)),
        latest: Nanos(5),
    };
    vec![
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
            step: in_body(1, 5),
            mark_seq: Some(3),
            t: None,
            clock: None,
            outcome: LineOutcome::Done,
            detail: None,
        }),
        EventBody::Stream(StreamEvent {
            stream: StreamRef(1),
            seq: 0,
            at: Nanos(5),
            clock: ClockName::Virtual,
            items: vec![
                StreamItemLine::Understood {
                    t: instant,
                    clock: ClockName::Virtual,
                    origin: Origin::Measured,
                    data: vec![(name("text"), Value::Text("BOOT OK".to_owned()).into())],
                },
                StreamItemLine::Raw("[7]".to_owned()),
            ],
            through: Some(LineThrough::Understood {
                ns: Nanos(5),
                clock: ClockName::Virtual,
            }),
        }),
        EventBody::Let(LetEvent {
            step: in_body(1, 6),
            name: name("v"),
            role: name("main"),
            reading: name("voltage"),
            value: Value::Quantity(volts(12, 0)).into(),
            origin: Origin::Measured,
            evidence: Some(instant),
            clock: Some(ClockName::Virtual),
        }),
        EventBody::Resource(ResourceEvent {
            step: Some(in_body(1, 7)),
            op: ResourceOp::Start,
            handle: name("cap"),
            reading: Some((name("uart"), name("capture"))),
            outcome: ResourceOutcome::Done,
            engine_release: false,
            path: None,
            items: None,
            detail: None,
        }),
    ]
}

/// Every later form inside the body of test 1, each with a word for the failure message.
fn later_lines_in_a_test() -> Vec<(String, EventBody)> {
    let mut cases: Vec<(String, EventBody)> = Vec::new();
    for body in new_kinds() {
        cases.push((format!("new kind {body:?}"), body));
    }
    // A scope inside the test: in stage 1 an `enter` while a test is open has no place; as a
    // later form it is refused before its place is looked at.
    for scope in [
        ScopeKind::FileSetup,
        ScopeKind::FileTeardown,
        ScopeKind::Step,
        ScopeKind::Call,
        ScopeKind::Iteration,
    ] {
        cases.push((
            format!("enter {scope:?}"),
            enter_with(|line| {
                line.scope = scope;
                line.step = deeper(ScopeSeg::Step(1));
            }),
        ));
    }
    for flow in [Flow::StoppedOnWatch, Flow::Skipped, Flow::FileSetupFailed] {
        cases.push((
            format!("leave {flow:?}"),
            leave_with(|line| line.flow = flow),
        ));
    }
    cases.push((
        "leave with a reason".to_owned(),
        leave_with(|line| line.reason = Some(SkipReason::NotApplicable)),
    ));
    cases.push((
        "leave of a step".to_owned(),
        leave_with(|line| line.scope = ScopeKind::Step),
    ));
    cases.push((
        "action released by the engine".to_owned(),
        action_with(|line| line.engine_release = true),
    ));
    for cause in [ReadCause::Watch, ReadCause::Let, ReadCause::WaitUntil] {
        cases.push((
            format!("read {cause:?}"),
            read_with(|line| line.cause = cause),
        ));
    }
    cases.push((
        "read with arguments".to_owned(),
        read_with(|line| line.args = vec![(name("mask"), Value::Int(255).into())]),
    ));
    cases.push((
        "wait without lateness".to_owned(),
        wait_with(|line| line.late = None),
    ));
    cases.push((
        "met wait until".to_owned(),
        wait_with(|line| line.until_met = true),
    ));
    for mode in [
        Mode::Never,
        Mode::WatchAlways,
        Mode::WatchNever,
        Mode::Let,
        Mode::WaitUntil,
    ] {
        cases.push((
            format!("verdict {mode:?}"),
            verdict_with(|line| line.mode = mode),
        ));
    }
    cases.push((
        "verdict with a hold".to_owned(),
        verdict_with(|line| line.hold = Some(1_000_000)),
    ));
    cases.push((
        "verdict with a watermark".to_owned(),
        verdict_with(|line| line.through = Some(Nanos(9))),
    ));
    cases.push((
        "verdict with a note".to_owned(),
        verdict_with(|line| line.notes = vec![VerdictNote::StimulusUnconfirmed]),
    ));
    // Every line kind with a step, on a path with a later segment. The `leave` is otherwise of
    // stage 1 (scope `test`, flow `ran_to_end`, no reason): only its path is of a later form.
    for segment in later_segments() {
        let at = deeper(segment);
        cases.push((
            format!("leave at {segment:?}"),
            leave_with(|line| line.step = at.clone()),
        ));
        cases.push((
            format!("action at {segment:?}"),
            act(at.clone(), ActionOutcome::Issued(LineOutcome::Done)),
        ));
        cases.push((
            format!("read at {segment:?}"),
            read(at.clone(), ReadCause::Window, LineOutcome::Done),
        ));
        cases.push((format!("wait at {segment:?}"), wait(at.clone(), 0)));
        cases.push((format!("verdict at {segment:?}"), judged(at, Verdict::Pass)));
    }
    cases
}

#[test]
fn every_later_form_in_a_test_is_not_in_this_stage_at_its_number() {
    for (case, line) in later_lines_in_a_test() {
        // header 0, enter 1, the line 2, leave 3, tail 4
        let events = record(vec![enter(1), line, leave(1, Flow::RanToEnd)]);
        assert_eq!(
            fold(&events),
            Err(FoldError::NotInThisStage { n: 2 }),
            "{case}"
        );
    }
}

#[test]
fn a_test_of_a_later_form_is_not_in_this_stage() {
    let cases = [
        ("without a title", enter_with(|line| line.title = None)),
        (
            "with a round",
            enter_with(|line| {
                line.iter = Some(IterInfo {
                    index: 1,
                    count: None,
                    vars: Vec::new(),
                });
            }),
        ),
    ];
    for (case, line) in cases {
        let events = record(vec![line, leave(1, Flow::RanToEnd)]);
        assert_eq!(
            fold(&events),
            Err(FoldError::NotInThisStage { n: 1 }),
            "{case}"
        );
    }
    for segment in later_segments() {
        let line = enter_with(|line| line.step = deeper(segment));
        assert_eq!(
            fold(&record(vec![line])),
            Err(FoldError::NotInThisStage { n: 1 }),
            "{segment:?}"
        );
    }
}

#[test]
fn a_later_form_outside_a_test_is_not_in_this_stage_before_its_place() {
    // Each of these has no place in a stage-1 record (no test is open, or the path names no
    // open test); the form is looked at first.
    let file_setup = enter_with(|line| {
        line.scope = ScopeKind::FileSetup;
        line.step = step(&file(), 2, &[ScopeSeg::File, ScopeSeg::Setup]);
    });
    let mut lines = vec![file_setup];
    lines.extend(new_kinds());
    for line in lines {
        let events = record(vec![line.clone()]);
        assert_eq!(
            fold(&events),
            Err(FoldError::NotInThisStage { n: 1 }),
            "{line:?}"
        );
    }
    // The same `enter` of a step outside the test it names.
    let step_of_test_2 = enter_with(|line| {
        line.scope = ScopeKind::Step;
        line.step = step(
            &file(),
            24,
            &[ScopeSeg::File, ScopeSeg::Test(2), ScopeSeg::Step(1)],
        );
    });
    assert_eq!(
        fold(&record(vec![enter(1), step_of_test_2])),
        Err(FoldError::NotInThisStage { n: 2 })
    );
    // A stage-1 line without a place is still misplaced.
    assert_eq!(
        fold(&record(vec![done(in_body(1, 2))])),
        Err(FoldError::Misplaced { n: 1 })
    );
}

#[test]
fn number_source_and_tail_come_before_the_form() {
    let subscribe = new_kinds().remove(0);
    // After the tail.
    let mut events = record(Vec::new());
    events.push(hbs_record::Event {
        n: 2,
        source: Source::Simulated,
        body: subscribe.clone(),
    });
    assert_eq!(fold(&events), Err(FoldError::AfterTail { n: 2 }));
    // Another source.
    let mut events = record(vec![subscribe.clone()]);
    events[1].source = Source::Bench;
    assert_eq!(fold(&events), Err(FoldError::MixedSource { n: 1 }));
    // Another number.
    let mut events = record(vec![subscribe]);
    events[1].n = 7;
    assert_eq!(fold(&events), Err(FoldError::OutOfOrder { n: 7 }));
}

#[test]
fn a_header_with_packs_units_and_later_inputs_folds_as_before() {
    // The fold reads of the header only the record version and the target: what contract 29c
    // adds to the header changes no result.
    let EventBody::Header(mut header) = crate::support::record::header() else {
        panic!("header() gives a header");
    };
    header.packs = vec![
        hbs_record::PackItem::Pack(hbs_record::PackRef {
            id: hbs_schema::fixtures::type_name("std"),
            version: "1.0.0".to_owned(),
            digest: hbs_schema::fixtures::digest('d'),
            state: "not_verified".to_owned(),
        }),
        hbs_record::PackItem::NotRead {
            place: hbs_record::PackPlace::User,
        },
    ];
    header.units = vec![hbs_record::PackUnit {
        pack: hbs_schema::fixtures::type_name("demo"),
        unit: hbs_schema::UnitDecl {
            symbol: "rpm".to_owned(),
            dimension: "demo.rotation".to_owned(),
            factor: hbs_schema::fixtures::decimal(1, 0),
        },
    }];
    header.inputs.push(hbs_record::InputRef {
        kind: hbs_record::InputKind::Import,
        path: "*".to_owned(),
        input: hbs_schema::fixtures::digest('e'),
    });
    let lines = vec![
        enter(1),
        done(in_body(1, 2)),
        leave(1, Flow::RanToEnd),
        EventBody::Tail,
    ];
    let mut with = vec![EventBody::Header(header)];
    with.extend(lines.clone());
    let mut without = vec![crate::support::record::header()];
    without.extend(lines);
    let folded = fold(&numbered(with));
    assert!(folded.is_ok(), "{folded:?}");
    assert_eq!(folded, fold(&numbered(without)));
}
