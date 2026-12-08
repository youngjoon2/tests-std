//! The verdict of a test (section 6.3 of the description document, plan 3.7, OD-14, OD-35) and
//! the parts of the result copied from the run's lines (section 6.2), on small records built
//! by hand.

use hbs_record::{
    ActionOutcome, EndState, EndStateResult, ExitCode, FaultKind, Flow, LineOutcome, LineResult,
    ReadCause, RefusalStage, Refused, RunResult, TestResult, exit_code, fold,
};
use hbs_schema::fixtures::name;
use hbs_schema::{InconclusiveReason, NotEvaluatedReason, SkipReason, Source, Verdict};

use crate::support::record::{
    NOT_DONE, act, confirm, done, end_state, enter, every_verdict, fault, header_of, in_body,
    in_setup, in_teardown, judged, leave, numbered, numbered_as, one_test, one_test_left, read,
    record, refusals, safe, test_step, wait,
};

/// Verdict lines of the body of test 1 with these verdicts, one per line.
fn body_lines(verdicts: &[Verdict]) -> Vec<hbs_record::EventBody> {
    (1u32..)
        .zip(verdicts)
        .map(|(offset, verdict)| judged(in_body(1, offset), *verdict))
        .collect()
}

/// Every way an action can end other than `done`: issued and not done, or refused.
fn actions_not_done() -> Vec<ActionOutcome> {
    let mut outcomes: Vec<ActionOutcome> =
        NOT_DONE.into_iter().map(ActionOutcome::Issued).collect();
    outcomes.extend(refusals().into_iter().map(ActionOutcome::Refused));
    outcomes
}

/// The exit code of a complete record of this one test with a confirmed end state.
fn exit_of(test: TestResult) -> ExitCode {
    exit_code(&RunResult {
        rehearsal: false,
        control_lost: false,
        arm_refusal: None,
        complete: true,
        refused: false,
        faults: Vec::new(),
        source: Source::Simulated,
        tests: vec![test],
        end_states: vec![EndStateResult {
            role: name("main"),
            channel: "1".to_owned(),
            state: EndState::Confirmed,
        }],
        files: Vec::new(),
        cleanup_failures: Vec::new(),
        attachments: Vec::new(),
        stops: Vec::new(),
        not_run: Vec::new(),
        ends: Vec::new(),
        node_errors: Vec::new(),
        suite_setup_failed: false,
        suite_stop: None,
        suite_scope: None,
        session_ends: Vec::new(),
        session_warnings: Vec::new(),
        artifacts: Vec::new(),
        secrets: None,
    })
}

const NO_SAMPLE: Verdict = Verdict::Inconclusive(InconclusiveReason::NoSample);
const EDGE: Verdict = Verdict::Inconclusive(InconclusiveReason::EdgeStraddle);
const WEAK: Verdict = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);

#[test]
fn the_body_takes_its_heaviest_verdict_line() {
    let cases = [
        (vec![Verdict::Pass], Verdict::Pass),
        (vec![Verdict::Pass, NO_SAMPLE], NO_SAMPLE),
        (vec![NO_SAMPLE, Verdict::Pass], NO_SAMPLE),
        (
            vec![Verdict::Pass, NO_SAMPLE, Verdict::Fail, Verdict::Pass],
            Verdict::Fail,
        ),
        (vec![Verdict::Fail, Verdict::Pass], Verdict::Fail),
        (vec![Verdict::Error, Verdict::Fail], Verdict::Error),
        (
            vec![Verdict::Fail, Verdict::Error, NO_SAMPLE],
            Verdict::Error,
        ),
        (
            vec![Verdict::Error, Verdict::Aborted, Verdict::Fail],
            Verdict::Aborted,
        ),
        (vec![Verdict::Aborted, Verdict::Error], Verdict::Aborted),
    ];
    for (verdicts, heaviest) in cases {
        let test = one_test(body_lines(&verdicts));
        assert_eq!(test.verdict, heaviest, "{verdicts:?}");
    }
}

