//! Record version 5, rules 1 to 3 of a run suite (contract change P2-C, ADR 0058;
//! `hbs_record.md`, "기록 판 5"), folded from small records built by hand: the suite's setup
//! before every test, its teardown after every one, its stop right after the test it names,
//! the tests it left unrun, a failed setup, and the exit code a suite's stop does not raise to 2.
//! The incremental fold of one test (`TestFold`), which the engine's stop policy reads, gives
//! the record's verdict. Each test names its slip.

use hbs_record::version5::{SuiteHeader, SuiteStopEvent};
use hbs_record::{
    ControlLoss, ControlLostEvent, Enter, Event, EventBody, ExitCode, Flow, FoldError, Header,
    InputKind, InputRef, Leave, LineOutcome, NotRunEvent, NotRunReason, ReleaseScope,
    ResourceEvent, ResourceOp, ResourceOutcome, ScopeKind, TestFold, exit_code, fold,
};
use hbs_schema::fixtures::{digest, name, step};
use hbs_schema::{
    ClockName, InconclusiveReason, Nanos, ScopeSeg, Source, StepRef, StopOn, Verdict, VerdictKind,
};

use crate::support::record::{
    done, enter, file, header_version, in_body, judged, leave, numbered, safe, test_step,
};

fn scope_step(part: ScopeSeg, line: u32) -> StepRef {
    step(&digest('8'), line, &[ScopeSeg::Suite, part])
}

/// The header of a suite run of record version 5 with these stop words.
fn suite_header(stop_on: Vec<StopOn>) -> EventBody {
    let EventBody::Header(mut header) = header_version(5) else {
        panic!("not a header");
    };
    header.suite = Some(SuiteHeader {
        name: name("nightly"),
        input: digest('9'),
        stop_on,
    });
    EventBody::Header(header)
}

fn suite_enter(kind: ScopeKind, part: ScopeSeg) -> EventBody {
    EventBody::Enter(Enter {
        step: scope_step(part, 3),
        scope: kind,
        title: None,
        at: Nanos(0),
        clock: ClockName::Virtual,
        iter: None,
    })
}

fn suite_leave(kind: ScopeKind, part: ScopeSeg) -> EventBody {
    EventBody::Leave(Leave {
        step: scope_step(part, 3),
        scope: kind,
        flow: Flow::RanToEnd,
        at: Nanos(0),
        clock: ClockName::Virtual,
        reason: None,
    })
}

fn setup_lines(verdict: Verdict) -> Vec<EventBody> {
    vec![
        suite_enter(ScopeKind::SuiteSetup, ScopeSeg::Setup),
        judged(scope_step(ScopeSeg::Setup, 4), verdict),
        suite_leave(ScopeKind::SuiteSetup, ScopeSeg::Setup),
    ]
}

fn teardown_lines() -> Vec<EventBody> {
    vec![
        suite_enter(ScopeKind::SuiteTeardown, ScopeSeg::Teardown),
        done(scope_step(ScopeSeg::Teardown, 7)),
        suite_leave(ScopeKind::SuiteTeardown, ScopeSeg::Teardown),
    ]
}

fn suite_stop(k: u32, verdict: VerdictKind) -> EventBody {
    EventBody::SuiteStop(SuiteStopEvent {
        step: test_step(k),
        verdict,
        at: Nanos(0),
        clock: ClockName::Virtual,
    })
}

fn not_run(k: u32, reason: NotRunReason) -> EventBody {
    EventBody::NotRun(NotRunEvent {
        step: test_step(k),
        title: format!("Test {k}"),
        reason,
    })
}

/// Test `k` with one body line of `verdict`.
fn test_of(k: u32, verdict: Verdict) -> Vec<EventBody> {
    vec![
        enter(k),
        judged(in_body(k, 1), verdict),
        leave(k, Flow::RanToEnd),
    ]
}

