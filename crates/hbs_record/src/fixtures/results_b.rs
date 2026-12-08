//! What `fold` and `exit_code` must give for the stage-2 reference records of contract 29
//! (`docs/interfaces/hbs_record.md` 16.5): the rules of part B (6.5) applied by hand to each
//! record, with the readings that 16.5 lists for the scopes. S2-N11 closed
//! `fold(&events_<id>()) == Ok(result_<id>())`: `tests/stage_two_runs` holds it, with the exit
//! code, for every record, and the stage stub that answered these records before (6.4) is gone.

use hbs_schema::ScopeSeg::{Call, File, Iter, Step, Test};
use hbs_schema::fixtures::{amps, name};
use hbs_schema::{
    Digest, InconclusiveReason, NotEvaluatedReason, Origin, ScopeSeg, SkipReason, Source, StepRef,
    Value, Verdict,
};
use hbs_script::fixtures::{
    digest_demo_fan, digest_pair_a, digest_pair_b, digest_s1_boot, digest_s2_flash,
    digest_s3_cycle, digest_stream_faults, digest_suite,
};

use crate::fixtures::build_b::{line_result, q, round, scope_result, st, test_result};
use crate::{
    EndState, EndStateResult, ExitCode, FaultKind, FileResult, LineEvidence, LineResult, LineValue,
    RunResult, ScopeKind, TestResult,
};

fn end(role: &str, channel: &str, state: EndState) -> EndStateResult {
    EndStateResult {
        role: name(role),
        channel: channel.to_owned(),
        state,
    }
}

fn file_scope(input: Digest, setup_line: u32, teardown_line: u32) -> FileResult {
    let root = |line, segment, scope| {
        Box::new(scope_result(
            st(&input, line, &[File, segment]),
            scope,
            None,
            None,
            Verdict::NoVerdict,
            Vec::new(),
            Vec::new(),
        ))
    };
    FileResult {
        setup: Some(root(setup_line, ScopeSeg::Setup, ScopeKind::FileSetup)),
        teardown: Some(root(
            teardown_line,
            ScopeSeg::Teardown,
            ScopeKind::FileTeardown,
        )),

        input,
        setup_failed: false,
        cleanup_failed: false,
        engine_released: false,
        slot_overruns: Vec::new(),
        session_ends: Vec::new(),
        artifacts: Vec::new(),
    }
}