#[test]
fn on_equal_weight_the_earlier_line_stays() {
    assert_eq!(one_test(body_lines(&[EDGE, WEAK])).verdict, EDGE);
    assert_eq!(one_test(body_lines(&[WEAK, EDGE])).verdict, WEAK);
    assert_eq!(
        one_test(body_lines(&[Verdict::Pass, WEAK, Verdict::Pass, EDGE])).verdict,
        WEAK
    );
}

#[test]
fn weightless_lines_give_the_first_not_evaluated_verdict_and_no_check() {
    let weightless = [
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
        Verdict::Skipped(SkipReason::NotApplicable),
        Verdict::Skipped(SkipReason::FeatureMissing),
        Verdict::NoVerdict,
    ];
    let test = one_test(body_lines(&weightless));
    // Without a weighted line the first not-evaluated line decides (section 6.3 rule 5; S2-C
    // decisions 39 item 7, the handover of S2-N11).
    assert_eq!(
        test.verdict,
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure)
    );
    assert_eq!(test.checks, 0);
    assert_eq!(test.lines.len(), weightless.len());
    // A weighted line among them decides alone.
    let mut with_a_pass = weightless.to_vec();
    with_a_pass.insert(2, Verdict::Pass);
    let test = one_test(body_lines(&with_a_pass));
    assert_eq!(test.verdict, Verdict::Pass);
    assert_eq!(test.checks, 1);
}

#[test]
fn a_test_without_a_judging_line_has_no_verdict_and_is_no_pass() {
    let empty = one_test(Vec::new());
    assert_eq!(empty.verdict, Verdict::NoVerdict);
    assert_eq!(empty.checks, 0);
    assert!(empty.lines.is_empty());
    // Exchanges that ended `done` and a late wait judge nothing either.
    let busy = one_test(vec![
        done(in_setup(1, 1)),
        read(in_body(1, 2), ReadCause::Precondition, LineOutcome::Done),
        done(in_body(1, 2)),
        read(in_body(1, 3), ReadCause::Window, LineOutcome::Done),
        read(in_body(1, 4), ReadCause::Line, LineOutcome::Done),
        wait(in_body(1, 5), 5_000_000),
        done(in_teardown(1, 6)),
    ]);
    assert_eq!(busy.verdict, Verdict::NoVerdict);
    assert!(!busy.setup_failed && !busy.cleanup_failed);
    // 판정 없음 keeps the code at 0 without being a pass (ADR 0024 C).
    assert_ne!(busy.verdict, Verdict::Pass);
    assert_eq!(exit_of(busy), ExitCode::Clean);
}

#[test]
fn every_body_action_that_did_not_end_done_is_an_error() {
    for outcome in actions_not_done() {
        let alone = one_test_left(
            vec![act(in_body(1, 1), outcome.clone())],
            Flow::StoppedOnError,
        );
        assert_eq!(alone.verdict, Verdict::Error, "{outcome:?}");
        assert_eq!(alone.checks, 0, "{outcome:?}");
        // It outweighs a failure and an inconclusive line, before or after it.
        let mixed = one_test(vec![
            judged(in_body(1, 1), Verdict::Fail),
            act(in_body(1, 2), outcome.clone()),
            judged(in_body(1, 3), NO_SAMPLE),
        ]);
        assert_eq!(mixed.verdict, Verdict::Error, "{outcome:?}");
        assert!(!mixed.setup_failed && !mixed.cleanup_failed, "{outcome:?}");
    }
}

#[test]
fn every_body_read_that_did_not_end_done_is_an_error() {
    for cause in [ReadCause::Line, ReadCause::Window, ReadCause::Precondition] {
        for outcome in NOT_DONE {
            let test = one_test(vec![
                read(in_body(1, 1), cause, outcome),
                judged(in_body(1, 1), Verdict::Pass),
            ]);
            assert_eq!(test.verdict, Verdict::Error, "{cause:?} {outcome:?}");
            assert_eq!(test.checks, 1, "{cause:?} {outcome:?}");
        }
    }
}

#[test]
fn an_aborted_line_outweighs_an_error_of_the_body() {
    let test = one_test(vec![
        act(in_body(1, 1), ActionOutcome::Issued(LineOutcome::Unknown)),
        judged(in_body(1, 2), Verdict::Aborted),
    ]);
    assert_eq!(test.verdict, Verdict::Aborted);
}

