//! FX-ENG5 (FR judgment 96 on the FX-END requests 3a and 3b), in records of version 3 built by
//! hand: the judging lines an end of the run cut, `not_evaluated` with that end as the reason,
//! and the `run_end` line of a later end. The fold takes a cut line after the line of its end
//! that cut the setup or the body of the open test or file scope (the `stop`, the `run_end`, the
//! `control_lost`); it fails no setup and counts no check. A lost port cuts no line the fold
//! takes: the engine writes none (`hbs_engine.md` 17.12.3). The fold keeps the first end as the
//! test's reason; a later end that skipped the cleanup is a failed cleanup of its spelling; the
//! same end is said once. Each test names the slip it catches.

use hbs_record::NotRunReason as End;
use hbs_record::{
    ControlLoss, ControlLostEvent, EventBody, ExitCode, FaultKind, Flow, FoldError, RECORD_VERSION,
    RunEndEvent, RunResult, StopEvent, StopKind, exit_code, fold,
};
use hbs_schema::fixtures::step;
use hbs_schema::{ClockName, Nanos, NotEvaluatedReason, ScopeSeg, StepRef, Verdict};

use crate::support::record::{
    end_state, enter, fault, file, header_version, in_body, in_setup, in_teardown, judged, leave,
    numbered,
};

/// Every end a judging line can be cut by, with the reason of the line (a lost port is not one).
const ENDS: [(End, NotEvaluatedReason); 9] = [
    (End::Stopped, NotEvaluatedReason::Stopped),
    (End::SafetyRequested, NotEvaluatedReason::SafetyRequested),
    (End::ControlLost, NotEvaluatedReason::ControlLost),
    (End::IdleExpired, NotEvaluatedReason::IdleExpired),
    (End::PauseExpired, NotEvaluatedReason::PauseExpired),
    (End::SafePlanUnstored, NotEvaluatedReason::SafePlanUnstored),
    (End::Suspended, NotEvaluatedReason::Suspended),
    (End::IdentityMismatch, NotEvaluatedReason::IdentityMismatch),
    (End::RunError, NotEvaluatedReason::RunError),
];

