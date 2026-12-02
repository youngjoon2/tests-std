//! FX-ENG4 (FR judgment 96, the requests 1 and 3 of FX-ENG2): the `not_run` line of every end
//! of a run, beside a person's stop, and the `let` lines of a code command's output and of a
//! copied name, in a record of version 2. The tables, the places the lines have and do not have,
//! and the exit code. Each test names the slip it catches; the records are built by hand.

use hbs_record::{
    ControlLoss, ControlLostEvent, EndState, EventBody, ExitCode, FaultKind, Flow, FoldError,
    LetEvent, LetSource, LineValue, NotRunEvent, NotRunReason, RECORD_VERSION, RunResult,
    StopEvent, StopKind, exit_code, fold,
};
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, Nanos, Origin, Source, StepRef, Value};

use crate::support::record::{
    end_state, enter, fault, header_of, header_version, in_body, leave, numbered, numbered_as,
    test_step,
};

/// Every reason, with its spelling (`hbs_record.md`, the FX-ENG4 section of record version 2).
const REASONS: [(NotRunReason, &str); 10] = [
    (NotRunReason::Stopped, "stopped"),
    (NotRunReason::SafetyRequested, "safety_requested"),
    (NotRunReason::ControlLost, "control_lost"),
    (NotRunReason::PortLost, "port_lost"),
    (NotRunReason::IdleExpired, "idle_expired"),
    (NotRunReason::PauseExpired, "pause_expired"),
    (NotRunReason::SafePlanUnstored, "safe_plan_unstored"),
    (NotRunReason::Suspended, "suspended"),
    (NotRunReason::IdentityMismatch, "identity_mismatch"),
    (NotRunReason::RunError, "run_error"),
];

/// The table is closed: each reason has its spelling, `parse` is its inverse, and no other
/// text is one. Catches another spelling, a parse that is not the inverse, a reason left out.
#[test]
fn the_reasons_of_an_unrun_test_are_a_closed_table() {
    for (reason, text) in REASONS {
        assert_eq!(reason.as_str(), text);
        assert_eq!(NotRunReason::parse(text), Some(reason));
    }
    for text in [
        "Safety_requested",
        "safety requested",
        "control",
        "lost",
        "expired",
        "error",
        "",
    ] {
        assert_eq!(NotRunReason::parse(text), None, "{text}");
    }
}

fn not_run(reason: NotRunReason) -> EventBody {
    EventBody::NotRun(NotRunEvent {
        step: test_step(2),
        title: "Test 2".to_owned(),
        reason,
    })
}

/// The line of the end that comes before the `not_run` line in every record of that end, when
/// the end has one.
fn end_line(reason: NotRunReason) -> Option<EventBody> {
    match reason {
        NotRunReason::Stopped => Some(EventBody::Stop(StopEvent {
            kind: StopKind::Stop,
            step: None,
            at: Nanos(5),
            clock: ClockName::Virtual,
        })),
        NotRunReason::ControlLost => Some(EventBody::ControlLost(ControlLostEvent {
            reason: ControlLoss::Eof,
            step: None,
            engine_release: None,
            at: Nanos(5),
            clock: ClockName::Virtual,
        })),
        NotRunReason::PortLost => Some(fault(FaultKind::PortLost)),
        _ => None,
    }
}