#[test]
fn checks_count_the_weighted_verdict_lines_of_the_body_only() {
    let test = one_test(vec![
        judged(in_setup(1, 1), Verdict::Pass),
        judged(in_body(1, 2), Verdict::Pass),
        judged(in_body(1, 3), Verdict::Fail),
        judged(
            in_body(1, 4),
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
        ),
        judged(in_body(1, 5), NO_SAMPLE),
        judged(in_body(1, 6), Verdict::Skipped(SkipReason::NotApplicable)),
        judged(in_teardown(1, 7), Verdict::Pass),
        judged(in_teardown(1, 8), Verdict::Fail),
    ]);
    assert_eq!(test.checks, 3);
    assert_eq!(test.lines.len(), 8);
}

#[test]
fn the_lines_are_every_verdict_line_of_the_test_in_record_order() {
    let test = one_test(vec![
        judged(in_setup(1, 1), Verdict::Pass),
        done(in_body(1, 2)),
        judged(in_body(1, 3), Verdict::Fail),
        judged(
            in_body(1, 4),
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
        ),
        judged(in_teardown(1, 5), Verdict::Pass),
    ]);
    assert_eq!(
        test.lines,
        vec![
            LineResult {
                evidence: None,
                notes: Vec::new(),
                blocked_by: None,
                step: in_setup(1, 1),
                verdict: Verdict::Pass,
            },
            LineResult {
                evidence: None,
                notes: Vec::new(),
                blocked_by: None,
                step: in_body(1, 3),
                verdict: Verdict::Fail,
            },
            LineResult {
                evidence: None,
                notes: Vec::new(),
                blocked_by: None,
                step: in_body(1, 4),
                verdict: Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            },
            LineResult {
                evidence: None,
                notes: Vec::new(),
                blocked_by: None,
                step: in_teardown(1, 5),
                verdict: Verdict::Pass,
            },
        ]
    );
    assert_eq!(test.step, test_step(1));
    assert_eq!(test.title, "Test 1");
}

#[test]
fn a_setup_exchange_that_did_not_end_done_fails_the_setup() {
    for outcome in actions_not_done() {
        let test = one_test_left(
            vec![act(in_setup(1, 1), outcome.clone())],
            Flow::StoppedOnError,
        );
        assert!(test.setup_failed, "{outcome:?}");
        assert!(!test.cleanup_failed, "{outcome:?}");
        assert_eq!(test.verdict, Verdict::Error, "{outcome:?}");
    }
    for cause in [ReadCause::Line, ReadCause::Window, ReadCause::Precondition] {
        for outcome in NOT_DONE {
            let test = one_test(vec![read(in_setup(1, 1), cause, outcome)]);
            assert!(test.setup_failed, "{cause:?} {outcome:?}");
            assert_eq!(test.verdict, Verdict::Error, "{cause:?} {outcome:?}");
        }
    }
}

#[test]
fn a_setup_verdict_line_that_is_not_pass_fails_the_setup() {
    for verdict in every_verdict() {
        let test = one_test(vec![judged(in_setup(1, 1), verdict)]);
        let failed = verdict != Verdict::Pass;
        assert_eq!(test.setup_failed, failed, "{verdict:?}");
        // 준비 실패 is an error; a passed setup line is no check and does not make the test
        // pass (OD-35).
        let expected = if failed {
            Verdict::Error
        } else {
            Verdict::NoVerdict
        };
        assert_eq!(test.verdict, expected, "{verdict:?}");
        assert_eq!(test.checks, 0, "{verdict:?}");
        assert_eq!(test.lines.len(), 1, "{verdict:?}");
    }
}

#[test]
fn a_failed_setup_outweighs_a_failed_body() {
    let test = one_test(vec![
        act(in_setup(1, 1), ActionOutcome::Issued(LineOutcome::Failed)),
        judged(in_body(1, 2), Verdict::Fail),
    ]);
    assert!(test.setup_failed);
    assert_eq!(test.verdict, Verdict::Error);
    assert_eq!(test.checks, 1);
}

