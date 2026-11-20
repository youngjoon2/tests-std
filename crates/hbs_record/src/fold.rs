//! The fold of a record to verdicts and the exit code.
//!
//! The rules are in the description document (`docs/interfaces/hbs_record.md`, sections 6
//! and 7). Nothing of a [`RunResult`] is stored in the record: it is always folded again from
//! the lines.

use hbs_schema::{Digest, Name, ScopeSeg, Source, StepRef, Verdict};

use crate::event::{
    ActionOutcome, EndState, Enter, Event, EventBody, FaultKind, Flow, IterInfo, LineOutcome, Mode,
    RECORD_VERSION, ReadCause, ScopeKind,
};

/// The deepest nesting of scopes a record may hold: a test counts one, each step, call and
/// iteration inside it one more. A record is external input, so the fold and the drop of its
/// result never recurse deeper than this (ER-5), and it stays far below what a thread's stack
/// holds.
///
/// The deepest plan of contract 25 nests a test, one step (a step holds no step, through a
/// group call neither: `step-in-step`), `hbs_catalog::MAX_CALL_DEPTH` (8) calls and
/// `hbs_plan::MAX_LOOP_DEPTH` (8) loops, one iteration scope each: 18 scopes when the loop
/// bound counts the loops of the expanded plan, through its calls. Counted per file instead
/// (the test file and eight group files with eight loops each), the deepest plan would hold
/// 1 + 1 + 8 + 9 * 8 = 82 scopes, deeper than this bound (`hbs_record.md` 14 row 38).
pub const MAX_SCOPE_DEPTH: usize = 64;

/// The verdict of one judging line of a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineResult {
    pub step: StepRef,
    pub verdict: Verdict,
}

/// The fold of one scope inside a test: a step, a call or an iteration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeResult {
    /// The step of the line that opened the scope.
    pub step: StepRef,
    pub scope: ScopeKind,
    pub title: Option<String>,
    pub iter: Option<IterInfo>,
    /// The heaviest verdict of its children and lines (design 6.7).
    pub verdict: Verdict,
    /// The scopes nested in it, in record order.
    pub children: Vec<ScopeResult>,
    /// Its verdict lines, in record order.
    pub lines: Vec<LineResult>,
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
    /// The steps, calls and iterations of the test, outermost first, in record order.
    pub scopes: Vec<ScopeResult>,
    /// The engine released a holding the test still held at its end (design 6.7: recorded as
    /// a warning). It changes neither the verdict nor the exit code.
    pub engine_released: bool,
    /// The test did not run because the file's setup failed.
    pub file_setup_failed: bool,
}

/// The fold of the file scope of one test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileResult {
    /// The digest of the test file.
    pub input: Digest,
    /// Something in the file's setup went wrong (파일 준비 실패).
    pub setup_failed: bool,
    /// Something in the file's teardown went wrong.
    pub cleanup_failed: bool,
    /// The engine released a holding the file scope still held at its end.
    pub engine_released: bool,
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
    /// One result per test file whose file scope the record holds, in record order.
    pub files: Vec<FileResult>,
    /// The attachment files the record made part of the result, relative to the run folder,
    /// in record order.
    pub attachments: Vec<String>,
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
    /// An `enter` line would nest scopes deeper than [`MAX_SCOPE_DEPTH`].
    TooDeep { n: u64 },
    /// The stage stub (plan C-1): the event is of a form whose fold this stage does not have
    /// (section 6.4 of the description document).
    NotInThisStage { n: u64 },
}

