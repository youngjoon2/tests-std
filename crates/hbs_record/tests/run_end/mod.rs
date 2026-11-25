//! The line of a run's end that has no line of its own, in a record of version 3 (FX-END, FR
//! judgment 96 on the FX-ENG4 request 1, `hbs_record.md` 「끝 자체를 적는 줄」): the fold of the
//! test it cut, of a cleanup it cut, of an end outside every test, the exit code, the first end as
//! the test's reason, and the places the line does not have (a record of version 1 or 2, a reason
//! said by its own line, a step outside the open test). Each test names the slip it catches. The
//! records are built by hand on the support records of one test file.

use hbs_record::{
    Enter, EventBody, ExitCode, Flow, FoldError, NotRunEvent, NotRunReason, RECORD_VERSION,
    RunEndEvent, RunResult, ScopeKind, StopEvent, StopKind, exit_code, fold,
};
use hbs_schema::fixtures::step;
use hbs_schema::{ClockName, Nanos, ScopeSeg, StepRef, Verdict};

use crate::support::record::{
    end_state, enter, file, header_version, in_body, in_setup, in_teardown, judged, leave,
    numbered, test_step,
};

/// Every end without a line of its own.
const ENDS: [NotRunReason; 7] = [
    NotRunReason::SafetyRequested,
    NotRunReason::IdleExpired,
    NotRunReason::PauseExpired,
    NotRunReason::SafePlanUnstored,
    NotRunReason::Suspended,
    NotRunReason::IdentityMismatch,
    NotRunReason::RunError,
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
        Err(error) => panic!("the ended record does not fold: {error:?}"),
    }
}

fn run_end(reason: NotRunReason, at: Option<StepRef>) -> EventBody {
    EventBody::RunEnd(RunEndEvent {
        reason,
        step: at,
        at: Nanos(5),
        clock: ClockName::Virtual,
    })
}

/// The end of each kind in the body of the run's last test, after a passed check: the test is
/// 중단 with that end as its reason, nothing failed (no failed setup or cleanup), the check
/// stays counted, no test is unrun, and the run exits 2. Catches the fold before FX-END: the
/// test 통과 and exit 0 (nothing said the run was cut), a reason left out or another, a cut that
/// fails the setup.
#[test]
fn an_end_in_the_body_of_the_last_test_aborts_it_with_the_end_as_its_reason() {
    for reason in ENDS {
        let result = folded(vec![
            enter(1),
            judged(in_body(1, 1), Verdict::Pass),
            run_end(reason, Some(in_body(1, 2))),
            leave(1, Flow::StoppedOnError),
        ]);
        let [test] = result.tests.as_slice() else {
            panic!("{:#?}", result.tests);
        };
        assert_eq!(
            (test.verdict, test.cut_by, test.stopped, test.checks),
            (Verdict::Aborted, Some(reason), None, 1),
            "{reason:?}"
        );
        assert!(!test.setup_failed && !test.cleanup_failed);
        assert!(result.not_run.is_empty());
        assert_eq!(result.ends.len(), 1);
        assert_eq!(exit_code(&result), ExitCode::Errored, "{reason:?}");
    }
}