#[test]
fn a_teardown_that_went_wrong_marks_the_cleanup_and_nothing_else() {
    let mut wrong_teardowns: Vec<hbs_record::EventBody> = actions_not_done()
        .into_iter()
        .map(|outcome| act(in_teardown(1, 5), outcome))
        .collect();
    for cause in [ReadCause::Line, ReadCause::Window, ReadCause::Precondition] {
        for outcome in NOT_DONE {
            wrong_teardowns.push(read(in_teardown(1, 5), cause, outcome));
        }
    }
    for verdict in every_verdict() {
        if verdict != Verdict::Pass {
            wrong_teardowns.push(judged(in_teardown(1, 5), verdict));
        }
    }
    for body in [Verdict::Pass, Verdict::Fail, NO_SAMPLE] {
        let clean = one_test(vec![judged(in_body(1, 1), body)]);
        assert!(!clean.cleanup_failed);
        for teardown in &wrong_teardowns {
            let test = one_test(vec![judged(in_body(1, 1), body), teardown.clone()]);
            assert!(test.cleanup_failed, "{body:?} {teardown:?}");
            assert!(!test.setup_failed, "{body:?} {teardown:?}");
            // OD-14: neither the verdict nor the exit code changes.
            assert_eq!(test.verdict, clean.verdict, "{body:?} {teardown:?}");
            assert_eq!(test.checks, clean.checks, "{body:?} {teardown:?}");
            assert_eq!(
                exit_of(test),
                exit_of(clean.clone()),
                "{body:?} {teardown:?}"
            );
        }
    }
}

/// Decision 38: losing control cannot preserve a body pass, invent a check, or rewrite
/// a completed body because the loss occurred later in cleanup.
#[test]
fn control_loss_uses_its_explicit_position_without_inventing_verdict_lines() {
    use hbs_record::{ControlLoss, ControlLostEvent, EventBody};
    use hbs_schema::{ClockName, Nanos};
    for reason in [
        ControlLoss::Eof,
        ControlLoss::HeartbeatExpired,
        ControlLoss::OutputFailed,
    ] {
        let loss = |step| {
            EventBody::ControlLost(ControlLostEvent {
                engine_release: None,
                reason,
                step,
                at: Nanos(1),
                clock: ClockName::Virtual,
            })
        };
        let body = one_test(vec![
            judged(in_body(1, 1), Verdict::Pass),
            loss(Some(in_body(1, 2))),
        ]);
        assert_eq!(body.verdict, Verdict::Aborted);
        assert_eq!(body.checks, 1);
        assert_eq!(body.lines.len(), 1);
        assert_eq!(exit_of(body), ExitCode::Errored);
        let setup = one_test(vec![loss(Some(in_setup(1, 1)))]);
        assert_eq!(setup.verdict, Verdict::Error);
        assert!(setup.setup_failed);
        assert_eq!(setup.checks, 0);
        let interrupted = fold(&record(vec![
            enter(1),
            judged(in_body(1, 1), Verdict::Pass),
            loss(Some(in_teardown(1, 2))),
            leave(1, Flow::RanToEnd),
        ]))
        .unwrap();
        assert!(interrupted.control_lost);
        assert_eq!(exit_code(&interrupted), ExitCode::Errored);
        let cleanup = &interrupted.tests[0];
        assert_eq!(cleanup.verdict, Verdict::Pass);
        assert!(cleanup.cleanup_failed);
        assert_eq!(cleanup.checks, 1);
        assert_eq!(cleanup.lines.len(), 1);
        let unplaced = one_test(vec![judged(in_body(1, 1), Verdict::Pass), loss(None)]);
        assert_eq!(unplaced.verdict, Verdict::Aborted);
        assert!(!unplaced.cleanup_failed && !unplaced.setup_failed);
    }
}