/// Folds a record into its result.
///
/// The record is read from its first line on, and the first problem that makes it no record
/// is the answer (section 6.1). The first line must be a header of [`RECORD_VERSION`]; then
/// every line, the header included, is checked in the order of that table: its number, its
/// source, a tail before it, its form, its place.
///
/// Stage stub (plan C-1): a line of a form contract 29c adds (section 6.4: the line kinds
/// `subscribe`, `mark`, `event`, `let`, `resource`; a scope other than a test; a later flow,
/// cause or mode; a new member that holds something; a step path with a `step`, `call` or
/// `iter` segment) is [`FoldError::NotInThisStage`]. The fold of those lines and the bound
/// [`MAX_SCOPE_DEPTH`] are the wave package's (S2-N11).
///
/// A test's verdict is the heaviest of what its lines give (section 6.3): the weighted verdict
/// lines of the body, `Error` for an action or read of the body or the setup that did not end
/// `done`, `Error` for a verdict line of the setup that is not `pass`, and `Error` when the
/// test was left because the port was lost or was never left. On equal weight the earlier
/// one stays. When nothing gives a verdict the test has none ([`Verdict::NoVerdict`]): that is
/// not a pass. Lines of the teardown only set `cleanup_failed`, and the flow of a `leave` line
/// decides nothing else.
pub fn fold(events: &[Event]) -> Result<RunResult, FoldError> {
    let Some(EventBody::Header(header)) = events.first().map(|event| &event.body) else {
        return Err(FoldError::NoHeader);
    };
    if header.record != RECORD_VERSION {
        return Err(FoldError::UnknownRecordVersion {
            record: header.record,
        });
    }
    let mut folder = Folder::new(header.target);
    for (place, event) in (0u64..).zip(events) {
        let n = event.n;
        if n != place {
            return Err(FoldError::OutOfOrder { n });
        }
        if event.source != folder.source {
            return Err(FoldError::MixedSource { n });
        }
        if folder.complete {
            return Err(FoldError::AfterTail { n });
        }
        // The header at place 0 was read above; every later line must find its place.
        if place > 0 {
            folder.take(&event.body).map_err(|refusal| match refusal {
                Refusal::Later => FoldError::NotInThisStage { n },
                Refusal::Misplaced => FoldError::Misplaced { n },
            })?;
        }
    }
    Ok(folder.finish())
}

/// Why the fold does not take a line.
enum Refusal {
    /// The line is of a form whose fold this stage does not have (contract 29c).
    Later,
    /// The line has no place in the record where it stands.
    Misplaced,
}

/// A step path holds a segment of a later contract: `step:<k>`, `call:<line>`, `iter:<i>`.
fn later_path(step: &StepRef) -> bool {
    step.path.iter().any(|segment| {
        !matches!(
            segment,
            ScopeSeg::File | ScopeSeg::Test(_) | ScopeSeg::Setup | ScopeSeg::Teardown
        )
    })
}

/// The line is of a form of contract 29c that the stage-1 fold does not fold (section 6.4):
/// a new line kind, a new scope, flow, cause or mode, a new member that holds something, or a
/// step path with a later segment. Every stage-1 line is of no later form.
fn of_a_later_form(body: &EventBody) -> bool {
    match body {
        EventBody::Header(_)
        | EventBody::Refused(_)
        | EventBody::Fault(_)
        | EventBody::SafePlan(_)
        | EventBody::Safe(_)
        | EventBody::EndState(_)
        | EventBody::Tail => false,
        EventBody::Enter(enter) => {
            enter.scope != ScopeKind::Test
                || enter.title.is_none()
                || enter.iter.is_some()
                || later_path(&enter.step)
        }
        EventBody::Leave(leave) => {
            leave.scope != ScopeKind::Test
                || matches!(
                    leave.flow,
                    Flow::StoppedOnWatch | Flow::Skipped | Flow::FileSetupFailed
                )
                || leave.reason.is_some()
                || later_path(&leave.step)
        }
        EventBody::Action(action) => action.engine_release || later_path(&action.step),
        EventBody::Read(read) => {
            matches!(
                read.cause,
                ReadCause::Watch | ReadCause::Let | ReadCause::WaitUntil | ReadCause::Identity
            ) || !read.args.is_empty()
                || matches!(read.outcome, ActionOutcome::Refused(_))
                || read.step.as_ref().is_some_and(later_path)
        }
        EventBody::Wait(wait) => wait.late.is_none() || wait.until_met || later_path(&wait.step),
        EventBody::Verdict(verdict) => {
            !matches!(verdict.mode, Mode::Expect | Mode::Always)
                || verdict.hold.is_some()
                || verdict.through.is_some()
                || !verdict.notes.is_empty()
                || later_path(&verdict.step)
        }
        EventBody::Subscribe(_)
        | EventBody::Mark(_)
        | EventBody::Stream(_)
        | EventBody::Let(_)
        | EventBody::Resource(_) => true,
    }
}