fn whole(header: EventBody, lines: Vec<Vec<EventBody>>) -> Vec<Event> {
    let mut bodies = vec![header];
    bodies.extend(lines.into_iter().flatten());
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

/// The record of a suite stopped by its first test's fail: setup, the failed test, the stop,
/// the second test unrun, the teardown.
fn stopped_suite() -> Vec<Vec<EventBody>> {
    vec![
        setup_lines(Verdict::Pass),
        test_of(1, Verdict::Fail),
        vec![
            suite_stop(1, VerdictKind::Fail),
            not_run(2, NotRunReason::SuiteStopped),
        ],
        teardown_lines(),
    ]
}

/// A suite stopped by its policy folds: its stop names the failed test, the second test is
/// unrun with `suite_stopped`, the suite's scope holds its setup and teardown, and the exit code
/// is 1 (the stop is no end of the run). Catches a stop folded as a run's end (2), and a stop or
/// an unrun test lost from the result.
#[test]
fn a_suite_stopped_by_its_policy_folds_and_exits_1() {
    let result = fold(&whole(suite_header(vec![StopOn::Fail]), stopped_suite()))
        .unwrap_or_else(|error| panic!("the stopped suite does not fold: {error:?}"));
    assert_eq!(
        result
            .suite_stop
            .as_ref()
            .map(|stop| (stop.step.clone(), stop.verdict)),
        Some((test_step(1), VerdictKind::Fail))
    );
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(result.not_run[0].reason, NotRunReason::SuiteStopped);
    assert_eq!(result.tests.len(), 1);
    assert_eq!(result.tests[0].verdict, Verdict::Fail);
    assert!(!result.suite_setup_failed);
    let scope = result.suite_scope.as_ref().expect("the suite's scope");
    assert!(scope.setup.is_some() && scope.teardown.is_some());
    assert_eq!(scope.input, digest('8'));
    assert!(
        result.files.is_empty(),
        "the suite's scope is no file scope"
    );
    assert_eq!(exit_code(&result), ExitCode::Failed);
    // The same unrun test for another end is 2, as before.
    let mut ended = result.clone();
    ended.not_run[0].reason = NotRunReason::Stopped;
    assert_eq!(exit_code(&ended), ExitCode::Errored);
}

/// Where a suite's lines stand (rules 1 to 3): each misplaced line is the fold's `Misplaced` at
/// its number. Catches a `suite_stop` that is not right after its test's `leave`, of another
/// verdict than the test's, of a verdict no stop word names, twice, or in a record without the
/// header's `suite`; a test entered after the stop (one that ran or one written `enter` and
/// `leave` only: every selected test after the stop is unrun, J143); an unrun `suite_stopped`
/// before the stop; a suite setup after a test; a test after the suite's teardown began; a suite
/// path on a file scope.
#[test]
fn each_misplaced_suite_line_does_not_fold() {
    let fail = || test_of(1, Verdict::Fail);
    let stop = |verdict| vec![suite_stop(1, verdict)];
    let cases: Vec<(&str, EventBody, Vec<Vec<EventBody>>, u64)> = vec![
        (
            "no suite in the header",
            header_version(5),
            vec![fail(), stop(VerdictKind::Fail)],
            4,
        ),
        (
            "not right after the leave",
            suite_header(vec![StopOn::Fail]),
            vec![
                fail(),
                vec![safe(LineOutcome::Done)],
                stop(VerdictKind::Fail),
            ],
            5,
        ),
        (
            "another verdict than the test's",
            suite_header(vec![StopOn::Fail, StopOn::Error]),
            vec![fail(), stop(VerdictKind::Error)],
            4,
        ),
        (
            "a verdict no stop word names",
            suite_header(vec![StopOn::Error]),
            vec![fail(), stop(VerdictKind::Fail)],
            4,
        ),
        (
            "a second stop",
            suite_header(vec![StopOn::Fail]),
            vec![fail(), stop(VerdictKind::Fail), stop(VerdictKind::Fail)],
            5,
        ),
        (
            "a test entered after the stop",
            suite_header(vec![StopOn::Fail]),
            vec![fail(), stop(VerdictKind::Fail), test_of(2, Verdict::Pass)],
            5,
        ),
        (
            "a test that did not run entered after the stop",
            suite_header(vec![StopOn::Fail]),
            vec![
                fail(),
                stop(VerdictKind::Fail),
                vec![enter(2), leave(2, Flow::FileSetupFailed)],
            ],
            5,
        ),
        (
            "unrun before the stop",
            suite_header(vec![StopOn::Fail]),
            vec![vec![not_run(2, NotRunReason::SuiteStopped)]],
            1,
        ),
        (
            "a suite setup after a test",
            suite_header(Vec::new()),
            vec![test_of(1, Verdict::Pass), setup_lines(Verdict::Pass)],
            4,
        ),
        (
            "a suite setup in a record without a suite",
            header_version(5),
            vec![setup_lines(Verdict::Pass)],
            1,
        ),
        (
            "a test after the suite's teardown",
            suite_header(Vec::new()),
            vec![teardown_lines(), test_of(1, Verdict::Pass)],
            4,
        ),
        (
            "an unrun test after the suite's teardown",
            suite_header(vec![StopOn::Fail]),
            vec![
                fail(),
                stop(VerdictKind::Fail),
                teardown_lines(),
                vec![not_run(2, NotRunReason::SuiteStopped)],
            ],
            8,
        ),
        (
            "a file scope at the suite's path",
            suite_header(Vec::new()),
            vec![vec![EventBody::Enter(Enter {
                step: scope_step(ScopeSeg::Setup, 3),
                scope: ScopeKind::FileSetup,
                title: None,
                at: Nanos(0),
                clock: ClockName::Virtual,
                iter: None,
            })]],
            1,
        ),
    ];
    for (case, header, lines, n) in cases {
        assert_eq!(
            fold(&whole(header, lines)),
            Err(FoldError::Misplaced { n }),
            "{case}"
        );
    }
}

/// A header of version 1 to 4 has no place for a suite or its inputs (rule 3's header share):
/// line 0 is `Misplaced`. Catches a suite read from a record of before its version.
#[test]
fn only_a_header_of_version_5_names_a_suite() {
    for record in [1, 3, 4] {
        let EventBody::Header(mut header) = header_version(record) else {
            panic!("not a header");
        };
        header.suite = Some(SuiteHeader {
            name: name("nightly"),
            input: digest('9'),
            stop_on: Vec::new(),
        });
        let lines = numbered(vec![EventBody::Header(header), EventBody::Tail]);
        assert_eq!(fold(&lines), Err(FoldError::Misplaced { n: 0 }), "{record}");
        let EventBody::Header(mut header) = header_version(record) else {
            panic!("not a header");
        };
        for kind in [InputKind::Suite, InputKind::SuiteScope] {
            let mut with_input: Header = header.clone();
            with_input.inputs.push(InputRef {
                kind,
                path: "*".to_owned(),
                input: digest('9'),
            });
            let lines = numbered(vec![EventBody::Header(with_input), EventBody::Tail]);
            assert_eq!(fold(&lines), Err(FoldError::Misplaced { n: 0 }), "{kind:?}");
        }
        header.record = 5;
        let lines = numbered(vec![EventBody::Header(header), EventBody::Tail]);
        assert!(fold(&lines).is_ok(), "version 5 without a suite folds");
    }
}

/// A failed suite setup (rule 3): the suite's setup failed, each selected test left
/// `suite_setup_failed` is an error with that mark, and the run exits 2; the suite's teardown
/// still stands. A failed suite teardown is a failed cleanup and changes no exit code. Catches a
/// suite setup failure folded as a test's own failure (or as a file's), and a teardown failure
/// that raises the exit code.
#[test]
fn a_failed_suite_setup_fails_each_test_and_its_teardown_is_a_cleanup() {
    let failed_test = |k| vec![enter(k), leave(k, Flow::SuiteSetupFailed)];
    let lines = vec![
        setup_lines(Verdict::Fail),
        failed_test(1),
        failed_test(2),
        teardown_lines(),
    ];
    let result =
        fold(&whole(suite_header(Vec::new()), lines)).unwrap_or_else(|error| panic!("{error:?}"));
    assert!(result.suite_setup_failed);
    assert!(
        result
            .suite_scope
            .as_ref()
            .is_some_and(|scope| scope.setup_failed)
    );
    for test in &result.tests {
        assert_eq!(test.verdict, Verdict::Error);
        assert!(test.suite_setup_failed);
        assert!(!test.file_setup_failed && !test.setup_failed);
    }
    assert_eq!(exit_code(&result), ExitCode::Errored);

    let teardown_failed = vec![
        setup_lines(Verdict::Pass),
        test_of(1, Verdict::Pass),
        vec![
            suite_enter(ScopeKind::SuiteTeardown, ScopeSeg::Teardown),
            judged(scope_step(ScopeSeg::Teardown, 7), Verdict::Fail),
            suite_leave(ScopeKind::SuiteTeardown, ScopeSeg::Teardown),
        ],
    ];
    let result = fold(&whole(suite_header(Vec::new()), teardown_failed))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(
        result
            .suite_scope
            .as_ref()
            .is_some_and(|scope| scope.cleanup_failed)
    );
    assert_eq!(result.cleanup_failures.len(), 1);
    assert_eq!(
        result.cleanup_failures[0].step,
        Some(scope_step(ScopeSeg::Teardown, 7))
    );
    assert_eq!(exit_code(&result), ExitCode::Clean);
    // A leave `suite_setup_failed` has no place in a record without a suite.
    let mut bodies = vec![header_version(5)];
    bodies.extend(failed_test(1));
    bodies.push(EventBody::Tail);
    assert_eq!(fold(&numbered(bodies)), Err(FoldError::Misplaced { n: 2 }));
}

/// A file scope of the test file without a teardown: its setup, entered and left.
fn file_setup_lines() -> Vec<EventBody> {
    let at = step(&file(), 2, &[ScopeSeg::File, ScopeSeg::Setup]);
    vec![
        EventBody::Enter(Enter {
            step: at.clone(),
            scope: ScopeKind::FileSetup,
            title: None,
            at: Nanos(0),
            clock: ClockName::Virtual,
            iter: None,
        }),
        EventBody::Leave(Leave {
            step: at,
            scope: ScopeKind::FileSetup,
            flow: Flow::RanToEnd,
            at: Nanos(0),
            clock: ClockName::Virtual,
            reason: None,
        }),
    ]
}

/// A release by the engine of a handle, at `step` (`None`: a release without a step).
fn handle_released(step: Option<StepRef>) -> EventBody {
    EventBody::Resource(ResourceEvent {
        step,
        op: ResourceOp::Stop,
        handle: name("trace"),
        reading: None,
        outcome: ResourceOutcome::Done,
        engine_release: true,
        path: None,
        items: Some(6),
        detail: None,
        session: None,
    })
}

/// What the engine released of a suite's scope belongs to the suite's scope (엔진이 해제): its
/// lines carry the suite's step (F3 of the SUITE-N1 review, J143). Without a teardown the
/// release stands after every file at the suite setup's step, an action and a handle's
/// `resource` line alike; inside the teardown, at the teardown's step. A release without a step
/// is a file's (the last file scope left), never the suite's: it has no place when no file
/// scope was left or after the suite's teardown began; a release at the suite setup's step has
/// no place once the suite's teardown stood. A control loss during the suite's releases outside
/// every scope (`engine_release` `file` at the suite setup's step) is a failed cleanup of the
/// suite's scope (F5). Catches the suite's release taken for a file's, a file's taken for the
/// suite's, and a stepless release given to whatever scope is left.
#[test]
fn a_release_of_a_suite_scope_is_the_suites_by_its_step() {
    let EventBody::Action(mut action) = done(scope_step(ScopeSeg::Setup, 3)) else {
        panic!("not an action");
    };
    action.engine_release = true;
    let action = EventBody::Action(action);
    let suite_setup = Some(scope_step(ScopeSeg::Setup, 3));
    let folded = |lines: Vec<Vec<EventBody>>| fold(&whole(suite_header(Vec::new()), lines));
    for release in [action, handle_released(suite_setup.clone())] {
        let lines = vec![
            setup_lines(Verdict::Pass),
            file_setup_lines(),
            test_of(1, Verdict::Pass),
            vec![handle_released(None), release.clone()],
        ];
        let result = folded(lines).unwrap_or_else(|error| panic!("{error:?}"));
        let scope = result.suite_scope.as_ref().expect("the suite's scope");
        assert!(
            scope.engine_released && !scope.cleanup_failed,
            "{release:?}"
        );
        let [file_scope] = result.files.as_slice() else {
            panic!("{:#?}", result.files);
        };
        assert!(
            file_scope.engine_released,
            "the stepless release is the file's"
        );
        // Without the file's own release the file scope holds nothing the engine released.
        let lines = vec![
            setup_lines(Verdict::Pass),
            file_setup_lines(),
            test_of(1, Verdict::Pass),
            vec![release],
        ];
        let result = folded(lines).unwrap_or_else(|error| panic!("{error:?}"));
        assert!(!result.files[0].engine_released);
        assert!(
            result
                .suite_scope
                .is_some_and(|scope| scope.engine_released)
        );
    }
    // A stepless release with no file scope left is no suite's.
    let lines = vec![
        setup_lines(Verdict::Pass),
        test_of(1, Verdict::Pass),
        vec![handle_released(None)],
    ];
    assert_eq!(folded(lines), Err(FoldError::Misplaced { n: 7 }));
    // Inside the suite's teardown its release stands at the teardown's step.
    let mut teardown = teardown_lines();
    teardown.insert(2, handle_released(Some(scope_step(ScopeSeg::Teardown, 3))));
    let lines = vec![
        setup_lines(Verdict::Pass),
        test_of(1, Verdict::Pass),
        teardown,
    ];
    let result = folded(lines).unwrap_or_else(|error| panic!("{error:?}"));
    assert!(
        result
            .suite_scope
            .is_some_and(|scope| scope.engine_released)
    );
    // After the suite's teardown, a release at the setup's step or without a step has no place.
    for release in [handle_released(suite_setup), handle_released(None)] {
        let lines = vec![
            setup_lines(Verdict::Pass),
            file_setup_lines(),
            test_of(1, Verdict::Pass),
            teardown_lines(),
            vec![release],
        ];
        assert_eq!(folded(lines), Err(FoldError::Misplaced { n: 12 }));
    }
    // A control loss while the suite's scope is released outside every scope, and inside its
    // teardown (at the teardown's step).
    let lost = |part| {
        EventBody::ControlLost(ControlLostEvent {
            reason: ControlLoss::Eof,
            step: Some(scope_step(part, 3)),
            engine_release: Some(ReleaseScope::File),
            at: Nanos(0),
            clock: ClockName::Virtual,
        })
    };
    let mut teardown = teardown_lines();
    teardown.insert(2, lost(ScopeSeg::Teardown));
    for lines in [
        vec![
            setup_lines(Verdict::Pass),
            test_of(1, Verdict::Pass),
            vec![lost(ScopeSeg::Setup)],
        ],
        vec![
            setup_lines(Verdict::Pass),
            test_of(1, Verdict::Pass),
            teardown,
        ],
    ] {
        let result = folded(lines).unwrap_or_else(|error| panic!("{error:?}"));
        let scope = result.suite_scope.as_ref().expect("the suite's scope");
        assert!(scope.engine_released && scope.cleanup_failed);
        assert_eq!(result.cleanup_failures.len(), 1);
    }
}

/// The fold of one test at a time gives the record's verdict of each test right after its
/// `leave`, and none inside a test or outside one. Catches a stop policy that reads a verdict
/// other than the record's (an inconclusive read as a fail, the last line's verdict for the
/// test's).
#[test]
fn the_fold_of_one_test_gives_the_records_verdict_at_its_leave() {
    let inconclusive = Verdict::Inconclusive(InconclusiveReason::NoSample);
    let mut fold_of = TestFold::new(Source::Simulated);
    let mut verdicts = Vec::new();
    let lines: Vec<EventBody> = [
        setup_lines(Verdict::Pass),
        vec![
            enter(1),
            judged(in_body(1, 1), Verdict::Fail),
            judged(in_body(1, 2), Verdict::Pass),
            leave(1, Flow::RanToEnd),
        ],
        test_of(2, inconclusive),
        vec![enter(3), leave(3, Flow::SuiteSetupFailed)],
    ]
    .into_iter()
    .flatten()
    .collect();
    for line in &lines {
        fold_of
            .take(line)
            .unwrap_or_else(|error| panic!("{error:?}: {line:?}"));
        verdicts.push(fold_of.left());
    }
    let left: Vec<Verdict> = verdicts.iter().flatten().copied().collect();
    assert_eq!(left, [Verdict::Fail, inconclusive, Verdict::Error]);
    assert_eq!(
        verdicts.iter().filter(|verdict| verdict.is_some()).count(),
        3
    );
    assert_eq!(verdicts[0], None, "the suite's setup is no test");
}
