//! A person's stop in a record of version 2 (FX-STOP, FR judgment D-1, FR-FNA-2, FR-FNA-3,
//! FR-FNB-13): the `stop` and `not_run` lines, the fold of a test a stop cut, of the tests it
//! left unrun and of the not-evaluated lines it left, the exit code, and the places these lines
//! do not have (a record of version 1, before a stop, inside an open scope). Each test names the
//! slip it catches. The records are built by hand on the support records of one test file.

use hbs_record::{
    CleanupFailure, ControlLoss, ControlLostEvent, Enter, EventBody, ExitCode, Flow, FoldError,
    Leave, NotRunEvent, NotRunReason, RECORD_VERSION, RunResult, ScopeKind, StopEvent, StopKind,
    exit_code, fold,
};
use hbs_schema::fixtures::step;
use hbs_schema::{ClockName, Nanos, NotEvaluatedReason, ScopeSeg, StepRef, Verdict};

use crate::support::record::{
    end_state, enter, file, header_version, in_body, in_setup, in_teardown, judged, leave,
    numbered, test_step,
};

const EARLIER_ERROR: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::EarlierError);

/// A record of `version`: the header, these lines, the confirmed end state, the tail.
fn record_of(version: u32, lines: Vec<EventBody>) -> Vec<hbs_record::Event> {
    let mut bodies = vec![header_version(version)];
    bodies.extend(lines);
    bodies.push(end_state("1", hbs_record::EndState::Confirmed));
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

/// The fold of a record of this version.
fn folded(lines: Vec<EventBody>) -> RunResult {
    match fold(&record_of(RECORD_VERSION, lines)) {
        Ok(result) => result,
        Err(error) => panic!("the stopped record does not fold: {error:?}"),
    }
}

fn stop(kind: StopKind, at: Option<StepRef>) -> EventBody {
    EventBody::Stop(StopEvent {
        kind,
        step: at,
        at: Nanos(5),
        clock: ClockName::Virtual,
    })
}

fn not_run(k: u32) -> EventBody {
    EventBody::NotRun(NotRunEvent {
        step: test_step(k),
        title: format!("Test {k}"),
        reason: NotRunReason::Stopped,
    })
}

/// The step `step:<k>` below test 1, opening at `line`, as the plan names it.
fn step_scope(line: u32) -> StepRef {
    step(
        &file(),
        line,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
    )
}

/// FR-FNA-2 and FR-FNA-3: a first stop during the body of test 1, after a passed check. The
/// engine leaves the rest of the body not evaluated, also the check of a step the stop left
/// unentered, and test 2 unrun. Catches: a fold that reads no stop (test 1 passed, exit 0, test
/// 2 gone), one that refuses the unentered step's line (rule 8 only after a failure), and a
/// verdict without the stop's kind.
#[test]
fn a_first_stop_in_the_body_aborts_the_test_with_its_kind_and_leaves_the_next_one_unrun() {
    let result = folded(vec![
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        stop(StopKind::Stop, Some(in_body(1, 2))),
        judged(in_body(1, 3), EARLIER_ERROR),
        judged(step_scope(6), EARLIER_ERROR),
        leave(1, Flow::StoppedOnError),
        not_run(2),
    ]);
    assert!(result.complete);
    assert_eq!(result.tests.len(), 1);
    let test = &result.tests[0];
    assert_eq!(test.verdict, Verdict::Aborted);
    assert_eq!(test.stopped, Some(StopKind::Stop));
    assert_eq!(test.checks, 1);
    assert!(!test.setup_failed && !test.cleanup_failed);
    assert_eq!(test.lines.len(), 3);
    assert_eq!(test.lines[2].step, step_scope(6));
    assert_eq!(
        result.not_run,
        [NotRunEvent {
            step: test_step(2),
            title: "Test 2".to_owned(),
            reason: NotRunReason::Stopped,
        }]
    );
    assert_eq!(result.stops.len(), 1);
    assert_eq!(result.stops[0].kind, StopKind::Stop);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A stop in the setup cuts the test: aborted, and its not-evaluated lines (of the setup and
/// of the body it never began) fail no setup. Catches the old fold, which made the test an error
/// with 준비 실패 out of the lines the stop left.
#[test]
fn a_stop_in_the_setup_aborts_the_test_and_fails_no_setup() {
    let result = folded(vec![
        enter(1),
        stop(StopKind::Stop, Some(in_setup(1, 1))),
        judged(in_setup(1, 2), EARLIER_ERROR),
        judged(in_body(1, 4), EARLIER_ERROR),
        judged(step_scope(6), EARLIER_ERROR),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &result.tests[0];
    assert_eq!(test.verdict, Verdict::Aborted);
    assert_eq!(test.stopped, Some(StopKind::Stop));
    assert!(!test.setup_failed);
    assert_eq!(test.checks, 0);
}

/// A first stop during the teardown lets the cleanup go on: the test keeps its verdict, and
/// only the run is stopped (exit 2). A second stop there skips the rest of the cleanup: a failed
/// cleanup of the kind `second_stop`, the verdict still the body's. Catches a stop that aborts a
/// test whose body was over, and a skipped cleanup that shows no failure.
#[test]
fn a_first_stop_in_the_teardown_cuts_nothing_and_a_second_one_fails_the_cleanup() {
    let first = folded(vec![
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        stop(StopKind::Stop, Some(in_teardown(1, 3))),
        leave(1, Flow::RanToEnd),
    ]);
    assert_eq!(first.tests[0].verdict, Verdict::Pass);
    assert_eq!(first.tests[0].stopped, None);
    assert!(!first.tests[0].cleanup_failed);
    assert!(first.cleanup_failures.is_empty());
    assert_eq!(exit_code(&first), ExitCode::Errored);
    let second = folded(vec![
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        stop(StopKind::Stop, Some(in_teardown(1, 3))),
        stop(StopKind::SecondStop, Some(in_teardown(1, 3))),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &second.tests[0];
    assert_eq!(test.verdict, Verdict::Pass);
    assert_eq!(test.stopped, None);
    assert!(test.cleanup_failed);
    assert_eq!(
        second.cleanup_failures,
        [CleanupFailure {
            n: 4,
            step: Some(in_teardown(1, 3)),
            kind: "second_stop".to_owned(),
        }]
    );
    assert_eq!(exit_code(&second), ExitCode::Errored);
}

/// Two stops while the body is under way: the second, which skips the cleanup, is the reason.
/// Catches a reason kept from the first stop alone.
#[test]
fn a_second_stop_in_the_body_is_the_reason_of_the_aborted_test() {
    let result = folded(vec![
        enter(1),
        stop(StopKind::Stop, Some(in_body(1, 2))),
        stop(StopKind::SecondStop, Some(in_body(1, 2))),
        leave(1, Flow::StoppedOnError),
        not_run(2),
    ]);
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert_eq!(result.tests[0].stopped, Some(StopKind::SecondStop));
    let kinds: Vec<_> = result.stops.iter().map(|stop| stop.kind).collect();
    assert_eq!(kinds, [StopKind::Stop, StopKind::SecondStop]);
}

/// A stop in a file's setup: the setup's root is aborted and no 파일 준비 실패 is set, and the
/// file's tests are unrun. Catches a stop that fails the file setup and a fold that refuses the
/// not-evaluated line of the setup's unentered step.
#[test]
fn a_stop_in_a_file_setup_aborts_its_root_and_fails_no_file_setup() {
    let root = step(&file(), 2, &[ScopeSeg::File, ScopeSeg::Setup]);
    let scope = |kind: ScopeKind, flow: Option<Flow>| match flow {
        None => EventBody::Enter(Enter {
            step: root.clone(),
            scope: kind,
            title: None,
            at: Nanos(0),
            clock: ClockName::Virtual,
            iter: None,
        }),
        Some(flow) => EventBody::Leave(Leave {
            step: root.clone(),
            scope: kind,
            flow,
            at: Nanos(5),
            clock: ClockName::Virtual,
            reason: None,
        }),
    };
    let unentered = step(
        &file(),
        4,
        &[ScopeSeg::File, ScopeSeg::Setup, ScopeSeg::Step(1)],
    );
    let result = folded(vec![
        scope(ScopeKind::FileSetup, None),
        stop(StopKind::Stop, Some(root.clone())),
        judged(root.clone(), EARLIER_ERROR),
        judged(unentered, EARLIER_ERROR),
        scope(ScopeKind::FileSetup, Some(Flow::StoppedOnError)),
        not_run(1),
        not_run(2),
    ]);
    assert!(result.tests.is_empty());
    assert_eq!(result.not_run.len(), 2);
    let file = &result.files[0];
    assert!(!file.setup_failed);
    let setup = file.setup.as_deref().unwrap();
    assert_eq!(setup.verdict, Verdict::Aborted);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A stop the engine took where no test or file scope stood (before the first test, between
/// tests, during the end safing) has no position and changes no test; the run still exits 2.
/// Catches a stopped run that exits 0 because every test it ran passed.
#[test]
fn a_stop_without_a_position_changes_no_test_and_folds_exit_2() {
    let result = folded(vec![
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        leave(1, Flow::RanToEnd),
        stop(StopKind::Stop, None),
        not_run(2),
    ]);
    assert_eq!(result.tests[0].verdict, Verdict::Pass);
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// The lines of version 2 stand nowhere in a record of version 1, and a `not_run` line stands
/// only after a stop, outside every scope, naming a test. A version-1 record without them folds
/// as before (the scenario tests). Catches a fold that reads the new lines in any record or
/// anywhere.
#[test]
fn the_lines_of_a_stop_have_no_place_out_of_their_version_or_turn() {
    let loss = EventBody::ControlLost(ControlLostEvent {
        reason: ControlLoss::ProtocolFault,
        step: None,
        engine_release: None,
        at: Nanos(5),
        clock: ClockName::Virtual,
    });
    for line in [stop(StopKind::Stop, None), loss.clone()] {
        assert_eq!(
            fold(&record_of(1, vec![line])),
            Err(FoldError::Misplaced { n: 1 })
        );
    }
    assert!(fold(&record_of(RECORD_VERSION, vec![loss])).is_ok_and(|run| run.control_lost));
    let misplaced = [
        // Version 1, after a stop it could not hold.
        (1, vec![not_run(1)], 1),
        // Before any stop.
        (RECORD_VERSION, vec![not_run(1)], 1),
        // Inside the open test.
        (
            RECORD_VERSION,
            vec![enter(1), stop(StopKind::Stop, None), not_run(2)],
            3,
        ),
        // A step that is no test's.
        (
            RECORD_VERSION,
            vec![
                stop(StopKind::Stop, None),
                EventBody::NotRun(NotRunEvent {
                    step: in_setup(2, 1),
                    title: "Test 2".to_owned(),
                    reason: NotRunReason::Stopped,
                }),
            ],
            2,
        ),
        // A stop whose step stands in no open scope.
        (
            RECORD_VERSION,
            vec![stop(StopKind::Stop, Some(in_body(1, 2)))],
            1,
        ),
    ];
    for (version, lines, n) in misplaced {
        assert_eq!(
            fold(&record_of(version, lines)),
            Err(FoldError::Misplaced { n }),
            "version {version}"
        );
    }
}

/// The spellings of the new tables (`hbs_record.md`, FX-STOP section). Catches another spelling
/// or a parse that is not the inverse.
#[test]
fn the_tables_of_a_stop_are_closed() {
    for (kind, text) in [
        (StopKind::Stop, "stop"),
        (StopKind::SecondStop, "second_stop"),
    ] {
        assert_eq!(kind.as_str(), text);
        assert_eq!(StopKind::parse(text), Some(kind));
    }
    assert_eq!(NotRunReason::Stopped.as_str(), "stopped");
    assert_eq!(NotRunReason::parse("stopped"), Some(NotRunReason::Stopped));
    assert_eq!(ControlLoss::ProtocolFault.as_str(), "protocol_fault");
    assert_eq!(
        ControlLoss::parse("protocol_fault"),
        Some(ControlLoss::ProtocolFault)
    );
    for text in ["Stop", "second stop", "first_stop", "Stopped", "protocol"] {
        assert_eq!(StopKind::parse(text), None);
        assert_eq!(NotRunReason::parse(text), None);
        assert_eq!(ControlLoss::parse(text), None);
    }
}

/// A stop at a breakpoint before a group call: its step is the call's, a scope not entered yet,
/// which stands in the nearest open scope (the test's body). Catches a fold that refuses such a
/// stop (the debug Stop of a run held before a call) as a line without its place.
#[test]
fn a_stop_at_a_call_not_entered_yet_stands_in_its_open_scope() {
    let call = step(
        &file(),
        13,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(13)],
    );
    let result = folded(vec![
        enter(1),
        stop(StopKind::Stop, Some(call.clone())),
        judged(call, EARLIER_ERROR),
        leave(1, Flow::StoppedOnError),
    ]);
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert_eq!(result.tests[0].stopped, Some(StopKind::Stop));
}

const STOPPED: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::Stopped);

/// FX-ENG2 (FX-STOP request 1, FR judgment D-1): the lines a person's stop cut are not
/// evaluated with the reason `stopped`, in the setup and in the body, in scopes entered and not
/// yet entered; they fail no setup and the test is aborted by the stop. The reason has no place
/// without a stop before it in its test, in a record of version 1, in a teardown (a first stop
/// cuts no cleanup), or with a line that blocked it (a stop is no failed line). Catches: a fold
/// that refuses the reason after a stop (the record the engine writes since FX-ENG2), and one
/// that takes it where no stop cut anything.
#[test]
fn the_lines_a_stop_cut_are_not_evaluated_stopped_and_only_after_a_stop() {
    let result = folded(vec![
        enter(1),
        stop(StopKind::Stop, Some(in_setup(1, 1))),
        judged(in_setup(1, 2), STOPPED),
        judged(in_body(1, 4), STOPPED),
        judged(step_scope(6), STOPPED),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &result.tests[0];
    assert_eq!(test.verdict, Verdict::Aborted);
    assert!(!test.setup_failed);
    assert_eq!(
        test.lines
            .iter()
            .map(|line| line.verdict)
            .collect::<Vec<_>>(),
        [STOPPED, STOPPED, STOPPED]
    );
    let blocked = EventBody::Verdict(hbs_record::VerdictEvent {
        unrun: Some(hbs_record::UnrunPlan {
            planned_step: step_scope(6),
            blocked_by: in_setup(1, 1),
        }),
        ..match judged(test_step(1), STOPPED) {
            EventBody::Verdict(verdict) => verdict,
            other => panic!("{other:?}"),
        }
    });
    let misplaced = [
        // No stop before it.
        (
            RECORD_VERSION,
            vec![enter(1), judged(in_body(1, 4), STOPPED)],
            2,
        ),
        // Version 1 holds no stop.
        (1, vec![enter(1), judged(in_body(1, 4), STOPPED)], 2),
        // A teardown a first stop does not cut.
        (
            RECORD_VERSION,
            vec![
                enter(1),
                stop(StopKind::Stop, Some(in_body(1, 1))),
                judged(in_teardown(1, 3), STOPPED),
            ],
            3,
        ),
        // A line that blocked it.
        (
            RECORD_VERSION,
            vec![
                enter(1),
                stop(StopKind::Stop, Some(in_setup(1, 1))),
                blocked,
            ],
            3,
        ),
    ];
    for (version, lines, n) in misplaced {
        assert_eq!(
            fold(&record_of(version, lines)),
            Err(FoldError::Misplaced { n }),
            "version {version}"
        );
    }
}