/// The end in the setup cuts the test without a failed setup; in a step it aborts that step
/// too. Catches a cut setup read as 준비 실패, a step not aborted.
#[test]
fn an_end_in_a_setup_or_a_step_aborts_them_and_fails_nothing() {
    let setup = folded(vec![
        enter(1),
        run_end(NotRunReason::SafetyRequested, Some(in_setup(1, 1))),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &setup.tests[0];
    assert_eq!(test.verdict, Verdict::Aborted);
    assert!(!test.setup_failed);
    let step_scope = step(
        &file(),
        15,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
    );
    let in_step = folded(vec![
        enter(1),
        EventBody::Enter(Enter {
            step: step_scope.clone(),
            scope: ScopeKind::Step,
            title: Some("Inner".to_owned()),
            at: Nanos(0),
            clock: ClockName::Virtual,
            iter: None,
        }),
        run_end(NotRunReason::Suspended, Some(step_scope.clone())),
        EventBody::Leave(hbs_record::Leave {
            step: step_scope,
            scope: ScopeKind::Step,
            flow: Flow::StoppedOnError,
            reason: None,
            at: Nanos(5),
            clock: ClockName::Virtual,
        }),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &in_step.tests[0];
    assert_eq!(
        (test.verdict, test.cut_by),
        (Verdict::Aborted, Some(NotRunReason::Suspended))
    );
    assert_eq!(test.scopes[0].verdict, Verdict::Aborted);
}

/// The end in the teardown skipped the rest of the cleanup: a failed cleanup of the end's
/// spelling, the body's verdict kept, no reason of a cut, exit 2. Catches an end that aborts a
/// test whose body was over, and a skipped cleanup that shows no failure.
#[test]
fn an_end_in_the_teardown_fails_the_cleanup_and_keeps_the_verdict() {
    let result = folded(vec![
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        run_end(NotRunReason::SafetyRequested, Some(in_teardown(1, 3))),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &result.tests[0];
    assert_eq!((test.verdict, test.cut_by), (Verdict::Pass, None));
    assert!(test.cleanup_failed);
    assert_eq!(
        result
            .cleanup_failures
            .iter()
            .map(|failure| (failure.step.clone(), failure.kind.as_str()))
            .collect::<Vec<_>>(),
        [(Some(in_teardown(1, 3)), "safety_requested")]
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// An end without a place (before the first test, between tests, during the end safing)
/// changes no test, and the run still exits 2: it was cut. The tests it left are `not_run`
/// with its reason after it. Catches an end that only counts when it cut a test (a run ended at
/// its start would read as one that ran nothing, exit 3).
#[test]
fn an_end_without_a_place_changes_no_test_and_exits_2() {
    let result = folded(vec![
        run_end(NotRunReason::IdleExpired, None),
        EventBody::NotRun(NotRunEvent {
            step: test_step(1),
            title: "Test 1".to_owned(),
            reason: NotRunReason::IdleExpired,
        }),
    ]);
    assert!(result.tests.is_empty());
    assert_eq!(result.ends[0].step, None);
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(exit_code(&result), ExitCode::Errored);
    let after = folded(vec![
        enter(1),
        judged(in_body(1, 1), Verdict::Pass),
        leave(1, Flow::RanToEnd),
        run_end(NotRunReason::RunError, None),
    ]);
    assert_eq!(after.tests[0].verdict, Verdict::Pass);
    assert_eq!(exit_code(&after), ExitCode::Errored);
}

/// The first end that cut the test is its reason: a "make safe" before a person's stop keeps
/// `safety_requested` (the stop's kind is still kept in `stopped`), and a stop before a
/// `run_end` keeps `stopped`. Catches a later end that writes over the one that cut the test.
#[test]
fn the_first_end_that_cut_the_test_is_its_reason() {
    let stop = |at| {
        EventBody::Stop(StopEvent {
            kind: StopKind::Stop,
            step: Some(at),
            at: Nanos(6),
            clock: ClockName::Virtual,
        })
    };
    let safe_first = folded(vec![
        enter(1),
        run_end(NotRunReason::SafetyRequested, Some(in_body(1, 1))),
        stop(in_body(1, 1)),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &safe_first.tests[0];
    assert_eq!(
        (test.cut_by, test.stopped),
        (Some(NotRunReason::SafetyRequested), Some(StopKind::Stop))
    );
    let stop_first = folded(vec![
        enter(1),
        stop(in_body(1, 1)),
        run_end(NotRunReason::SafetyRequested, Some(in_body(1, 2))),
        leave(1, Flow::StoppedOnError),
    ]);
    let test = &stop_first.tests[0];
    assert_eq!(
        (test.cut_by, test.stopped),
        (Some(NotRunReason::Stopped), Some(StopKind::Stop))
    );
}

/// The places a `run_end` line does not have: a record of version 1 or 2 (the line is of
/// version 3), a reason a line of its own says (a stop, a lost control side, a lost port), a
/// step where no test is open, a step of another test than the open one. Catches a fold that
/// takes a line its record's version has no place for, two lines for one end, a cut of a test
/// the end did not find.
#[test]
fn a_run_end_line_has_no_place_out_of_its_version_reason_or_test() {
    let misplaced = |version: u32, lines: Vec<EventBody>| {
        let record = record_of(version, lines);
        assert!(
            matches!(fold(&record), Err(FoldError::Misplaced { .. })),
            "{record:#?}"
        );
    };
    for version in [1, 2] {
        misplaced(version, vec![run_end(NotRunReason::SafetyRequested, None)]);
    }
    for own in [
        NotRunReason::Stopped,
        NotRunReason::ControlLost,
        NotRunReason::PortLost,
    ] {
        misplaced(RECORD_VERSION, vec![run_end(own, None)]);
    }
    misplaced(
        RECORD_VERSION,
        vec![run_end(NotRunReason::Suspended, Some(in_body(1, 1)))],
    );
    misplaced(
        RECORD_VERSION,
        vec![
            enter(1),
            run_end(NotRunReason::Suspended, Some(in_body(2, 1))),
            leave(1, Flow::StoppedOnError),
        ],
    );
}