#[test]
fn unentered_planned_lines_keep_their_locations_and_cause_without_executed_scopes() {
    use hbs_record::{EventBody, FoldError, UnrunPlan};
    use hbs_schema::ScopeSeg;
    for suffix in [
        vec![ScopeSeg::Step(1)],
        vec![ScopeSeg::Call(15)],
        vec![ScopeSeg::Step(1), ScopeSeg::Call(15)],
    ] {
        let cause = in_setup(1, 1);
        let mut planned = in_body(1, 9);
        planned.path.extend(suffix);
        let EventBody::Verdict(mut line) = judged(
            test_step(1),
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
        ) else {
            panic!("verdict fixture");
        };
        line.unrun = Some(UnrunPlan {
            planned_step: planned.clone(),
            blocked_by: cause.clone(),
        });
        let result = one_test(vec![
            act(
                cause.clone(),
                ActionOutcome::Issued(LineOutcome::DeviceRejected),
            ),
            EventBody::Verdict(line.clone()),
        ]);
        assert_eq!(result.verdict, Verdict::Error);
        assert_eq!(result.checks, 0);
        assert!(result.scopes.is_empty());
        assert_eq!(result.lines.len(), 1);
        assert_eq!(result.lines[0].step, planned);
        assert_eq!(result.lines[0].blocked_by, Some(cause.clone()));
        for invalid in 0..7 {
            let mut wrong = line.clone();
            match invalid {
                0 => {
                    wrong.step = planned.clone();
                    wrong.unrun = None;
                }
                1 => wrong.verdict = Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
                3 => wrong.step.line += 1,
                4 => wrong.unrun.as_mut().unwrap().blocked_by = in_body(1, 1),
                5 => {} // A valid unrun row without the earlier failed setup.
                2 => wrong.samples = 1,
                _ => {
                    wrong.unrun.as_mut().unwrap().planned_step.path =
                        vec![ScopeSeg::File, ScopeSeg::Test(2)]
                }
            }
            let mut bodies = vec![enter(1)];
            if invalid != 5 {
                bodies.push(act(
                    cause.clone(),
                    ActionOutcome::Issued(LineOutcome::DeviceRejected),
                ));
            }
            bodies.extend([EventBody::Verdict(wrong), leave(1, Flow::RanToEnd)]);
            assert!(matches!(
                fold(&record(bodies)),
                Err(FoldError::Misplaced { .. })
            ));
        }
    }
}

#[test]
fn a_passed_teardown_line_is_no_check_and_no_pass() {
    let test = one_test(vec![judged(in_teardown(1, 1), Verdict::Pass)]);
    assert_eq!(test.verdict, Verdict::NoVerdict);
    assert_eq!(test.checks, 0);
    assert!(!test.cleanup_failed);
    assert_eq!(test.lines.len(), 1);
}

#[test]
fn a_test_left_because_the_port_was_lost_is_an_error() {
    let passed = body_lines(&[Verdict::Pass]);
    assert_eq!(
        one_test_left(passed.clone(), Flow::PortLost).verdict,
        Verdict::Error
    );
    assert_eq!(
        one_test_left(Vec::new(), Flow::PortLost).verdict,
        Verdict::Error
    );
    assert_eq!(one_test_left(passed, Flow::RanToEnd).verdict, Verdict::Pass);
}

#[test]
fn a_test_never_left_is_an_error() {
    // Never left, and the record goes on to its tail.
    let mut lines = vec![enter(1)];
    lines.extend(body_lines(&[Verdict::Pass]));
    let folded = fold(&record(lines.clone()));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    assert!(result.complete);
    assert_eq!(result.tests.len(), 1);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
    assert_eq!(result.tests[0].checks, 1);
    // Never left, and the record ends without its tail.
    let mut cut = vec![crate::support::record::header()];
    cut.extend(lines);
    let folded = fold(&numbered(cut));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    assert!(!result.complete);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
    // An empty test never left is an error too, not 판정 없음.
    let folded = fold(&record(vec![enter(1)]));
    assert_eq!(
        folded.map(|result| result.tests[0].verdict),
        Ok(Verdict::Error)
    );
}

#[test]
fn the_other_flows_decide_nothing() {
    for flow in [Flow::RanToEnd, Flow::StoppedOnFail, Flow::StoppedOnError] {
        assert_eq!(
            one_test_left(body_lines(&[Verdict::Pass]), flow).verdict,
            Verdict::Pass,
            "{flow:?}"
        );
        assert_eq!(
            one_test_left(body_lines(&[Verdict::Fail]), flow).verdict,
            Verdict::Fail,
            "{flow:?}"
        );
        assert_eq!(
            one_test_left(Vec::new(), flow).verdict,
            Verdict::NoVerdict,
            "{flow:?}"
        );
    }
}

