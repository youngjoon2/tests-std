//! The folds of the scenario records and their exit codes, written by hand from the fold rules
//! of the description document (section 6), not from `fold`.

use hbs_schema::fixtures::{amps, name};
use hbs_schema::{Digest, NotEvaluatedReason, Origin, ScopeSeg, Source, Value, Verdict};
use hbs_script::fixtures::{
    digest_fail_current, digest_fail_teardown, digest_foreign_setpoint, digest_no_verdict,
    digest_pass, digest_peer_faults,
};

use crate::fixtures::build::{at_line, body, teardown};
use crate::{
    EndState, EndStateResult, ExitCode, FaultKind, LineEvidence, LineResult, LineValue, RunResult,
    TestResult,
};

fn line(test: &Digest, line: u32, path: &[ScopeSeg], verdict: Verdict) -> LineResult {
    LineResult {
        evidence: None,
        notes: Vec::new(),
        blocked_by: None,
        step: at_line(test, line, path),
        verdict,
    }
}

/// A failed line with the value and origin its verdict line records (export version 2).
fn failed(test: &Digest, at: u32, path: &[ScopeSeg], value: Value, origin: Origin) -> LineResult {
    LineResult {
        evidence: Some(Box::new(LineEvidence {
            value: Some(LineValue::Known(value)),
            origin: Some(origin),
            answer: None,
        })),
        notes: Vec::new(),
        ..line(test, at, path, Verdict::Fail)
    }
}

fn end(state: EndState) -> Vec<EndStateResult> {
    vec![EndStateResult {
        role: name("main"),
        channel: "1".to_owned(),
        state,
    }]
}

