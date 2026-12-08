//! `exit_code`: the first matching rule of section 6 of the description document, as a table,
//! and the exit of every scenario's hand-made result.

use hbs_record::{EndState, EndStateResult, ExitCode, FaultKind, RunResult, TestResult, exit_code};
use hbs_schema::fixtures::{digest, name, step};
use hbs_schema::{InconclusiveReason, NotEvaluatedReason, ScopeSeg, SkipReason, Source, Verdict};

use crate::support::scenarios;

fn test(verdict: Verdict) -> TestResult {
    TestResult {
        step: step(&digest('7'), 3, &[ScopeSeg::File, ScopeSeg::Test(1)]),
        title: "t".to_owned(),
        verdict,
        checks: 0,
        setup_failed: false,
        cleanup_failed: false,
        lines: Vec::new(),
        scopes: Vec::new(),
        engine_released: false,
        file_setup_failed: false,
        stopped: None,
        cut_by: None,
        operator_cut: None,
        slot_overruns: Vec::new(),
        suite_setup_failed: false,
        session_ends: Vec::new(),
        artifacts: Vec::new(),
    }
}

fn end(state: EndState) -> EndStateResult {
    EndStateResult {
        role: name("main"),
        channel: "1".to_owned(),
        state,
    }
}

/// A complete record of these tests whose one end state is confirmed.
fn run(tests: Vec<TestResult>) -> RunResult {
    RunResult {
        rehearsal: false,
        control_lost: false,
        arm_refusal: None,
        complete: true,
        refused: false,
        faults: Vec::new(),
        source: Source::Simulated,
        tests,
        end_states: vec![end(EndState::Confirmed)],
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
    }
}

#[test]
fn an_incomplete_record_is_4_before_every_other_rule() {
    let incomplete = |result: RunResult| RunResult {
        complete: false,
        ..result
    };
    assert_eq!(
        exit_code(&incomplete(run(vec![test(Verdict::Pass)]))),
        ExitCode::Unconfirmed
    );
    assert_eq!(
        exit_code(&incomplete(run(Vec::new()))),
        ExitCode::Unconfirmed
    );
    assert_eq!(
        exit_code(&incomplete(RunResult {
            refused: true,
            faults: vec![FaultKind::PortLost],
            ..run(vec![test(Verdict::Fail), test(Verdict::Error)])
        })),
        ExitCode::Unconfirmed
    );
}

#[test]
fn refusals_faults_and_errors_and_unconfirmed_simulated_ends_are_2() {
    assert_eq!(
        exit_code(&RunResult {
            refused: true,
            ..run(Vec::new())
        }),
        ExitCode::Errored
    );
    for kind in [
        FaultKind::LaunchFailed,
        FaultKind::HandshakeFailed,
        FaultKind::OpenFailed,
        FaultKind::PortLost,
        FaultKind::SimNotExited,
    ] {
        // A fault after passing tests is still an error of the run.
        assert_eq!(
            exit_code(&RunResult {
                faults: vec![kind],
                ..run(vec![test(Verdict::Pass)])
            }),
            ExitCode::Errored,
            "{kind:?}"
        );
    }
    assert_eq!(
        exit_code(&run(vec![test(Verdict::Error)])),
        ExitCode::Errored
    );
    assert_eq!(
        exit_code(&run(vec![test(Verdict::Aborted)])),
        ExitCode::Errored
    );
    // An error outweighs a failure.
    assert_eq!(
        exit_code(&run(vec![test(Verdict::Fail), test(Verdict::Error)])),
        ExitCode::Errored
    );
    for state in [EndState::Commanded, EndState::Failed, EndState::Unknown] {
        assert_eq!(
            exit_code(&RunResult {
                end_states: vec![end(EndState::Confirmed), end(state)],
                ..run(vec![test(Verdict::Pass)])
            }),
            ExitCode::Errored,
            "{state:?}"
        );
    }
    // Unconfirmed safety outranks every test outcome, even when no test ran.
    assert_eq!(
        exit_code(&RunResult {
            end_states: vec![end(EndState::Unknown)],
            ..run(Vec::new())
        }),
        ExitCode::Errored
    );
}

#[test]
fn failures_and_inconclusive_tests_are_1() {
    assert_eq!(exit_code(&run(vec![test(Verdict::Fail)])), ExitCode::Failed);
    for reason in [
        InconclusiveReason::PausedInWindow,
        InconclusiveReason::NoSample,
        InconclusiveReason::EdgeStraddle,
        InconclusiveReason::ObservationGap,
        InconclusiveReason::TooFewSamples,
        InconclusiveReason::WeakOrigin,
        InconclusiveReason::SamplesLost,
    ] {
        assert_eq!(
            exit_code(&run(vec![
                test(Verdict::Pass),
                test(Verdict::Inconclusive(reason))
            ])),
            ExitCode::Failed,
            "{reason:?}"
        );
    }
}