#[test]
fn the_lines_of_the_run_decide_no_test() {
    // A fault, a safing that went wrong and an end state that is not confirmed, inside the
    // test: they are the run's, and the test keeps its verdict.
    let test = one_test(vec![
        judged(in_body(1, 1), Verdict::Pass),
        fault(FaultKind::SimNotExited),
        safe(LineOutcome::Unknown),
        confirm(LineOutcome::NotSent),
        end_state("1", EndState::Unknown),
    ]);
    assert_eq!(test.verdict, Verdict::Pass);
    assert!(!test.setup_failed && !test.cleanup_failed);
    assert_eq!(test.checks, 1);
}

#[test]
fn each_test_folds_on_its_own() {
    let folded = fold(&record(vec![
        enter(1),
        act(in_setup(1, 1), ActionOutcome::Issued(LineOutcome::Failed)),
        judged(in_teardown(1, 2), Verdict::Fail),
        leave(1, Flow::StoppedOnError),
        enter(2),
        judged(in_body(2, 1), Verdict::Pass),
        leave(2, Flow::RanToEnd),
        enter(3),
        leave(3, Flow::RanToEnd),
    ]));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    let summary: Vec<(Verdict, u32, bool, bool, usize)> = result
        .tests
        .iter()
        .map(|test| {
            (
                test.verdict,
                test.checks,
                test.setup_failed,
                test.cleanup_failed,
                test.lines.len(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (Verdict::Error, 0, true, true, 1),
            (Verdict::Pass, 1, false, false, 1),
            (Verdict::NoVerdict, 0, false, false, 0),
        ]
    );
    let steps: Vec<_> = result.tests.iter().map(|test| test.step.clone()).collect();
    assert_eq!(steps, vec![test_step(1), test_step(2), test_step(3)]);
}

#[test]
fn the_run_parts_are_copied_from_the_lines() {
    let lines = vec![
        hbs_record::EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: Vec::new(),
        }),
        fault(FaultKind::LaunchFailed),
        fault(FaultKind::PortLost),
        fault(FaultKind::LaunchFailed),
        end_state("2", EndState::Commanded),
        end_state("1", EndState::Failed),
    ];
    let folded = fold(&record(lines));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    assert!(result.complete);
    assert!(result.refused);
    assert_eq!(
        result.faults,
        vec![
            FaultKind::LaunchFailed,
            FaultKind::PortLost,
            FaultKind::LaunchFailed
        ]
    );
    assert!(result.tests.is_empty());
    let end = |channel: &str, state| EndStateResult {
        role: name("main"),
        channel: channel.to_owned(),
        state,
    };
    assert_eq!(
        result.end_states,
        vec![end("2", EndState::Commanded), end("1", EndState::Failed)]
    );
    assert_eq!(result.source, Source::Simulated);
    // Nothing is filled in: a record of a header and a tail holds nothing more.
    let bare = fold(&record(Vec::new()));
    assert_eq!(
        bare,
        Ok(RunResult {
            rehearsal: false,
            control_lost: false,
            arm_refusal: None,
            complete: true,
            refused: false,
            faults: Vec::new(),
            source: Source::Simulated,
            tests: Vec::new(),
            end_states: Vec::new(),
            files: Vec::new(),
            cleanup_failures: Vec::new(),
            attachments: Vec::new(),
            stops: Vec::new(),
            not_run: Vec::new(),
            ends: Vec::new(),
            node_errors: Vec::new(),
            suite_setup_failed: false,
            suite_stop: None,
            suite_scope: None,
            session_ends: Vec::new(),
            session_warnings: Vec::new(),
            artifacts: Vec::new(),
            secrets: None,
        })
    );
    // The source is the header's target.
    let bench = fold(&numbered_as(
        Source::Bench,
        vec![
            header_of(Source::Bench),
            enter(1),
            leave(1, Flow::RanToEnd),
            hbs_record::EventBody::Tail,
        ],
    ));
    assert_eq!(bench.map(|result| result.source), Ok(Source::Bench));
}