/// Where a line of a test stands, read from its step path (section 6.3, rule 1).
#[derive(Clone, Copy)]
enum Context {
    Setup,
    Body,
    Teardown,
}

/// The fold so far.
struct Folder {
    /// The header's target: every line must carry it.
    source: Source,
    /// The tail was read.
    complete: bool,
    refused: bool,
    faults: Vec<FaultKind>,
    /// The tests that were left, in record order.
    tests: Vec<TestResult>,
    /// The test that was entered and not yet left.
    open: Option<OpenTest>,
    end_states: Vec<EndStateResult>,
}

impl Folder {
    fn new(source: Source) -> Folder {
        Folder {
            source,
            complete: false,
            refused: false,
            faults: Vec::new(),
            tests: Vec::new(),
            open: None,
            end_states: Vec::new(),
        }
    }

    /// Takes one line after the header. A line of a later form is refused before its place is
    /// looked at.
    fn take(&mut self, body: &EventBody) -> Result<(), Refusal> {
        if of_a_later_form(body) {
            return Err(Refusal::Later);
        }
        match body {
            // A second header.
            EventBody::Header(_) => return Err(Refusal::Misplaced),
            EventBody::Refused(_) => self.refused = true,
            EventBody::Fault(fault) => self.faults.push(fault.kind),
            // The safing of the run belongs to no test and gives no verdict; how it ended
            // shows in the end states.
            EventBody::SafePlan(_) | EventBody::Safe(_) => {}
            EventBody::Enter(enter) => {
                if self.open.is_some() {
                    return Err(Refusal::Misplaced);
                }
                // A test without a title is of a later form and was refused above.
                let Some(title) = &enter.title else {
                    return Err(Refusal::Later);
                };
                self.open = Some(OpenTest::new(enter, title));
            }
            EventBody::Leave(leave) => {
                let Some(open) = self.open.take_if(|open| open.step == leave.step) else {
                    return Err(Refusal::Misplaced);
                };
                let result = open.close(leave.flow != Flow::PortLost);
                self.tests.push(result);
            }
            EventBody::Action(action) => {
                let (open, context) = self.locate(&action.step)?;
                open.exchange(
                    context,
                    action.outcome == ActionOutcome::Issued(LineOutcome::Done),
                );
            }
            EventBody::Read(read) => match (&read.step, read.cause) {
                // The confirm read of the safing has no step and belongs to no test.
                (None, ReadCause::SafeConfirm) => {}
                (Some(_), ReadCause::SafeConfirm) | (None, _) => return Err(Refusal::Misplaced),
                (Some(step), ReadCause::Line | ReadCause::Window | ReadCause::Precondition) => {
                    let (open, context) = self.locate(step)?;
                    open.exchange(
                        context,
                        read.outcome == ActionOutcome::Issued(LineOutcome::Done),
                    );
                }
                // Of a later form, refused above.
                (
                    Some(_),
                    ReadCause::Watch | ReadCause::Let | ReadCause::WaitUntil | ReadCause::Identity,
                ) => {
                    return Err(Refusal::Later);
                }
            },
            EventBody::Wait(wait) => {
                self.locate(&wait.step)?;
            }
            EventBody::Verdict(verdict) => {
                let (open, context) = self.locate(&verdict.step)?;
                open.judged(context, &verdict.step, verdict.verdict);
            }
            EventBody::EndState(end) => self.end_states.push(EndStateResult {
                role: end.role.clone(),
                channel: end.channel.clone(),
                state: end.state,
            }),
            EventBody::Tail => self.complete = true,
            // Of later forms, refused above.
            EventBody::Subscribe(_)
            | EventBody::Mark(_)
            | EventBody::Stream(_)
            | EventBody::Let(_)
            | EventBody::Resource(_) => return Err(Refusal::Later),
        }
        Ok(())
    }

    /// The open test a step points into, and where in it. A step outside the open test, or a
    /// step while no test is open, has no place.
    fn locate(&mut self, step: &StepRef) -> Result<(&mut OpenTest, Context), Refusal> {
        let open = self.open.as_mut().ok_or(Refusal::Misplaced)?;
        let context = open.context_of(step).ok_or(Refusal::Misplaced)?;
        Ok((open, context))
    }