fn run(
    tests: Vec<TestResult>,
    end_states: Vec<EndStateResult>,
    files: Vec<FileResult>,
    attachments: Vec<String>,
) -> RunResult {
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
        files,
        cleanup_failures: Vec::new(),
        attachments,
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

fn path(segments: &[ScopeSeg]) -> Vec<ScopeSeg> {
    segments.to_vec()
}

fn judged(input: &Digest, line: u32, segments: &[ScopeSeg], verdict: Verdict) -> LineResult {
    line_result(st(input, line, segments), verdict)
}

/// The line with the value and origin its failed or inconclusive verdict line records (export
/// version 2), copied by hand from the reference record.
fn evidenced(line: LineResult, value: Option<Value>, origin: Origin) -> LineResult {
    LineResult {
        evidence: Some(Box::new(LineEvidence {
            value: value.map(LineValue::Known),
            origin: Some(origin),
            answer: None,
        })),
        ..line
    }
}

/// The line with the note its verdict line records (`stimulus_unconfirmed` on a passing
/// `never`, record version 6 rule 3: a line result keeps its notes), copied by hand from the
/// reference record.
fn unconfirmed(line: LineResult) -> LineResult {
    LineResult {
        notes: vec![crate::VerdictNote::StimulusUnconfirmed],
        ..line
    }
}

fn stepped(input: &Digest, line: u32, segments: &[ScopeSeg]) -> StepRef {
    st(input, line, segments)
}

/// `s1_boot` (exit 0): the test passes with its two window lines in its second step. The first
/// step holds no verdict line and no action that did not end `done`: 판정 없음.
pub fn result_s1_boot() -> RunResult {
    let f = digest_s1_boot();
    let s2 = path(&[File, Test(1), Step(2)]);
    let lines = vec![
        judged(&f, 17, &s2, Verdict::Pass),
        judged(&f, 18, &s2, Verdict::Pass),
    ];
    run(
        vec![test_result(
            stepped(&f, 6, &[File, Test(1)]),
            "Power-on boot check",
            Verdict::Pass,
            2,
            lines.clone(),
            vec![
                scope_result(
                    stepped(&f, 10, &[File, Test(1), Step(1)]),
                    ScopeKind::Step,
                    Some("Apply power"),
                    None,
                    Verdict::NoVerdict,
                    Vec::new(),
                    Vec::new(),
                ),
                scope_result(
                    stepped(&f, 14, &s2),
                    ScopeKind::Step,
                    Some("Ignition on, DUT boots"),
                    None,
                    Verdict::Pass,
                    Vec::new(),
                    lines,
                ),
            ],
            false,
        )],
        vec![
            end("ign", "1", EndState::Confirmed),
            end("main", "1", EndState::Confirmed),
            end("uart", "twin", EndState::Confirmed),
        ],
        Vec::new(),
        Vec::new(),
    )
}

pub fn exit_s1_boot() -> ExitCode {
    ExitCode::Clean
}

/// `s2_flash` (exit 0): the marker check passes; the met `wait until` is no check.
pub fn result_s2_flash() -> RunResult {
    let f = digest_s2_flash();
    let s2 = path(&[File, Test(1), Step(2)]);
    let lines = vec![judged(&f, 19, &s2, Verdict::Pass)];
    run(
        vec![test_result(
            stepped(&f, 4, &[File, Test(1)]),
            "Flash and run",
            Verdict::Pass,
            1,
            lines.clone(),
            vec![
                scope_result(
                    stepped(&f, 13, &[File, Test(1), Step(1)]),
                    ScopeKind::Step,
                    Some("Download and start"),
                    None,
                    Verdict::NoVerdict,
                    Vec::new(),
                    Vec::new(),
                ),
                scope_result(
                    stepped(&f, 18, &s2),
                    ScopeKind::Step,
                    Some("Check the marker"),
                    None,
                    Verdict::Pass,
                    Vec::new(),
                    lines,
                ),
            ],
            false,
        )],
        vec![end("main", "1", EndState::Confirmed)],
        Vec::new(),
        Vec::new(),
    )
}

pub fn exit_s2_flash() -> ExitCode {
    ExitCode::Clean
}

/// `s3_cycle` (exit 0): three rounds, each a step that holds the call and the passing call
/// window; the attachment of `attach trace` is part of the result.
pub fn result_s3_cycle() -> RunResult {
    let f = digest_s3_cycle();
    let mut lines = Vec::new();
    let mut scopes = Vec::new();
    let offs = [q(100, 0, "ms"), q(1, 0, "s"), q(5, 0, "s")];
    for (index, off) in (1u32..).zip(offs) {
        let step = path(&[File, Test(1), Iter(index), Step(1)]);
        let line = judged(&f, 26, &step, Verdict::Pass);
        lines.push(line.clone());
        let call = scope_result(
            stepped(&f, 24, &[File, Test(1), Iter(index), Step(1), Call(24)]),
            ScopeKind::Call,
            Some("power_cycle"),
            None,
            Verdict::NoVerdict,
            Vec::new(),
            Vec::new(),
        );
        let step_scope = scope_result(
            stepped(&f, 23, &step),
            ScopeKind::Step,
            Some("Power cycle and bus recovery"),
            None,
            Verdict::Pass,
            vec![call],
            vec![line],
        );
        scopes.push(scope_result(
            stepped(&f, 22, &[File, Test(1), Iter(index)]),
            ScopeKind::Iteration,
            None,
            round(index, 3, vec![("off_time", off)]),
            Verdict::Pass,
            vec![step_scope],
            Vec::new(),
        ));
    }
    run(
        vec![test_result(
            stepped(&f, 12, &[File, Test(1)]),
            "Power-cycle regression",
            Verdict::Pass,
            3,
            lines,
            scopes,
            false,
        )],
        vec![
            end("main", "1", EndState::Confirmed),
            end("bus", "twin", EndState::Confirmed),
        ],
        Vec::new(),
        vec!["attachments/trace.jsonl".to_owned()],
    )
}

pub fn exit_s3_cycle() -> ExitCode {
    ExitCode::Clean
}

/// `suite` (exit 1): `Boot windows` passes with eight checks and the holding the engine
/// released; `Ignition glitch` fails (the timed-out `wait until` and the watch); `Second
/// profile only` is skipped. The file scope is one result.
pub fn result_suite() -> RunResult {
    let f = digest_suite();
    let t1 = path(&[File, Test(1)]);
    let t2 = path(&[File, Test(2)]);
    let mut first = vec![
        judged(&f, 19, &t1, Verdict::Pass),
        judged(&f, 22, &t1, Verdict::Pass),
        unconfirmed(judged(&f, 23, &t1, Verdict::Pass)),
        judged(&f, 26, &t1, Verdict::Pass),
        judged(&f, 27, &t1, Verdict::Pass),
    ];
    let mut rounds = Vec::new();
    for index in 1u32..=3 {
        let iteration = path(&[File, Test(1), Iter(index)]);
        let line = judged(&f, 30, &iteration, Verdict::Pass);
        first.push(line.clone());
        rounds.push(scope_result(
            stepped(&f, 28, &iteration),
            ScopeKind::Iteration,
            None,
            round(index, 3, Vec::new()),
            Verdict::Pass,
            Vec::new(),
            vec![line],
        ));
    }
    let timed_out = evidenced(
        judged(&f, 39, &[File, Test(2), Step(1)], Verdict::Fail),
        Some(Value::Quantity(amps(0, 0))),
        Origin::Measured,
    );
    let not_run = judged(
        &f,
        44,
        &[File, Test(2), Step(2)],
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
    );
    let second = vec![
        timed_out.clone(),
        evidenced(
            judged(&f, 36, &t2, Verdict::Fail),
            Some(Value::Text("BOOT OK".to_owned())),
            Origin::Measured,
        ),
        not_run.clone(),
    ];
    run(
        vec![
            test_result(
                stepped(&f, 13, &t1),
                "Boot windows",
                Verdict::Pass,
                8,
                first,
                rounds,
                true,
            ),
            test_result(
                stepped(&f, 32, &t2),
                "Ignition glitch",
                Verdict::Fail,
                2,
                second,
                vec![
                    scope_result(
                        stepped(&f, 38, &[File, Test(2), Step(1)]),
                        ScopeKind::Step,
                        Some("Current that never comes"),
                        None,
                        Verdict::Fail,
                        Vec::new(),
                        vec![timed_out],
                    ),
                    scope_result(
                        stepped(&f, 41, &[File, Test(2), Step(2)]),
                        ScopeKind::Step,
                        Some("Glitch"),
                        None,
                        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
                        Vec::new(),
                        vec![not_run],
                    ),
                ],
                false,
            ),
            test_result(
                stepped(&f, 49, &[File, Test(3)]),
                "Second profile only",
                Verdict::Skipped(SkipReason::NotApplicable),
                0,
                Vec::new(),
                Vec::new(),
                false,
            ),
        ],
        vec![
            end("ign", "1", EndState::Confirmed),
            end("main", "1", EndState::Confirmed),
            end("uart", "twin", EndState::Confirmed),
            end("bus", "twin", EndState::Confirmed),
        ],
        vec![file_scope(f.clone(), 7, 11)],
        Vec::new(),
    )
}

pub fn exit_suite() -> ExitCode {
    ExitCode::Failed
}

/// `stream_faults` (exit 2): the port is lost in the last step, so the test is 오류 and every
/// end state is 알 수 없음. The steps before carry the verdict of their faults.
pub fn result_stream_faults() -> RunResult {
    let f = digest_stream_faults();
    let at = |k: u32| path(&[File, Test(1), Step(k)]);
    let gap = Verdict::Inconclusive(InconclusiveReason::ObservationGap);
    let weak = Verdict::Inconclusive(InconclusiveReason::WeakOrigin);
    let by_step: Vec<(u32, u32, &str, Verdict, Vec<LineResult>)> = vec![
        (
            1,
            10,
            "Item before the barrier",
            Verdict::Fail,
            vec![judged(&f, 13, &at(1), Verdict::Fail)],
        ),
        (
            2,
            15,
            "Gap in the sequence",
            gap,
            vec![judged(&f, 18, &at(2), gap)],
        ),
        (
            3,
            20,
            "Foreign clock and items not understood",
            gap,
            vec![judged(&f, 23, &at(3), gap)],
        ),
        (
            4,
            25,
            "Subscribe refused",
            gap,
            vec![judged(&f, 28, &at(4), gap)],
        ),
        (
            5,
            30,
            "Mark refused",
            gap,
            vec![judged(&f, 33, &at(5), gap)],
        ),
        (
            6,
            35,
            "Matching item of a weak origin",
            weak,
            // In record order: both lines are judged at `je`, in line order (FX-ENG4).
            vec![
                unconfirmed(judged(&f, 38, &at(6), Verdict::Pass)),
                evidenced(
                    judged(&f, 39, &at(6), weak),
                    None,
                    Origin::CommandedUnconfirmed,
                ),
            ],
        ),
        (7, 41, "Unknown subscription", Verdict::Error, Vec::new()),
    ];
    let mut lines = Vec::new();
    let mut scopes = Vec::new();
    for (k, line, title, verdict, judged_lines) in by_step {
        lines.extend(judged_lines.iter().cloned());
        scopes.push(scope_result(
            stepped(&f, line, &at(k)),
            ScopeKind::Step,
            Some(title),
            None,
            verdict,
            Vec::new(),
            judged_lines,
        ));
    }
    RunResult {
        arm_refusal: None,
        faults: vec![FaultKind::PortLost],
        ..run(
            vec![test_result(
                stepped(&f, 6, &[File, Test(1)]),
                "Stream faults",
                Verdict::Error,
                7,
                lines,
                scopes,
                false,
            )],
            vec![
                end("main", "1", EndState::Unknown),
                end("ign", "1", EndState::Unknown),
                end("uart", "twin", EndState::Unknown),
                end("bus", "twin", EndState::Unknown),
            ],
            Vec::new(),
            Vec::new(),
        )
    }
}

pub fn exit_stream_faults() -> ExitCode {
    ExitCode::Errored
}

/// `pair` (exit 1 over both files): `Supply on` of `pair_a.hbt` passes, `Ignition still open`
/// of `pair_b.hbt` fails; the test the selection left out has no result. Each file scope is
/// one result, in argument order.
pub fn result_pair() -> RunResult {
    let a = digest_pair_a();
    let b = digest_pair_b();
    let t1 = path(&[File, Test(1)]);
    run(
        vec![
            test_result(
                stepped(&a, 10, &t1),
                "Supply on",
                Verdict::Pass,
                1,
                vec![judged(&a, 13, &t1, Verdict::Pass)],
                Vec::new(),
                false,
            ),
            test_result(
                stepped(&b, 10, &t1),
                "Ignition still open",
                Verdict::Fail,
                1,
                vec![evidenced(
                    judged(&b, 13, &t1, Verdict::Fail),
                    Some(Value::Word(name("closed"))),
                    Origin::SetpointReadback,
                )],
                Vec::new(),
                false,
            ),
        ],
        vec![
            end("ign", "1", EndState::Confirmed),
            end("main", "1", EndState::Confirmed),
        ],
        vec![file_scope(a.clone(), 4, 8), file_scope(b.clone(), 5, 8)],
        Vec::new(),
    )
}

pub fn exit_pair() -> ExitCode {
    ExitCode::Failed
}

/// `demo_fan` (exit 0): both tests pass; each call scope holds the group's two actions and no
/// verdict line (the window of a call is judged by the caller, at the test's path).
pub fn result_demo_fan() -> RunResult {
    let f = digest_demo_fan();
    let t1 = path(&[File, Test(1)]);
    let t2 = path(&[File, Test(2)]);
    let call = |line: u32, segments: &[ScopeSeg]| {
        scope_result(
            stepped(&f, line, segments),
            ScopeKind::Call,
            Some("demo.spin_up"),
            None,
            Verdict::NoVerdict,
            Vec::new(),
            Vec::new(),
        )
    };
    run(
        vec![
            test_result(
                stepped(&f, 11, &t1),
                "Spin up",
                Verdict::Pass,
                2,
                vec![
                    judged(&f, 15, &t1, Verdict::Pass),
                    unconfirmed(judged(&f, 16, &t1, Verdict::Pass)),
                ],
                vec![call(13, &[File, Test(1), Call(13)])],
                false,
            ),
            test_result(
                stepped(&f, 20, &t2),
                "Alarm above 2800 rpm",
                Verdict::Pass,
                1,
                vec![judged(&f, 24, &t2, Verdict::Pass)],
                vec![call(22, &[File, Test(2), Call(22)])],
                false,
            ),
        ],
        vec![
            end("cooler", "twin", EndState::Confirmed),
            end("main", "1", EndState::Confirmed),
        ],
        vec![file_scope(f.clone(), 5, 9)],
        Vec::new(),
    )
}

pub fn exit_demo_fan() -> ExitCode {
    ExitCode::Clean
}