/// A record of `version`: the header, test 1 run and left, `lines`, a confirmed end state, the
/// tail.
fn after_test_1(version: u32, lines: Vec<EventBody>) -> Vec<hbs_record::Event> {
    let mut bodies = vec![header_version(version), enter(1), leave(1, Flow::RanToEnd)];
    bodies.extend(lines);
    bodies.push(end_state("1", EndState::Confirmed));
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

fn folded(version: u32, lines: Vec<EventBody>) -> RunResult {
    match fold(&after_test_1(version, lines)) {
        Ok(result) => result,
        Err(error) => panic!("the record does not fold: {error:?}"),
    }
}

/// Each reason: the `not_run` line after its end's line (when the end has one) folds into
/// `RunResult::not_run`, the test is in no test result, and the run exits 2 though test 1 ran to
/// its end without a check (exit 3 before) and every channel is confirmed. Catches a fold that
/// takes only the reason `stopped` (FX-STOP refused the others), and an exit code that does not
/// read the cut run (a "make safe" folded to 0 or 3).
#[test]
fn a_test_any_end_left_unrun_folds_and_exits_2() {
    for (reason, _) in REASONS {
        let mut lines: Vec<EventBody> = end_line(reason).into_iter().collect();
        lines.push(not_run(reason));
        let result = folded(RECORD_VERSION, lines);
        assert_eq!(
            result.not_run,
            [NotRunEvent {
                step: test_step(2),
                title: "Test 2".to_owned(),
                reason,
            }],
            "{reason:?}"
        );
        assert_eq!(result.tests.len(), 1);
        assert_eq!(exit_code(&result), ExitCode::Errored, "{reason:?}");
    }
}

/// An unrun test of a bench run whose end state is not confirmed exits 4: that code comes first
/// (design 7). Catches the 2 of the cut put before the 4.
#[test]
fn an_unconfirmed_end_state_comes_before_the_cut() {
    let EventBody::Header(mut header) = header_of(Source::Bench) else {
        panic!("no header");
    };
    header.record = RECORD_VERSION;
    let mut bodies = vec![EventBody::Header(header)];
    bodies.push(fault(FaultKind::PortLost));
    bodies.push(not_run(NotRunReason::PortLost));
    bodies.push(end_state("1", EndState::Unknown));
    bodies.push(EventBody::Tail);
    let result = match fold(&numbered_as(Source::Bench, bodies)) {
        Ok(result) => result,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(exit_code(&result), ExitCode::Unconfirmed);
}

/// The places a `not_run` line does not have: a reason whose end has its own line, without that
/// line before it (a lost control side without `control_lost`, a lost port without its fault, a
/// stop without `stop`), inside an open test, and any reason in a record of version 1. Catches a
/// fold that takes an end the record does not say, or the line anywhere.
#[test]
fn an_unrun_test_has_no_place_before_its_end_or_out_of_version_2() {
    let cases: Vec<(u32, Vec<EventBody>, u64)> = vec![
        (RECORD_VERSION, vec![not_run(NotRunReason::ControlLost)], 3),
        (RECORD_VERSION, vec![not_run(NotRunReason::PortLost)], 3),
        (RECORD_VERSION, vec![not_run(NotRunReason::Stopped)], 3),
        // A fault of another kind is no lost port.
        (
            RECORD_VERSION,
            vec![
                fault(FaultKind::SimNotExited),
                not_run(NotRunReason::PortLost),
            ],
            4,
        ),
        // Inside the open test 2.
        (
            RECORD_VERSION,
            vec![enter(2), not_run(NotRunReason::SafetyRequested)],
            4,
        ),
        (1, vec![not_run(NotRunReason::SafetyRequested)], 3),
        (1, vec![not_run(NotRunReason::RunError)], 3),
    ];
    for (version, lines, n) in cases {
        assert_eq!(
            fold(&after_test_1(version, lines.clone())),
            Err(FoldError::Misplaced { n }),
            "version {version}: {lines:?}"
        );
    }
}

fn let_event(source: LetSource, origin: Option<Origin>) -> LetEvent {
    LetEvent {
        step: in_body(1, 2),
        name: name("w"),
        source,
        value: LineValue::Known(Value::Int(3)),
        origin,
        computed_from: None,
        evidence: None,
        clock: None,
    }
}

fn let_line(source: LetSource, origin: Option<Origin>) -> EventBody {
    EventBody::Let(let_event(source, origin))
}

fn sources() -> [LetSource; 3] {
    [
        LetSource::Reading {
            role: name("main"),
            reading: name("voltage"),
        },
        LetSource::Command {
            command: "demo.spin_sample@1".to_owned(),
            output: name("speed"),
        },
        LetSource::From(name("v")),
    ]
}

/// FR-FNA-25: the `let` of a command output and of a copied name stands where its step is in a
/// record of version 2, gives no verdict and folds as any `let`; in version 1 only the `let` of
/// a reading has a place (the two others are spellings of version 2). Catches a fold that takes
/// the new lines in an old record, or refuses them in a new one.
#[test]
fn the_let_of_a_command_output_or_a_copy_stands_in_version_2() {
    for (index, source) in sources().into_iter().enumerate() {
        let line = let_line(source, Some(Origin::Measured));
        let bodies = |version| {
            let mut bodies = vec![header_version(version), enter(1), line.clone()];
            bodies.push(leave(1, Flow::RanToEnd));
            bodies.push(end_state("1", EndState::Confirmed));
            bodies.push(EventBody::Tail);
            numbered(bodies)
        };
        let result = match fold(&bodies(RECORD_VERSION)) {
            Ok(result) => result,
            Err(error) => panic!("{index}: {error:?}"),
        };
        assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::NoVerdict);
        assert_eq!(result.tests[0].checks, 0);
        let old = fold(&bodies(1));
        if index == 0 {
            assert!(old.is_ok());
        } else {
            assert_eq!(old, Err(FoldError::Misplaced { n: 2 }), "{index}");
        }
    }
}

/// A `let` line outside the open test has no place whatever its source. Catches a new source
/// taken anywhere.
#[test]
fn the_let_of_any_source_stands_in_its_test() {
    for source in sources() {
        let stray = EventBody::Let(LetEvent {
            step: StepRef {
                line: 99,
                ..test_step(2)
            },
            ..let_event(source, None)
        });
        assert_eq!(
            fold(&after_test_1(RECORD_VERSION, vec![stray])),
            Err(FoldError::Misplaced { n: 3 })
        );
    }
}
