//! The fold of a record to verdicts and the exit code.
//!
//! The rules are in the description document (`docs/interfaces/hbs_record.md`, sections 6
//! and 7). Nothing of a [`RunResult`] is stored in the record: it is always folded again from
//! the lines.

use hbs_schema::{Name, StepRef, Verdict};

use crate::event::{EndState, Event, FaultKind};

/// The verdict of one judging line of a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineResult {
    pub step: StepRef,
    pub verdict: Verdict,
}

/// The fold of one test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestResult {
    /// The step of the `test` line.
    pub step: StepRef,
    pub title: String,
    pub verdict: Verdict,
    /// The verdict lines of the body that carry a weight.
    pub checks: u32,
    /// Something in `setup` went wrong (준비 실패).
    pub setup_failed: bool,
    /// Something in `teardown` went wrong (정리 실패). It changes neither the verdict nor the
    /// exit code.
    pub cleanup_failed: bool,
    /// Every verdict line of the test (setup, body, teardown), in record order.
    pub lines: Vec<LineResult>,
}

/// The end state of one channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndStateResult {
    pub role: Name,
    pub channel: String,
    pub state: EndState,
}

/// The fold of one record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResult {
    /// The record ends with its tail. `false` is 미완.
    pub complete: bool,
    /// The record holds a `refused` line.
    pub refused: bool,
    /// The kinds of the `fault` lines, in record order.
    pub faults: Vec<FaultKind>,
    /// The header's target.
    pub source: hbs_schema::Source,
    /// One result per `enter` line, in record order.
    pub tests: Vec<TestResult>,
    /// One result per `end_state` line, in record order.
    pub end_states: Vec<EndStateResult>,
}

/// The exit code of `hbs run` (design 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitCode {
    /// Nothing failed, nothing was inconclusive, nothing erred.
    Clean = 0,
    /// A test failed or was inconclusive.
    Failed = 1,
    /// The run was refused, had a fault, a test erred or was aborted, or an end state is not
    /// confirmed.
    Errored = 2,
    /// No test was entered.
    NothingRan = 3,
    /// The record is incomplete.
    Unconfirmed = 4,
}

/// Why a sequence of events is not a record that folds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoldError {
    /// The first event is not a header, or there is no event.
    NoHeader,
    /// The header's `record` is not [`RECORD_VERSION`](crate::RECORD_VERSION).
    UnknownRecordVersion { record: u32 },
    /// The event at this place does not carry the number of its place.
    OutOfOrder { n: u64 },
    /// An event follows the tail.
    AfterTail { n: u64 },
    /// An event's source is not the header's target.
    MixedSource { n: u64 },
    /// An event stands where the record has no place for it (section 6.1 of the description
    /// document).
    Misplaced { n: u64 },
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// Folds a record into its result.
pub fn fold(_events: &[Event]) -> Result<RunResult, FoldError> {
    Err(FoldError::NotInThisStage)
}

/// The exit code of a folded record: the first rule that matches.
///
/// 1. [`ExitCode::Unconfirmed`] when the record is incomplete.
/// 2. [`ExitCode::Errored`] when the run was refused, has a fault, has a test whose verdict
///    is `Error` or `Aborted`, or has an end state other than `Confirmed`.
/// 3. [`ExitCode::Failed`] when a test's verdict is `Fail` or `Inconclusive`.
/// 4. [`ExitCode::NothingRan`] when no test was entered.
/// 5. [`ExitCode::Clean`] otherwise. A test whose verdict is `NoVerdict` does not change the
///    code; nothing calls it passed.
pub fn exit_code(result: &RunResult) -> ExitCode {
    let any_verdict =
        |wanted: fn(&Verdict) -> bool| result.tests.iter().any(|test| wanted(&test.verdict));
    if !result.complete {
        return ExitCode::Unconfirmed;
    }
    let errored = result.refused
        || !result.faults.is_empty()
        || any_verdict(|verdict| matches!(verdict, Verdict::Error | Verdict::Aborted))
        || result
            .end_states
            .iter()
            .any(|end| end.state != EndState::Confirmed);
    if errored {
        return ExitCode::Errored;
    }
    if any_verdict(|verdict| matches!(verdict, Verdict::Fail | Verdict::Inconclusive(_))) {
        return ExitCode::Failed;
    }
    if result.tests.is_empty() {
        return ExitCode::NothingRan;
    }
    ExitCode::Clean
}