/// A record of `version`: the header, these lines, the confirmed end state, the tail.
fn record_of(version: u32, lines: Vec<EventBody>) -> Vec<hbs_record::Event> {
    let mut bodies = vec![header_version(version)];
    bodies.extend(lines);
    bodies.push(end_state("1", hbs_record::EndState::Confirmed));
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

fn folded(lines: Vec<EventBody>) -> RunResult {
    match fold(&record_of(RECORD_VERSION, lines)) {
        Ok(result) => result,
        Err(error) => panic!("the cut record does not fold: {error:?}"),
    }
}

fn misplaced(version: u32, lines: Vec<EventBody>, n: u64) {
    assert_eq!(
        fold(&record_of(version, lines)),
        Err(FoldError::Misplaced { n }),
        "version {version}"
    );
}

fn run_end(reason: End, at: Option<StepRef>) -> EventBody {
    EventBody::RunEnd(RunEndEvent {
        reason,
        step: at,
        at: Nanos(5),
        clock: ClockName::Virtual,
    })
}

/// The line that says `end` where it found the run: its own line (a stop, a control loss, the
/// fault of a lost port, which has no place to say) or its `run_end`.
fn said(end: End, at: StepRef) -> EventBody {
    match end {
        End::Stopped => EventBody::Stop(StopEvent {
            kind: StopKind::Stop,
            step: Some(at),
            at: Nanos(5),
            clock: ClockName::Virtual,
        }),
        End::ControlLost => EventBody::ControlLost(ControlLostEvent {
            reason: ControlLoss::Eof,
            step: Some(at),
            engine_release: None,
            at: Nanos(5),
            clock: ClockName::Virtual,
        }),
        End::PortLost => fault(FaultKind::PortLost),
        other => run_end(other, Some(at)),
    }
}

/// The step `step:1` below test 1, opening at `line`: a scope the end left unentered.
fn step_scope(line: u32) -> StepRef {
    step(
        &file(),
        line,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
    )
}

/// Each end cuts the setup of test 1: the rest of the setup, a line of the body and one of a
/// step the end left unentered are `not_evaluated(<the end>)` after its line. They are the
/// test's lines, they count no check, and no setup failed but for the end the record reads as a
/// failure of the setup where it stands (a lost control side). Catches: a fold that
/// refuses the reasons of version 3 (the record the engine writes since FX-ENG5), and a cut line
/// that fails the setup or counts a check.
#[test]
fn the_lines_an_end_cut_are_not_evaluated_for_it_after_its_line() {
    for (end, reason) in ENDS {
        let cut = Verdict::NotEvaluated(reason);
        let result = folded(vec![
            enter(1),
            said(end, in_setup(1, 1)),
            judged(in_setup(1, 2), cut),
            judged(in_body(1, 4), cut),
            judged(step_scope(6), cut),
            leave(1, Flow::StoppedOnError),
        ]);
        let test = &result.tests[0];
        assert_eq!(
            test.lines
                .iter()
                .map(|line| (line.step.line, line.verdict))
                .collect::<Vec<_>>(),
            [(12, cut), (14, cut), (6, cut)],
            "{end:?}"
        );
        assert_eq!(test.checks, 0, "{end:?}");
        // A control loss in a setup is its failure in the record (as before FX-ENG5).
        let failed = end == End::ControlLost;
        assert_eq!(test.setup_failed, failed, "{end:?}");
        assert_ne!(test.verdict, Verdict::Pass, "{end:?}");
        assert_ne!(exit_code(&result), ExitCode::Clean, "{end:?}");
    }
}

/// The places a cut line does not have: before the line of its end, after the line of another
/// end, in a teardown (an end that skips a cleanup is its failure, and no line of it is
/// written), with a line that blocked it (an end is no failed line), after a lost port (the
/// engine leaves its scopes `port_lost` and writes no line it cut), and in a record of version 1
/// or 2 (even after a control loss, a line those versions hold). Catches a fold that takes the
/// reason of an end where that end cut nothing.
#[test]
fn a_cut_line_has_no_place_without_its_end_before_it() {
    let make_safe = Verdict::NotEvaluated(NotEvaluatedReason::SafetyRequested);
    // No end before it.
    misplaced(
        RECORD_VERSION,
        vec![enter(1), judged(in_body(1, 4), make_safe)],
        2,
    );
    // Another end cut the body.
    misplaced(
        RECORD_VERSION,
        vec![
            enter(1),
            run_end(End::Suspended, Some(in_body(1, 1))),
            judged(in_body(1, 4), make_safe),
        ],
        3,
    );
    // The end skipped the cleanup: it cut no line of it.
    misplaced(
        RECORD_VERSION,
        vec![
            enter(1),
            run_end(End::SafetyRequested, Some(in_teardown(1, 3))),
            judged(in_teardown(1, 4), make_safe),
        ],
        3,
    );
    // The end cut the body: a line of the teardown is none of its.
    misplaced(
        RECORD_VERSION,
        vec![
            enter(1),
            run_end(End::SafetyRequested, Some(in_body(1, 1))),
            judged(in_teardown(1, 4), make_safe),
        ],
        3,
    );
    // A line that blocked it.
    let EventBody::Verdict(mut blocked) = judged(step_scope(6), make_safe) else {
        unreachable!();
    };
    blocked.step = in_body(1, 0);
    blocked.unrun = Some(hbs_record::UnrunPlan {
        planned_step: step_scope(6),
        blocked_by: in_setup(1, 1),
    });
    misplaced(
        RECORD_VERSION,
        vec![
            enter(1),
            run_end(End::SafetyRequested, Some(in_setup(1, 1))),
            EventBody::Verdict(blocked),
        ],
        3,
    );
    // A lost port cuts no line the fold takes, in any version.
    for version in [1, 2, RECORD_VERSION] {
        misplaced(
            version,
            vec![
                enter(1),
                said(End::PortLost, in_body(1, 1)),
                judged(
                    in_body(1, 4),
                    Verdict::NotEvaluated(NotEvaluatedReason::PortLost),
                ),
            ],
            3,
        );
    }
    // Versions 1 and 2 have no reason of another end, though they hold a control loss.
    for version in [1, 2] {
        misplaced(
            version,
            vec![
                enter(1),
                said(End::ControlLost, in_body(1, 1)),
                judged(
                    in_body(1, 4),
                    Verdict::NotEvaluated(NotEvaluatedReason::ControlLost),
                ),
            ],
            3,
        );
    }
}

/// FX-END request 3a: a person's first stop in the body, then "make safe" in the cleanup it let
/// run. The test keeps the stop as its reason (the first end), the later end is a failed cleanup
/// of `safety_requested` and a fact of the record (`RunResult::ends`), and the run exits 2. A
/// second line of the same end has no place. Catches: a fold that refuses a second `run_end` of
/// another end, one that lets the later end take the test's reason, a skipped cleanup without
/// its failure, and two lines of one end.
#[test]
fn a_later_end_is_a_fact_and_fails_the_cleanup_it_skipped() {
    let stop = said(End::Stopped, in_body(1, 1));
    let result = folded(vec![
        enter(1),
        judged(in_body(1, 0), Verdict::Pass),
        stop.clone(),
        judged(
            in_body(1, 4),
            Verdict::NotEvaluated(NotEvaluatedReason::Stopped),
        ),
        run_end(End::SafetyRequested, Some(in_teardown(1, 7))),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &result.tests[0];
    assert_eq!(
        (test.verdict, test.cut_by, test.stopped, test.cleanup_failed),
        (
            Verdict::Aborted,
            Some(End::Stopped),
            Some(StopKind::Stop),
            true
        )
    );
    assert_eq!(
        result
            .cleanup_failures
            .iter()
            .map(|failure| failure.kind.as_str())
            .collect::<Vec<_>>(),
        ["safety_requested"]
    );
    assert_eq!(
        result.ends.iter().map(|end| end.reason).collect::<Vec<_>>(),
        [End::SafetyRequested]
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
    // A later end that cut the body after the run's end: the first stays the reason.
    let both = folded(vec![
        enter(1),
        run_end(End::Suspended, Some(in_body(1, 1))),
        run_end(End::SafetyRequested, Some(in_body(1, 2))),
        judged(
            in_body(1, 4),
            Verdict::NotEvaluated(NotEvaluatedReason::SafetyRequested),
        ),
        leave(1, Flow::StoppedOnError),
    ]);
    assert_eq!(both.tests[0].cut_by, Some(End::Suspended));
    assert_eq!(both.ends.len(), 2);
    // The same end twice.
    misplaced(
        RECORD_VERSION,
        vec![
            enter(1),
            stop,
            run_end(End::SafetyRequested, Some(in_teardown(1, 7))),
            run_end(End::SafetyRequested, None),
        ],
        4,
    );
}