    /// The result. A test still open at the end of the record was never left.
    fn finish(mut self) -> RunResult {
        if let Some(open) = self.open.take() {
            self.tests.push(open.close(false));
        }
        RunResult {
            complete: self.complete,
            refused: self.refused,
            faults: self.faults,
            source: self.source,
            tests: self.tests,
            end_states: self.end_states,
            // Only lines of later forms give these, and the stage-1 fold takes none of them.
            files: Vec::new(),
            attachments: Vec::new(),
        }
    }
}

/// A test that was entered and not yet left.
struct OpenTest {
    step: StepRef,
    title: String,
    /// The heaviest verdict its lines gave so far, with its weight. On equal weight the
    /// earlier one stays.
    heaviest: Option<(u8, Verdict)>,
    checks: u32,
    setup_failed: bool,
    cleanup_failed: bool,
    lines: Vec<LineResult>,
}

impl OpenTest {
    fn new(enter: &Enter, title: &str) -> OpenTest {
        OpenTest {
            step: enter.step.clone(),
            title: title.to_owned(),
            heaviest: None,
            checks: 0,
            setup_failed: false,
            cleanup_failed: false,
            lines: Vec::new(),
        }
    }

    /// Where a step stands in this test: in the same file, with the test's path followed by
    /// nothing (body), by `setup` or by `teardown`. Any other step is no line of this test.
    fn context_of(&self, step: &StepRef) -> Option<Context> {
        if step.input != self.step.input {
            return None;
        }
        match step.path.strip_prefix(self.step.path.as_slice())? {
            [] => Some(Context::Body),
            [ScopeSeg::Setup] => Some(Context::Setup),
            [ScopeSeg::Teardown] => Some(Context::Teardown),
            _ => None,
        }
    }

    /// A verdict that may decide the test: kept when it is heavier than the one held.
    fn weigh(&mut self, verdict: Verdict) {
        let Some(weight) = verdict.weight() else {
            return;
        };
        if self.heaviest.is_none_or(|(held, _)| weight > held) {
            self.heaviest = Some((weight, verdict));
        }
    }

    /// The setup went wrong: 준비 실패, and the test is an error.
    fn setup_went_wrong(&mut self) {
        self.setup_failed = true;
        self.weigh(Verdict::Error);
    }

    /// An action or a read of this test. One that did not end `done` is an error in the body,
    /// a failed setup in the setup and a failed cleanup in the teardown.
    fn exchange(&mut self, context: Context, done: bool) {
        if done {
            return;
        }
        match context {
            Context::Setup => self.setup_went_wrong(),
            Context::Body => self.weigh(Verdict::Error),
            Context::Teardown => self.cleanup_failed = true,
        }
    }

    /// A verdict line of this test. Every one is a line of the result. In the body it is a
    /// check when it carries a weight; in the setup and the teardown it is no check, and one
    /// that is not `pass` fails the setup or the cleanup.
    fn judged(&mut self, context: Context, step: &StepRef, verdict: Verdict) {
        self.lines.push(LineResult {
            step: step.clone(),
            verdict,
        });
        match context {
            Context::Setup => {
                if verdict != Verdict::Pass {
                    self.setup_went_wrong();
                }
            }
            Context::Body => {
                if verdict.weight().is_some() {
                    // No record that fits in memory reaches the end of the count; saturating
                    // keeps the fold free of a panic on any input.
                    self.checks = self.checks.saturating_add(1);
                }
                self.weigh(verdict);
            }
            Context::Teardown => {
                if verdict != Verdict::Pass {
                    self.cleanup_failed = true;
                }
            }
        }
    }

    /// The result of the test. `left_whole`: it was left, and not because the port was lost.
    fn close(mut self, left_whole: bool) -> TestResult {
        if !left_whole {
            self.weigh(Verdict::Error);
        }
        TestResult {
            step: self.step,
            title: self.title,
            verdict: self
                .heaviest
                .map_or(Verdict::NoVerdict, |(_, verdict)| verdict),
            checks: self.checks,
            setup_failed: self.setup_failed,
            cleanup_failed: self.cleanup_failed,
            lines: self.lines,
            // Only lines of later forms give these, and the stage-1 fold takes none of them.
            scopes: Vec::new(),
            engine_released: false,
            file_setup_failed: false,
        }
    }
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
