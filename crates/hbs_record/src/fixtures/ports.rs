//! FX-PORT (FR judgment 96 on the FX-ENG5 request 1): the reference records of record version 3
//! of the runs a lost port cut, `fixtures/s7/ports/`, embedded, with their typed forms and folds.
//!
//! Since FX-PORT the engine writes the judging lines a lost port cut in a setup or a body,
//! `not_evaluated(port_lost)`, after the fault and before the scopes are left (`hbs_engine.md`
//! 17.12.4). The records of versions 1 and 2 hold no such line and stay as they are
//! (`fixtures/s1/runs/sim_lost`, `fixtures/s2/runs/a_sim_lost`, `stream_faults`); the tests that
//! held a run the engine writes now against them hold it against these.
//!
//! - `sim_lost.run.jsonl`: the stage-1 `sim_lost` record with the header member `record` 3 and,
//!   after the fault, the three lines the loss cut: the window's undecided lines 9 (`expect`) and
//!   10 (`always`) and the check of line 12 after it.
//! - `a_sim_lost.run.jsonl`: the same lines under the header of the stage-2 re-issue
//!   `a_sim_lost`, its member `record` 3 (the record `hbs run` writes, masked).
//! - `stream_faults.run.jsonl`: the stage-2 `stream_faults` record with `record` 3 and, after
//!   the fault of the seventh step, the line that window left undecided (44, `expect`).
//!
//! Each typed form is the typed form of the record it widens (itself written by hand) with
//! the version 3 and the cut lines written here by hand; each fold is the fold of that record
//! with the cut lines among the lines of the test and of their scope. Nothing here comes from
//! the code under test.

use hbs_schema::ScopeSeg::{File, Step, Test};
use hbs_schema::{NotEvaluatedReason, ScopeSeg, StepRef, Verdict};
use hbs_script::fixtures::{digest_pass, digest_stream_faults};

use crate::fixtures::build::{at_line, numbered};
use crate::fixtures::{
    events_sim_lost, events_stream_faults, result_sim_lost, result_stream_faults,
};
use crate::{Event, EventBody, FaultKind, LineResult, Mode, RunResult, VerdictEvent};

/// `fixtures/s7/ports/sim_lost.run.jsonl`.
pub const TEXT_RUN_SIM_LOST_CUT: &str =
    include_str!("../../../../fixtures/s7/ports/sim_lost.run.jsonl");

/// `fixtures/s7/ports/a_sim_lost.run.jsonl`.
pub const TEXT_RUN_A_SIM_LOST_CUT: &str =
    include_str!("../../../../fixtures/s7/ports/a_sim_lost.run.jsonl");

/// `fixtures/s7/ports/stream_faults.run.jsonl`.
pub const TEXT_RUN_STREAM_FAULTS_CUT: &str =
    include_str!("../../../../fixtures/s7/ports/stream_faults.run.jsonl");

/// The record version of these records.
const VERSION: u32 = 3;

/// What a cut line is not evaluated for.
const CUT: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::PortLost);

/// The line of a check the lost port cut: nothing in it but its place, its mode and its reason.
fn cut_line(step: StepRef, mode: Mode) -> EventBody {
    EventBody::Verdict(VerdictEvent {
        unrun: None,
        step,
        mode,
        ordinal: None,
        window: None,
        evidence: None,
        clock: None,
        value: None,
        origin: None,
        computed_from: None,
        samples: 0,
        gap: None,
        read_late: None,
        verdict: CUT,
        hold: None,
        through: None,
        notes: Vec::new(),
        basis: None,
    })
}

/// The fold of a cut line.
fn cut_result(step: StepRef) -> LineResult {
    LineResult {
        evidence: None,
        notes: Vec::new(),
        blocked_by: None,
        step,
        verdict: CUT,
    }
}

/// `events` of version 3 with `cut` right after its fault `port_lost`, numbered again.
fn widened(record: &str, events: Vec<Event>, cut: Vec<EventBody>) -> Vec<Event> {
    let mut bodies: Vec<EventBody> = events.into_iter().map(|event| event.body).collect();
    match bodies.first_mut() {
        Some(EventBody::Header(header)) => header.record = VERSION,
        _ => panic!("hbs_record::fixtures: the record {record} has no header"),
    }
    let Some(fault) = bodies.iter().position(
        |body| matches!(body, EventBody::Fault(fault) if fault.kind == FaultKind::PortLost),
    ) else {
        panic!("hbs_record::fixtures: the record {record} has no lost port");
    };
    bodies.splice(fault + 1..fault + 1, cut);
    numbered(bodies)
}

fn pass_line(line: u32) -> StepRef {
    at_line(&digest_pass(), line, &[File, Test(1)])
}

fn stream_line(line: u32, path: &[ScopeSeg]) -> StepRef {
    at_line(&digest_stream_faults(), line, path)
}

/// The typed form of `sim_lost.run.jsonl`, line for line (the stage-1 `sim_lost` widened).
pub fn events_sim_lost_cut() -> Vec<Event> {
    widened(
        "sim_lost",
        events_sim_lost(),
        vec![
            cut_line(pass_line(9), Mode::Expect),
            cut_line(pass_line(10), Mode::Always),
            cut_line(pass_line(12), Mode::Expect),
        ],
    )
}

/// What `fold` gives for `sim_lost.run.jsonl`: the test an error (its scope left `port_lost`)
/// with no check, the three cut lines its lines, the end state unknown. Exit 2, as
/// `exit_sim_lost`.
pub fn result_sim_lost_cut() -> RunResult {
    let mut result = result_sim_lost();
    let Some(test) = result.tests.first_mut() else {
        panic!("hbs_record::fixtures: result_sim_lost has no test");
    };
    test.lines = vec![
        cut_result(pass_line(9)),
        cut_result(pass_line(10)),
        cut_result(pass_line(12)),
    ];
    result
}

/// The typed form of `stream_faults.run.jsonl`, line for line (the stage-2 `stream_faults`
/// widened).
pub fn events_stream_faults_cut() -> Vec<Event> {
    widened(
        "stream_faults",
        events_stream_faults(),
        vec![cut_line(
            stream_line(44, &[File, Test(1), Step(7)]),
            Mode::Expect,
        )],
    )
}

/// What `fold` gives for `stream_faults.run.jsonl`: the fold of `stream_faults` with the line of
/// the seventh step among the test's lines and the step's (the step stays an error: it was left
/// `port_lost`). Exit 2, as `exit_stream_faults`.
pub fn result_stream_faults_cut() -> RunResult {
    let mut result = result_stream_faults();
    let line = cut_result(stream_line(44, &[File, Test(1), Step(7)]));
    let Some(test) = result.tests.first_mut() else {
        panic!("hbs_record::fixtures: result_stream_faults has no test");
    };
    test.lines.push(line.clone());
    let Some(step) = test.scopes.last_mut() else {
        panic!("hbs_record::fixtures: result_stream_faults has no step");
    };
    step.lines.push(line);
    result
}