fn complete(tests: Vec<TestResult>, end_states: Vec<EndStateResult>) -> RunResult {
    RunResult {
        rehearsal: false,
        control_lost: false,
        arm_refusal: None,
        complete: true,
        refused: false,
        faults: Vec::new(),
        source: Source::Simulated,
        tests,
        end_states,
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

/// A test that ran without trouble in setup and teardown.
fn test(
    file: &Digest,
    line: u32,
    k: u32,
    title: &str,
    verdict: Verdict,
    checks: u32,
    lines: Vec<LineResult>,
) -> TestResult {
    TestResult {
        step: at_line(file, line, &body(k)),
        title: title.to_owned(),
        verdict,
        checks,
        setup_failed: false,
        cleanup_failed: false,
        lines,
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

/// The test of `pass.hbt` at `first`, number `k`: its three judging lines pass.
fn power_on_passed(file: &Digest, first: u32, k: u32, title: &str) -> TestResult {
    test(
        file,
        first,
        k,
        title,
        Verdict::Pass,
        3,
        vec![
            line(file, first + 6, &body(k), Verdict::Pass),
            line(file, first + 7, &body(k), Verdict::Pass),
            line(file, first + 9, &body(k), Verdict::Pass),
        ],
    )
}

/// `pass`: one test, three checks, all passed; the end state is confirmed.
pub fn result_pass() -> RunResult {
    complete(
        vec![power_on_passed(
            &digest_pass(),
            3,
            1,
            "Power on draws nominal current",
        )],
        end(EndState::Confirmed),
    )
}

pub fn exit_pass() -> ExitCode {
    ExitCode::Clean
}

/// `fail_current`: the `expect` failed, the `always` passed, the last `expect` was not
/// evaluated (it carries no weight, so two checks).
pub fn result_fail_current() -> RunResult {
    let file = digest_fail_current();
    complete(
        vec![test(
            &file,
            3,
            1,
            "Power on draws high current",
            Verdict::Fail,
            2,
            vec![
                failed(
                    &file,
                    9,
                    &body(1),
                    Value::Quantity(amps(25, 2)),
                    Origin::Measured,
                ),
                line(&file, 10, &body(1), Verdict::Pass),
                line(
                    &file,
                    12,
                    &body(1),
                    Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
                ),
            ],
        )],
        end(EndState::Confirmed),
    )
}

pub fn exit_fail_current() -> ExitCode {
    ExitCode::Failed
}

/// `fail_teardown`: test 1 failed, test 2 passed.
pub fn result_fail_teardown() -> RunResult {
    let file = digest_fail_teardown();
    complete(
        vec![
            test(
                &file,
                3,
                1,
                "Current is in range from the first sample",
                Verdict::Fail,
                1,
                vec![failed(
                    &file,
                    8,
                    &body(1),
                    Value::Quantity(amps(0, 0)),
                    Origin::Measured,
                )],
            ),
            power_on_passed(
                &file,
                12,
                2,
                "Power on draws nominal current after a failed test",
            ),
        ],
        end(EndState::Confirmed),
    )
}

pub fn exit_fail_teardown() -> ExitCode {
    ExitCode::Failed
}

/// `limit_static`: refused at preflight; no test, no end state.
pub fn result_limit_static() -> RunResult {
    RunResult {
        arm_refusal: None,
        refused: true,
        ..complete(Vec::new(), Vec::new())
    }
}

pub fn exit_limit_static() -> ExitCode {
    ExitCode::Errored
}

/// `foreign_setpoint`: the refused `on` makes the test an error; the passing `expect` of the
/// teardown is a line of the test but no check.
pub fn result_foreign_setpoint() -> RunResult {
    let file = digest_foreign_setpoint();
    complete(
        vec![test(
            &file,
            3,
            1,
            "Output stays off when the setpoint is foreign",
            Verdict::Error,
            0,
            vec![line(&file, 6, &teardown(1), Verdict::Pass)],
        )],
        end(EndState::Confirmed),
    )
}

pub fn exit_foreign_setpoint() -> ExitCode {
    ExitCode::Errored
}

/// `nothing`: no test was entered.
pub fn result_nothing() -> RunResult {
    complete(Vec::new(), Vec::new())
}

pub fn exit_nothing() -> ExitCode {
    ExitCode::NothingRan
}

/// `no_verdict`: the test ran to its end without a judging line: 판정 없음, exit 0.
pub fn result_no_verdict() -> RunResult {
    complete(
        vec![test(
            &digest_no_verdict(),
            3,
            1,
            "Output switches without a check",
            Verdict::NoVerdict,
            0,
            Vec::new(),
        )],
        end(EndState::Confirmed),
    )
}

pub fn exit_no_verdict() -> ExitCode {
    ExitCode::Clean
}

/// `peer_faults`: test 1 has no judging line, tests 2 to 9 are errors, test 10 passes; the
/// end state failed.
pub fn result_peer_faults() -> RunResult {
    let file = digest_peer_faults();
    let errored = |line_number: u32, k: u32, title: &str| {
        test(&file, line_number, k, title, Verdict::Error, 0, Vec::new())
    };
    let not_understood = |line_number: u32, k: u32, title: &str| {
        test(
            &file,
            line_number,
            k,
            title,
            Verdict::Error,
            1,
            vec![line(&file, line_number + 1, &body(k), Verdict::Error)],
        )
    };
    complete(
        vec![
            test(
                &file,
                3,
                1,
                "Output is switched on and left on",
                Verdict::NoVerdict,
                0,
                Vec::new(),
            ),
            errored(8, 2, "Device rejects a setting"),
            errored(11, 3, "Device fails a setting"),
            errored(14, 4, "Request is not sent"),
            errored(17, 5, "Adapter rejects a request"),
            errored(20, 6, "Outcome of switching off is not known"),
            errored(23, 7, "Connection fails while switching off"),
            not_understood(26, 8, "Reading has an origin this version does not know"),
            not_understood(29, 9, "Reading has a value outside its type"),
            test(
                &file,
                32,
                10,
                "Reading has no earlier time bound",
                Verdict::Pass,
                1,
                vec![line(&file, 33, &body(10), Verdict::Pass)],
            ),
        ],
        end(EndState::Failed),
    )
}

pub fn exit_peer_faults() -> ExitCode {
    ExitCode::Errored
}

/// `sim_lost`: the port was lost in the window; the test is an error, the end state unknown.
pub fn result_sim_lost() -> RunResult {
    RunResult {
        arm_refusal: None,
        faults: vec![FaultKind::PortLost],
        ..complete(
            vec![test(
                &digest_pass(),
                3,
                1,
                "Power on draws nominal current",
                Verdict::Error,
                0,
                Vec::new(),
            )],
            end(EndState::Unknown),
        )
    }
}

pub fn exit_sim_lost() -> ExitCode {
    ExitCode::Errored
}

/// The record of `pass` without its tail: incomplete, so exit 4 before any other code.
pub fn result_truncated() -> RunResult {
    RunResult {
        arm_refusal: None,
        complete: false,
        ..result_pass()
    }
}

pub fn exit_truncated() -> ExitCode {
    ExitCode::Unconfirmed
}