#[test]
fn no_test_is_3_and_the_weightless_words_are_0() {
    assert_eq!(exit_code(&run(Vec::new())), ExitCode::NothingRan);
    assert_eq!(
        exit_code(&RunResult {
            end_states: Vec::new(),
            ..run(Vec::new())
        }),
        ExitCode::NothingRan
    );
    assert_eq!(exit_code(&run(vec![test(Verdict::Pass)])), ExitCode::Clean);
    // 판정 없음 is not a pass, and it is no failure either: the code stays 0, and the words
    // that show the test never call it passed.
    assert_eq!(
        exit_code(&run(vec![test(Verdict::NoVerdict)])),
        ExitCode::Clean
    );
    // A skipped test did not run: a run whose every test was skipped is 3 (section 6.5 rule 6;
    // S2-C decisions 23 item 11, the handover of S2-N11).
    for (verdict, code) in [
        (
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            ExitCode::Clean,
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
            ExitCode::Clean,
        ),
        (
            Verdict::Skipped(SkipReason::NotApplicable),
            ExitCode::NothingRan,
        ),
        (
            Verdict::Skipped(SkipReason::FeatureMissing),
            ExitCode::NothingRan,
        ),
    ] {
        assert_eq!(exit_code(&run(vec![test(verdict)])), code, "{verdict:?}");
    }
}

#[test]
fn the_codes_are_the_numbers_of_design_7() {
    assert_eq!(ExitCode::Clean as i32, 0);
    assert_eq!(ExitCode::Failed as i32, 1);
    assert_eq!(ExitCode::Errored as i32, 2);
    assert_eq!(ExitCode::NothingRan as i32, 3);
    assert_eq!(ExitCode::Unconfirmed as i32, 4);
}

#[test]
fn every_scenario_result_gives_its_exit() {
    let mut codes = Vec::new();
    for scenario in scenarios() {
        let code = exit_code(&(scenario.result)());
        assert_eq!(code, (scenario.exit)(), "{}", scenario.id);
        codes.push(code as i32);
    }
    // Plan 1.3: pass 0, fail_current 1, fail_teardown 1, limit_static 2, foreign_setpoint 2,
    // nothing 3, no_verdict 0. Complete simulated peer_faults and sim_lost records exit 2.
    assert_eq!(codes, [0, 1, 1, 2, 2, 3, 0, 2, 2]);
    assert_eq!(
        exit_code(&hbs_record::fixtures::result_truncated()),
        hbs_record::fixtures::exit_truncated()
    );
    assert_eq!(
        hbs_record::fixtures::exit_truncated(),
        ExitCode::Unconfirmed
    );
}

#[test]
fn last_arm_refusal_before_any_test_preserves_its_reason_and_code_precedence() {
    use hbs_record::{ArmEvent, ArmState, EndStateEvent, Event, EventBody, fixtures, fold};
    use hbs_schema::{ClockName, Detail, Nanos};
    let reason = Detail {
        kind: "protection_unconfirmed".into(),
        text: Some("EXAMPLE_UNIT OVP".into()),
    };
    let arm = |state| {
        EventBody::Arm(ArmEvent {
            state,
            reason: Some(reason.clone()),
            at: Nanos(0),
            clock: ClockName::Engine,
        })
    };
    let base = fixtures::events_nothing();
    let outcome = |bodies: Vec<EventBody>| {
        let events = std::iter::once(base[0].body.clone())
            .chain(bodies)
            .chain([EventBody::Tail])
            .enumerate()
            .map(|(i, body)| Event {
                n: i as u64,
                source: base[0].source,
                body,
                redacted: None,
            })
            .collect::<Vec<_>>();
        fold(&events).unwrap()
    };
    let denied = outcome(vec![arm(ArmState::Refused)]);
    assert_eq!(exit_code(&denied), ExitCode::Errored);
    assert_eq!(denied.arm_refusal.unwrap().reason, Some(reason.clone()));
    let uncertain = outcome(vec![
        arm(ArmState::Refused),
        EventBody::EndState(EndStateEvent {
            role: name("supply"),
            channel: "1".into(),
            state: EndState::Unknown,
            reason: Some(reason.clone()),
        }),
    ]);
    assert_eq!(exit_code(&uncertain), ExitCode::Errored);
    for bodies in [
        vec![],
        vec![arm(ArmState::Refused), arm(ArmState::Armed)],
        vec![arm(ArmState::Disarmed)],
    ] {
        let result = outcome(bodies);
        assert_eq!(exit_code(&result), ExitCode::NothingRan);
        assert!(result.arm_refusal.is_none());
    }
    let mut ran = fixtures::events_pass();
    ran.insert(
        1,
        Event {
            n: 1,
            source: ran[0].source,
            body: arm(ArmState::Refused),
            redacted: None,
        },
    );
    for (n, e) in ran.iter_mut().enumerate() {
        e.n = n as u64;
    }
    let ran = fold(&ran).unwrap();
    assert!(ran.arm_refusal.is_none());
    assert_eq!(exit_code(&ran), ExitCode::Clean);
}
