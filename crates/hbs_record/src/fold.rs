//! The fold of a record to verdicts and the exit code.
//!
//! The rules are in the description document (`docs/interfaces/hbs_record.md`, sections 6
//! and 7). Nothing of a [`RunResult`] is stored in the record: it is always folded again from
//! the lines.

use std::collections::HashMap;

use hbs_schema::{
    Digest, InconclusiveReason, Name, NotEvaluatedReason, Origin, ScopeSeg, Source, StepRef,
    StopOn, Verdict,
};

use crate::event::{
    ActionOutcome, EndState, Enter, Event, EventBody, FaultKind, Flow, IterInfo, Leave,
    LineOutcome, Mode, ReadCause, ResourceEvent, ResourceOp, ResourceOutcome, SafeEvent, ScopeKind,
};
use crate::person::{OperatorAnswer, PersonCut};
use crate::stage_three::{
    ControlLoss, NodeErrorEvent, NotRunEvent, NotRunReason, RunEndEvent, StopEvent, StopKind,
};
use crate::value::LineValue;
use crate::version5::SuiteStopEvent;
use crate::version6::{Overrun, SlotEvent};
use crate::version7::{
    self, ArtifactEvent, ArtifactOutcome, SecretsHeader, SessionEndRow, SessionEndWarning,
    SessionWord,
};

/// The deepest nesting of scopes a record may hold: a test counts one, each step, call and
/// iteration inside it one more (a file's setup or teardown counts one, as a test does). A
/// record is external input, so the fold and the drop of its result never recurse deeper than
/// this (ER-5), and it stays far below what a thread's stack holds. The fold itself keeps its
/// open scopes in a list and does not recurse.
///
/// The deepest plan of contract 25 nests a test, one step (a step holds no step, through a
/// group call neither: `step-in-step`), `hbs_catalog::MAX_CALL_DEPTH` (8) calls and
/// `hbs_plan::MAX_LOOP_DEPTH` (8) loops, one iteration scope each: 18 scopes, because the loop
/// bound counts the loops of the expanded plan, through its calls (`hbs_plan.md` 4.10 item 12,
/// S2-C decisions 31 item 9). This bound is not shallower than that plan (`hbs_record.md` 14
/// rows 29 and 38).
pub const MAX_SCOPE_DEPTH: usize = 64;

/// The verdict of one judging line of a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineResult {
    /// Present only for an unrun planned line; the record preserves its open owner separately.
    pub blocked_by: Option<StepRef>,
    pub step: StepRef,
    pub verdict: Verdict,
    /// What the verdict line holds as its evidence when the line failed, was inconclusive or
    /// erred: its `value` and `origin` as recorded (the export's failure evidence, export
    /// version 2, FR-VER-13). `None` for any other verdict and when the line holds neither.
    /// It changes no verdict: the fold reads no value (section 6.4).
    pub evidence: Option<Box<LineEvidence>>,
    /// The notes of the verdict line, as recorded (record version 6, rule 3: a line of an
    /// overran slot carries `slot_overrun`). They change no verdict.
    pub notes: Vec<crate::VerdictNote>,
}

/// The value and the origin a verdict line recorded, as it recorded them, and for an `ask` the
/// answer its `ask` line recorded (record version 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineEvidence {
    pub value: Option<LineValue>,
    pub origin: Option<Origin>,
    /// The answer of the `ask` line of a verdict of mode `ask`: the line's source is the
    /// person's answer (사람의 답), not a device's origin. `None` for every other line.
    pub answer: Option<OperatorAnswer>,
}

impl LineEvidence {
    /// The evidence a verdict line keeps in its result: only a fail, an inconclusive or an
    /// error that holds a value or an origin, or that is a judged `ask` (`answer`, the answer of
    /// its `ask` line).
    pub fn of(
        event: &crate::VerdictEvent,
        answer: Option<OperatorAnswer>,
    ) -> Option<Box<LineEvidence>> {
        let kept = matches!(
            event.verdict,
            Verdict::Fail | Verdict::Inconclusive(_) | Verdict::Error
        );
        (kept && (event.value.is_some() || event.origin.is_some() || answer.is_some())).then(|| {
            Box::new(LineEvidence {
                value: event.value.clone(),
                origin: event.origin,
                answer,
            })
        })
    }
}

/// The fold of one scope inside a test: a step, a call or an iteration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeResult {
    /// The step of the line that opened the scope.
    pub step: StepRef,
    pub scope: ScopeKind,
    pub title: Option<String>,
    pub iter: Option<IterInfo>,
    /// The heaviest verdict of its children and lines, of its exchanges that did not end
    /// `done` (`Error`) and of its leaving (design 6.7). Without a weighted one: its first
    /// not-evaluated verdict, then its first skipped one, then [`Verdict::NoVerdict`]
    /// (section 6.3 rule 5, the same at every level).
    pub verdict: Verdict,
    /// The scopes nested in it, in record order.
    pub children: Vec<ScopeResult>,
    /// The verdict lines whose innermost scope it is, in record order.
    pub lines: Vec<LineResult>,
}

/// The fold of one test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestResult {
    /// The step of the `test` line.
    pub step: StepRef,
    pub title: String,
    pub verdict: Verdict,
    /// The verdict lines of the body, at any depth, that carry a weight.
    pub checks: u32,
    /// Something in `setup` went wrong (준비 실패).
    pub setup_failed: bool,
    /// Something in `teardown` went wrong, or a release by the engine did not end `done`
    /// (정리 실패). It changes neither the verdict nor the exit code.
    pub cleanup_failed: bool,
    /// Every verdict line of the test (setup, body, teardown, at any depth), in record order.
    pub lines: Vec<LineResult>,
    /// The steps, calls and iterations of the test, outermost first, in record order.
    pub scopes: Vec<ScopeResult>,
    /// The engine released a holding the test still held at its end (design 6.7: recorded as
    /// a warning). It changes neither the verdict nor the exit code.
    pub engine_released: bool,
    /// The test did not run because the file's setup failed.
    pub file_setup_failed: bool,
    /// Record version 5 (ADR 0058): the test did not run because its run suite's setup failed
    /// (오류(묶음 준비 실패)).
    pub suite_setup_failed: bool,
    /// Record version 2: a person's stop cut the test's setup or body; the test is
    /// [`Verdict::Aborted`] and this is its reason, the kind of the last stop that came while
    /// the setup or the body was under way. `None` when no stop cut it (a first stop during the
    /// teardown lets the teardown go on and cuts nothing).
    pub stopped: Option<StopKind>,
    /// The end of the run that cut the test's setup or body, the first that did (FR judgment 96
    /// on the FX-ENG4 request 1, FX-END: `TestResult::stopped` widened to the end's reason): a
    /// person's stop ([`NotRunReason::Stopped`], its kind in [`TestResult::stopped`]), or an end
    /// without a line of its own whose `run_end` line stood there (record version 3). The test is
    /// [`Verdict::Aborted`] and this is its reason: 중단(<the end>). `None` when no such end cut
    /// it. A lost control side or port is said by its own line and its flow, as before.
    pub cut_by: Option<NotRunReason>,
    /// Record version 4: the `operator` line without an answer that cut the test's setup or
    /// body, the first that did (FX-ASK1, judgment C2). `None` when none cut it (one in the
    /// teardown cuts nothing).
    pub operator_cut: Option<PersonCut>,
    /// Record version 6 (ADR 0067, rule 3): each slot of the test that did not keep its time,
    /// the step of its `slot` line and how it overran, in record order. A warning: it changes
    /// neither the verdict nor the exit code.
    pub slot_overruns: Vec<(StepRef, Overrun)>,
    /// Record version 7 (ADR 0061): each session that ended `failed` or `unknown` by itself while
    /// the test was open, in record order. A warning: it changes neither the verdict nor the exit
    /// code.
    pub session_ends: Vec<SessionEndWarning>,
    /// Record version 7 (ADR 0061): the `artifact` lines of the test, as recorded, in record
    /// order.
    pub artifacts: Vec<ArtifactEvent>,
}

/// The fold of the file scope of one test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileResult {
    /// The digest of the test file.
    pub input: Digest,
    /// Something in the file's setup went wrong (파일 준비 실패).
    pub setup_failed: bool,
    /// Something in the file's teardown went wrong, or a release by the engine did not end
    /// `done`.
    pub cleanup_failed: bool,
    /// The engine released a holding the file scope still held at its end.
    pub engine_released: bool,
    /// File setup root, with its verdict lines and nested scopes.
    pub setup: Option<Box<ScopeResult>>,
    /// File teardown root, with its verdict lines and nested scopes.
    pub teardown: Option<Box<ScopeResult>>,
    /// Record version 6 (ADR 0067; round 3 of package SLOT-N2): each slot of a step of its
    /// setup or teardown (a group's step it calls) that did not keep its time, as
    /// [`TestResult::slot_overruns`]: the `slot` line's step and its overrun, in record order.
    pub slot_overruns: Vec<(StepRef, Overrun)>,
    /// Record version 7 (ADR 0061), as [`TestResult::session_ends`]: in its setup or teardown, or
    /// outside every scope when the file's scope started the session.
    pub session_ends: Vec<SessionEndWarning>,
    /// Record version 7 (ADR 0061): the `artifact` lines of its setup and teardown, as
    /// [`TestResult::artifacts`].
    pub artifacts: Vec<ArtifactEvent>,
}

/// The end state of one channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndStateResult {
    pub role: Name,
    pub channel: String,
    pub state: EndState,
}

/// A failed cleanup in record order. A resource released without a source position is
/// identified by its record line alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupFailure {
    pub n: u64,
    pub step: Option<StepRef>,
    pub kind: String,
}

/// The fold of one record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResult {
    /// The record ends with its tail. `false` is 미완.
    pub complete: bool,
    /// A bench-shaped rehearsal declared in the header.
    pub rehearsal: bool,
    /// The controller was lost, even between tests or during final safety.
    pub control_lost: bool,
    /// The record holds a `refused` line.
    pub refused: bool,
    /// The final pre-test arming refusal when no test started.
    pub arm_refusal: Option<crate::ArmEvent>,
    /// The kinds of the `fault` lines, in record order.
    pub faults: Vec<FaultKind>,
    /// The header's target.
    pub source: hbs_schema::Source,
    /// One result per `enter` line of a test, in record order.
    pub tests: Vec<TestResult>,
    /// One result per `end_state` line, in record order.
    pub end_states: Vec<EndStateResult>,
    /// One result per test file whose file scope the record holds, in record order.
    pub files: Vec<FileResult>,
    /// The attachment files the record made part of the result, relative to the run folder,
    /// in record order.
    pub attachments: Vec<String>,
    pub cleanup_failures: Vec<CleanupFailure>,
    /// Record version 2: the person's stops the engine accepted, in record order.
    pub stops: Vec<StopEvent>,
    /// Record version 2: the selected tests the run's end left unrun (a person's stop, a "make
    /// safe", a lost control or port, an expired limit, ...), in record order. Each is 미평가
    /// with the reason of that end; none is in [`RunResult::tests`], which holds only the tests
    /// that were entered.
    pub not_run: Vec<NotRunEvent>,
    /// Record version 3 (FX-END): the `run_end` lines, in record order: the run's end that has
    /// no line of its own ("make safe", an expired limit, a suspend, an unstored safe plan, an
    /// identity mismatch, an error that ended the run), with where it found the run, and a later
    /// end that skipped what was left of the run (FX-ENG5: a "make safe" during the cleanup of a
    /// person's first stop), each end once. The first end that cut a test is its reason; a later
    /// one is a fact of the record. Each folds the exit code 2, whether or not a selected test
    /// was left.
    pub ends: Vec<RunEndEvent>,
    /// The errors of nodes without a verdict line (`node_error`), in record order. They gave
    /// their scope and test an `Error` (sections 6.5 and 20.3); here they are kept for the
    /// result lines, which show where and why (FR-GAP-7).
    pub node_errors: Vec<NodeErrorEvent>,
    /// Record version 5 (ADR 0058): the run suite's stop policy stopped the suite after the test
    /// this line names (`suite_stop`); the selected tests after it are in
    /// [`RunResult::not_run`] with the reason `suite_stopped`. `None`: no test stopped it.
    pub suite_stop: Option<SuiteStopEvent>,
    /// Record version 5 (ADR 0058): the run suite's setup failed (묶음 준비 실패); its selected
    /// tests are 오류(묶음 준비 실패) ([`TestResult::suite_setup_failed`]).
    pub suite_setup_failed: bool,
    /// Record version 5 (ADR 0058): the fold of the run suite's scope, its `setup` and
    /// `teardown` as a file scope's (`input` is the scope file's digest), when the record holds
    /// it. Its `setup_failed` is [`RunResult::suite_setup_failed`]; its `cleanup_failed` and
    /// `engine_released` say a failed cleanup of the suite and a holding of the suite's scope
    /// the engine released (엔진이 해제).
    pub suite_scope: Option<FileResult>,
    /// Record version 7 (ADR 0061 decision 25): one row per session of the run that did not end
    /// on a stop the run saw done, in the order of their starts. Each is in the exit code as a
    /// channel's end state is.
    pub session_ends: Vec<SessionEndRow>,
    /// Record version 7: the sessions that ended `failed` or `unknown` by themselves outside every
    /// open scope and that no file's or suite's scope started, as [`TestResult::session_ends`].
    pub session_warnings: Vec<SessionEndWarning>,
    /// Record version 7: the `artifact` lines outside every open scope, as
    /// [`TestResult::artifacts`].
    pub artifacts: Vec<ArtifactEvent>,
    /// Record version 7 (ADR 0062): the header's `secrets`, as recorded.
    pub secrets: Option<SecretsHeader>,
}

/// The exit code of `hbs run` (design 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitCode {
    /// Nothing failed, nothing was inconclusive, nothing erred.
    Clean = 0,
    /// A test failed or was inconclusive.
    Failed = 1,
    /// The run was refused, had a fault, a test erred or was aborted, or the run ended before a
    /// selected test began, or by an end of its own (a stop, a "make safe", ...).
    Errored = 2,
    /// No test ran: none was entered, or every one entered was skipped.
    NothingRan = 3,
    /// The record is incomplete, or an opened channel's or session's end is not confirmed.
    Unconfirmed = 4,
}

/// Why a sequence of events is not a record that folds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoldError {
    /// The next event would exceed the record line bound (header and tail included).
    TooManyLines { n: u64, limit: u64 },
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
    /// An event stands where the record has no place for it (sections 6.1 and 6.5 of the
    /// description document).
    Misplaced { n: u64 },
    /// An `enter` line would nest scopes deeper than [`MAX_SCOPE_DEPTH`].
    TooDeep { n: u64 },
}

/// Folds a record into its result.
///
/// The record is read from its first line on, and the first problem that makes it no record
/// is the answer (section 6.1). The first line must be a header of [`RECORD_VERSION`]; then
/// every line, the header included, is checked in the order of that table: its number, its
/// source, a tail before it, its place, its depth.
///
/// A line belongs to the innermost open scope whose path is a prefix of its step's path
/// (section 6.5 rule 7): a test, a file's setup or teardown, and the steps, calls and
/// iterations nested in them. A test's verdict is the heaviest of what its lines give
/// (sections 6.3 and 6.5): the weighted verdict lines of the body at any depth, `Error` for an
/// action or read of the body or the setup that did not end `done`, `Error` for a verdict line
/// of the setup that is not `pass`, `Error` when the test or a scope of its body was left
/// because the port was lost, never left, or left because the file's setup failed. On equal
/// weight the line that came first in the record stays. Without a weighted one the verdict is
/// the first not-evaluated verdict of the body, then the first skipped one (a test left with
/// flow `skipped` is skipped with its reason), then [`Verdict::NoVerdict`]: that is not a
/// pass. A scope folds by the same rules over its own lines and children. Lines of the
/// teardown only set `cleanup_failed`; a release by the engine sets `engine_released` and,
/// when it did not end `done`, `cleanup_failed`; the other flows decide nothing.
pub fn fold(events: &[Event]) -> Result<RunResult, FoldError> {
    let (header, rest) = events.split_first().ok_or(FoldError::NoHeader)?;
    let mut folder = crate::RecordFold::new(header)?;
    for event in rest {
        folder.push(event)?;
    }
    folder.finish()
}

/// Why the fold does not take a line.
pub(crate) enum Refusal {
    /// The line has no place in the record where it stands.
    Misplaced,
    /// The line opens a scope deeper than [`MAX_SCOPE_DEPTH`].
    TooDeep,
}

/// The place a scope that was never left gives its `Error`: after every line.
const NEVER_LEFT: u64 = u64::MAX;

/// Where a line of a test stands, read from its step path (section 6.3, rule 1). The lines of
/// a file's setup and teardown stand in [`Context::Setup`] and [`Context::Teardown`] of the
/// file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Context {
    Setup,
    Body,
    Teardown,
}

/// What may decide a verdict, gathered from the lines of a scope (section 6.3 rule 5). Each
/// candidate keeps the number of the line that gave it, so that on equal weight the earlier
/// line stays however the candidates reach the scope.
#[derive(Clone, Copy, Debug, Default)]
struct Weighing {
    /// The heaviest weighted candidate: its weight, its line, its verdict.
    heaviest: Option<(u8, u64, Verdict)>,
    /// The first not-evaluated candidate.
    not_evaluated: Option<(u64, Verdict)>,
    /// The first skipped candidate.
    skipped: Option<(u64, Verdict)>,
}

impl Weighing {
    /// A candidate the line numbered `at` gives.
    fn give(&mut self, at: u64, verdict: Verdict) {
        if let Some(weight) = verdict.weight() {
            if self
                .heaviest
                .is_none_or(|(held, held_at, _)| weight > held || (weight == held && at < held_at))
            {
                self.heaviest = Some((weight, at, verdict));
            }
            return;
        }
        let first = match verdict {
            Verdict::NotEvaluated(_) => &mut self.not_evaluated,
            Verdict::Skipped(_) => &mut self.skipped,
            // 판정 없음 gives nothing: it is what remains when nothing is given.
            _ => return,
        };
        if first.is_none_or(|(held_at, _)| at < held_at) {
            *first = Some((at, verdict));
        }
    }

    /// The candidates of a child scope reach its parent (design 6.7: the parent takes the
    /// heaviest child).
    fn take_in(&mut self, child: &Weighing) {
        if let Some((_, at, verdict)) = child.heaviest {
            self.give(at, verdict);
        }
        if let Some((at, verdict)) = child.not_evaluated {
            self.give(at, verdict);
        }
        if let Some((at, verdict)) = child.skipped {
            self.give(at, verdict);
        }
    }

    /// The verdict: the heaviest weighted candidate, else the first not-evaluated one, else
    /// the first skipped one, else 판정 없음.
    fn verdict(&self) -> Verdict {
        self.heaviest
            .map(|(_, _, verdict)| verdict)
            .or(self.not_evaluated.map(|(_, verdict)| verdict))
            .or(self.skipped.map(|(_, verdict)| verdict))
            .unwrap_or(Verdict::NoVerdict)
    }
}

/// What leaving a scope with this flow gives its verdict (section 6.3 rule 4, section 6.5
/// rule 3). `stopped_on_watch` and the stage-1 flows other than `port_lost` give nothing.
fn given_by(leave: &Leave) -> Option<Verdict> {
    match leave.flow {
        Flow::PortLost | Flow::FileSetupFailed | Flow::SuiteSetupFailed => Some(Verdict::Error),
        Flow::Skipped => leave.reason.map(Verdict::Skipped),
        Flow::RanToEnd | Flow::StoppedOnFail | Flow::StoppedOnError | Flow::StoppedOnWatch => None,
    }
}

/// The guard's refusal or the cause recorded by the endpoint for an issued exchange.
fn exchange_kind<'a>(
    outcome: &'a ActionOutcome,
    detail: Option<&'a hbs_schema::Detail>,
) -> &'a str {
    match outcome {
        ActionOutcome::Refused(refusal) => refusal.as_str(),
        ActionOutcome::Issued(result) => detail.map_or(result.as_str(), |detail| &detail.kind),
    }
}

/// What a `resource` line that did not end `done` is called among the failed cleanups: the
/// guard's refusal, or the cause it recorded.
fn resource_kind(resource: &ResourceEvent) -> &str {
    match resource.session.as_ref().and_then(|s| s.refusal.as_ref()) {
        Some(refusal) => refusal.as_str(),
        None => resource
            .detail
            .as_ref()
            .map_or(resource.outcome.as_str(), |detail| &detail.kind),
    }
}

/// Whether a line of the test file that asked something of a handle went wrong as an action that
/// did not end `done` does: a stream's `start` that failed, and from record version 7 (rule 2) a
/// session's `start`, `update` or `stop` that did not end `done`.
fn went_wrong(resource: &ResourceEvent) -> bool {
    let of_session = resource.session.is_some() || resource.op == ResourceOp::Update;
    match resource.op {
        ResourceOp::Start | ResourceOp::Update | ResourceOp::Stop if of_session => {
            resource.outcome != ResourceOutcome::Done
        }
        ResourceOp::Start => resource.outcome == ResourceOutcome::Failed,
        _ => false,
    }
}

/// The fold so far.
#[derive(Clone, Debug)]
pub(crate) struct Folder {
    /// The header's target: every line must carry it.
    pub(crate) source: Source,
    rehearsal: bool,
    /// The header's record version: a line of version 2 has no place in a record of version 1.
    version: u32,
    control_lost: bool,
    /// The tail was read.
    pub(crate) complete: bool,
    refused: bool,
    arm_refusal: Option<crate::ArmEvent>,
    faults: Vec<FaultKind>,
    /// The tests that were left, in record order.
    tests: Vec<TestResult>,
    /// The test or the file scope that was entered and not yet left, with what is open in it.
    open: Option<Open>,
    end_states: Vec<EndStateResult>,
    /// The file scopes that were left, one per test file, in record order.
    files: Vec<FileResult>,
    attachments: Vec<String>,
    cleanup_failures: Vec<CleanupFailure>,
    stops: Vec<StopEvent>,
    not_run: Vec<NotRunEvent>,
    ends: Vec<RunEndEvent>,
    node_errors: Vec<NodeErrorEvent>,
    /// The `ask` line just taken (record version 4): its verdict line of mode `ask` is the next
    /// line, with the verdict of its answer.
    asked: Option<(StepRef, OperatorAnswer)>,
    /// Record version 5 (ADR 0058): the stop words of the header's `suite`. `None`: the header
    /// has no `suite`, and no line of a suite has a place.
    suite: Option<Vec<StopOn>>,
    /// The test the line just taken left, with its folded verdict: a `suite_stop` stands right
    /// after it.
    left_test: Option<(StepRef, Verdict)>,
    suite_stop: Option<SuiteStopEvent>,
    suite_setup_failed: bool,
    suite_scope: Option<FileResult>,
    /// The suite's teardown was entered: no test, file scope or `not_run` line comes after.
    suite_closed: bool,
    /// Record version 6, rule 1: the `slot` line just taken, the step of its scope and whether
    /// it was cut (neither `held_to` nor `overrun`): the scope's `leave` is the next line.
    slot_taken: Option<(StepRef, bool)>,
    sessions: Sessions,
    session_warnings: Vec<SessionEndWarning>,
    artifacts: Vec<ArtifactEvent>,
    secrets: Option<SecretsHeader>,
}

/// The sessions of the record (record version 7), in the order of their starts. A session's facts
/// are its `resource` lines and the elements of the safe lines that name it.
#[derive(Clone, Debug, Default)]
struct Sessions {
    all: Vec<Session>,
    /// The place in `all` of the session of a name.
    by_id: HashMap<String, usize>,
    /// The session the last line of a handle named: an `artifact` line names the handle, right
    /// after the line of the call that ended its session.
    by_handle: HashMap<Name, usize>,
}

#[derive(Clone, Debug)]
struct Session {
    id: String,
    handle: Name,
    /// The start took the handle: the session may have run.
    held: bool,
    /// What the last fact leaves of the session.
    end: Option<EndState>,
    /// The scope whose line started it. `None`: a test's, which ends with the test.
    owner: Option<Owner>,
    /// Its saved artifacts so far, until an `attach` made them part of the result.
    saved: Vec<String>,
    attached: bool,
}

/// The scope that outlives its part and may hold a session after it was left.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Owner {
    File(Digest),
    Suite,
}

/// Whether a session in this state has ended, as the adapter said.
fn has_ended(state: Option<SessionWord>) -> bool {
    matches!(
        state,
        Some(SessionWord::Stopped | SessionWord::Finished | SessionWord::Failed)
    )
}

/// Whether a start with this outcome and state took its handle (`hbs_engine.md`, the table of a
/// start's outcomes): it ended `done` or nobody knows how it ended, or the device answered
/// otherwise and the session's state is not known to be `failed`.
fn holds_handle(outcome: ResourceOutcome, state: Option<SessionWord>) -> bool {
    match outcome {
        ResourceOutcome::Done | ResourceOutcome::Unknown => true,
        ResourceOutcome::DeviceRejected | ResourceOutcome::Failed => {
            state != Some(SessionWord::Failed)
        }
        ResourceOutcome::NotStarted
        | ResourceOutcome::AdapterRejected
        | ResourceOutcome::NotSent
        | ResourceOutcome::Refused => false,
    }
}

impl Sessions {
    /// The row a session's last fact gives it (`hbs_record.md`, "P3-C2A"), a `resource` line of
    /// this op. `None`: a stop the run saw done.
    fn end_after(line: &ResourceEvent, state: Option<SessionWord>) -> Option<EndState> {
        match line.op {
            ResourceOp::Stop if has_ended(state) && line.outcome == ResourceOutcome::Done => None,
            ResourceOp::Ended if has_ended(state) => Some(EndState::Commanded),
            ResourceOp::Stop if state == Some(SessionWord::Running) => Some(EndState::Failed),
            _ => Some(EndState::Unknown),
        }
    }

    /// A `resource` line. A start begins a session; a line of a session the record did not start
    /// is no fact of it.
    fn line(&mut self, line: &ResourceEvent, owner: Option<Owner>) {
        let Some(part) = &line.session else {
            return;
        };
        let Some(id) = &part.session_id else {
            return;
        };
        if line.op == ResourceOp::Start {
            self.by_id.insert(id.clone(), self.all.len());
            self.by_handle.insert(line.handle.clone(), self.all.len());
            self.all.push(Session {
                id: id.clone(),
                handle: line.handle.clone(),
                held: holds_handle(line.outcome, part.state),
                end: Sessions::end_after(line, part.state),
                owner,
                saved: Vec::new(),
                attached: false,
            });
            return;
        }
        let Some(&at) = self.by_id.get(id) else {
            return;
        };
        self.by_handle.insert(line.handle.clone(), at);
        if line.op != ResourceOp::Attach
            && let Some(session) = self.all.get_mut(at)
        {
            session.end = Sessions::end_after(line, part.state);
        }
    }

    /// The elements of a safe line.
    fn safe(&mut self, safe: &SafeEvent) {
        for element in &safe.sessions {
            let Some(session) = self
                .by_id
                .get(&element.session_id)
                .and_then(|at| self.all.get_mut(*at))
            else {
                continue;
            };
            session.end = Some(if has_ended(Some(element.state)) {
                EndState::Commanded
            } else if element.state == SessionWord::Running {
                EndState::Failed
            } else {
                EndState::Unknown
            });
        }
    }

    fn of_id(&mut self, id: &str) -> Option<&mut Session> {
        self.by_id.get(id).and_then(|at| self.all.get_mut(*at))
    }

    fn of_handle(&mut self, handle: &Name) -> Option<&mut Session> {
        self.by_handle
            .get(handle)
            .and_then(|at| self.all.get_mut(*at))
    }

    /// The rows of the run's session ends.
    fn rows(self) -> Vec<SessionEndRow> {
        self.all
            .into_iter()
            .filter(|session| session.held)
            .filter_map(|session| {
                session.end.map(|end| SessionEndRow {
                    session_id: session.id,
                    handle: session.handle,
                    end,
                })
            })
            .collect()
    }
}

/// Whether a verdict carries a reason of the person lines (record version 4): `no_operator` or
/// `operator_timeout` of 판정 불가 or of 미평가.
fn person_reason(verdict: Verdict) -> bool {
    matches!(
        verdict,
        Verdict::Inconclusive(InconclusiveReason::NoOperator | InconclusiveReason::OperatorTimeout)
            | Verdict::NotEvaluated(
                NotEvaluatedReason::NoOperator | NotEvaluatedReason::OperatorTimeout
            )
    )
}

/// A verdict line that holds nothing but its verdict: no sample, value, window, time or note.
fn bare(verdict: &crate::VerdictEvent) -> bool {
    verdict.samples == 0
        && verdict.value.is_none()
        && verdict.window.is_none()
        && verdict.evidence.is_none()
        && verdict.origin.is_none()
        && verdict.computed_from.is_none()
        && verdict.clock.is_none()
        && verdict.gap.is_none()
        && verdict.through.is_none()
        && verdict.hold.is_none()
        && verdict.notes.is_empty()
        && verdict.ordinal.is_none()
        && verdict.read_late.is_none()
        && verdict.basis.is_none()
}

/// The first record version whose lines may hold a step's slot: the line `slot`, the members
/// `ordinal` and `read_late`, the mode `expect_at_end` and the note `slot_overrun`
/// (`hbs_record.md`, "기록 판 6", ADR 0067).
const SLOT_SINCE: u32 = 6;

/// Whether a verdict line holds a spelling or a member of record version 6, and whether those
/// stand where rule 4 puts them: `ordinal` with the mode `expect` only, `read_late` with the mode
/// `expect_at_end` only. `None` when the line holds none of them.
fn slot_members(verdict: &crate::VerdictEvent) -> Option<bool> {
    let any = verdict.mode == Mode::ExpectAtEnd
        || verdict.notes.contains(&crate::VerdictNote::SlotOverrun)
        || verdict.ordinal.is_some()
        || verdict.read_late.is_some();
    any.then(|| {
        (verdict.ordinal.is_none() || verdict.mode == Mode::Expect)
            && (verdict.read_late.is_none() || verdict.mode == Mode::ExpectAtEnd)
    })
}

/// The first record version whose lines may hold the origin `computed` and the inputs of a
/// computed value (`hbs_record.md`, "기록 판 5", ADR 0059).
const COMPUTED_SINCE: u32 = 5;

/// The first record version whose `connection` lines may name a late result of the ladder
/// (`hbs_record.md`, "기록 판 5", the ENG-LATE part).
const LATE_CONNECTION_SINCE: u32 = 5;

/// Rule 4 of record version 5 (ADR 0059): the inputs of a computed value (`from` of a
/// `command_value` line, `computed_from` of a `let` or verdict line) stand exactly where the
/// line's origin is `computed`, and no input is itself `computed` (an input that was computed is
/// listed by the origins it rests on). Neither the origin nor the member stands in a record of
/// an earlier version. The fold reads no value to judge it (section 6.4).
fn computed_fits(
    version: u32,
    origin: Option<Origin>,
    inputs: Option<&[crate::version5::ComputedInput]>,
) -> bool {
    let computed = origin == Some(Origin::Computed);
    if version < COMPUTED_SINCE {
        return !computed && inputs.is_none();
    }
    match inputs {
        Some(inputs) => computed && inputs.iter().all(|input| input.origin != Origin::Computed),
        None => !computed,
    }
}

impl Folder {
    pub(crate) fn new(
        source: Source,
        rehearsal: bool,
        version: u32,
        suite: Option<Vec<StopOn>>,
        secrets: Option<SecretsHeader>,
    ) -> Folder {
        Folder {
            source,
            rehearsal,
            version,
            control_lost: false,
            complete: false,
            refused: false,
            arm_refusal: None,
            faults: Vec::new(),
            tests: Vec::new(),
            open: None,
            end_states: Vec::new(),
            files: Vec::new(),
            attachments: Vec::new(),
            cleanup_failures: Vec::new(),
            stops: Vec::new(),
            not_run: Vec::new(),
            ends: Vec::new(),
            node_errors: Vec::new(),
            asked: None,
            suite,
            left_test: None,
            suite_stop: None,
            suite_setup_failed: false,
            suite_scope: None,
            suite_closed: false,
            slot_taken: None,
            sessions: Sessions::default(),
            session_warnings: Vec::new(),
            artifacts: Vec::new(),
            secrets,
        }
    }

    /// The verdict of the test the last line taken left (ADR 0058): `Some` right after a test's
    /// `leave`, until the next line.
    pub(crate) fn left_test(&self) -> Option<Verdict> {
        self.left_test.as_ref().map(|(_, verdict)| *verdict)
    }

    /// The open test or file scope, for a line that must stand in one.
    fn open(&mut self) -> Result<&mut Open, Refusal> {
        self.open.as_mut().ok_or(Refusal::Misplaced)
    }

    /// Whether the line of the end a `not_run` line names came before it (the FX-STOP section's
    /// rule 5, widened by FX-ENG4): a person's stop after a `stop` line, a control loss after a
    /// `control_lost` line, a lost port after a `fault` line `port_lost`. The other ends have no
    /// line of their own in every record: since FX-END the engine writes their `run_end` line
    /// before (record version 3), and a record written before has none, so the `not_run` line
    /// stands without it, as it did.
    fn ended_by(&self, reason: NotRunReason) -> bool {
        match reason {
            NotRunReason::Stopped => !self.stops.is_empty(),
            // Record version 5 (ADR 0058): after the `suite_stop` line.
            NotRunReason::SuiteStopped => self.suite_stop.is_some(),
            NotRunReason::ControlLost => self.control_lost,
            NotRunReason::PortLost => self.faults.contains(&FaultKind::PortLost),
            _ => true,
        }
    }

    fn cleanup(&mut self, n: u64, step: Option<&StepRef>, kind: &str) {
        self.cleanup_failures.push(CleanupFailure {
            n,
            step: step.cloned(),
            kind: kind.to_owned(),
        });
    }

    /// Takes the line numbered `n`, after the header.
    pub(crate) fn take(&mut self, n: u64, body: &EventBody) -> Result<(), Refusal> {
        // What only record version 7 has stands nowhere in a record of version 1 to 6.
        if self.version < version7::VERSION && version7::only_here(body) {
            return Err(Refusal::Misplaced);
        }
        // Record version 4: an `ask` line is followed by its verdict line of mode `ask`, of the
        // same step, and by nothing else.
        let asked = self.asked.take();
        // Record version 5 (ADR 0058): a `suite_stop` stands right after its test's `leave`.
        let left = self.left_test.take();
        if let Some((step, _)) = &asked
            && !matches!(body, EventBody::Verdict(verdict) if verdict.mode == Mode::Ask && &verdict.step == step && verdict.unrun.is_none())
        {
            return Err(Refusal::Misplaced);
        }
        // Record version 6, rules 1 and 2 (ADR 0067): a `slot` line stands right before the
        // `leave` of its step's scope, and a cut slot's step is not left `ran_to_end`.
        if let Some((step, cut)) = self.slot_taken.take()
            && !matches!(body, EventBody::Leave(leave) if leave.step == step && leave.scope == ScopeKind::Step && !(cut && leave.flow == Flow::RanToEnd))
        {
            return Err(Refusal::Misplaced);
        }
        // Record version 5 (ADR 0059): only a code command's computed value, with its inputs, is
        // of the origin `computed` (rule 4); a value a device gave (a read, an event item) never
        // is.
        let fits = match body {
            EventBody::CommandValue(line) => {
                computed_fits(self.version, line.origin, line.from.as_deref())
            }
            EventBody::Let(line) => {
                computed_fits(self.version, line.origin, line.computed_from.as_deref())
            }
            EventBody::Verdict(verdict) => computed_fits(
                self.version,
                verdict.origin,
                verdict.computed_from.as_deref(),
            ),
            EventBody::Read(read) => read
                .values
                .iter()
                .all(|value| value.origin != Origin::Computed),
            EventBody::Stream(stream) => stream.items.iter().all(|item| {
                !matches!(
                    item,
                    crate::StreamItemLine::Understood {
                        origin: Origin::Computed,
                        ..
                    }
                )
            }),
            _ => true,
        };
        if !fits {
            return Err(Refusal::Misplaced);
        }
        match body {
            EventBody::Arm(arm) => {
                self.arm_refusal = (arm.state == crate::ArmState::Refused).then(|| arm.clone());
            }
            EventBody::Connection(connection)
                if self.version < LATE_CONNECTION_SINCE && connection.action.is_late() =>
            {
                // The late results of the ladder are spellings of record version 5 (ENG-LATE).
                return Err(Refusal::Misplaced);
            }
            EventBody::Manual(_)
            | EventBody::Pause(_)
            | EventBody::Ladder(_)
            | EventBody::Connection(_)
            | EventBody::JournalFailure(_) => {}
            EventBody::ControlLost(loss) => {
                // The loss of a wrong control line is a spelling of record version 2.
                if self.version < 2 && loss.reason == ControlLoss::ProtocolFault {
                    return Err(Refusal::Misplaced);
                }
                let cuts = self.version >= 3;
                self.control_lost = true;
                if let Some(scope) = loss.engine_release {
                    let step = loss.step.as_ref().ok_or(Refusal::Misplaced)?;
                    match (scope, &mut self.open) {
                        // A file's release, or a run suite's (record version 5: its scope is
                        // released as a file's, at the suite setup's step), outside every scope.
                        (crate::ReleaseScope::File, None) => {
                            let file = self.released_outside(step).ok_or(Refusal::Misplaced)?;
                            file.engine_released = true;
                            file.cleanup_failed = true;
                        }
                        (crate::ReleaseScope::Test, Some(open)) if matches!(&open.outer, Outer::Test(test) if &test.step == step) => {
                            open.released(false)
                        }
                        (crate::ReleaseScope::File, Some(open)) if matches!(&open.outer, Outer::File(file) if matches!(file.kind, ScopeKind::FileTeardown | ScopeKind::SuiteTeardown) && &file.step == step) => {
                            open.released(false)
                        }
                        _ => return Err(Refusal::Misplaced),
                    }
                    self.cleanup(n, Some(step), loss.reason.as_str());
                } else if let Some(step) = &loss.step {
                    let open = self.open()?;
                    let place = open.position(step)?;
                    open.interrupted(n, place);
                    if place.context == Context::Teardown {
                        self.cleanup(n, Some(step), loss.reason.as_str());
                    } else if cuts {
                        // A loss in a setup or a body cut it: the judging lines it cut are
                        // not evaluated for it after this line (record version 3, FX-ENG5).
                        open.cut_by(NotRunReason::ControlLost);
                    }
                } else if let Some(open) = &mut self.open {
                    let place = open.inner.len().checked_sub(1).map_or_else(
                        || Place {
                            scope: None,
                            context: match &open.outer {
                                Outer::Test(_) => Context::Body,
                                Outer::File(file) => file.part,
                            },
                        },
                        |index| Place {
                            scope: Some(index),
                            context: open.inner[index].context,
                        },
                    );
                    open.interrupted(n, place);
                    if place.context == Context::Teardown {
                        self.cleanup(n, None, loss.reason.as_str());
                    }
                }
            }
            EventBody::NodeError(error) => {
                // The phase of an `operator` line is a spelling of record version 4 (FX-ASK1).
                if self.version < 4 && error.phase == crate::NodePhase::Operator {
                    return Err(Refusal::Misplaced);
                }
                let open = self.open()?;
                let place = open.place(&error.step)?;
                open.exchange(n, place, false);
                if place.context == Context::Teardown {
                    self.cleanup(n, Some(&error.step), &error.cause.kind);
                }
                self.node_errors.push(error.clone());
            }
            EventBody::Stop(stop) => self.stop(n, stop)?,
            EventBody::RunEnd(end) => self.run_end(n, end)?,
            EventBody::NotRun(test) => {
                // Outside every test and file scope, naming a test, after the line of its end
                // when that end has one in every record (FX-ENG4); never after a suite's
                // teardown began (record version 5, rule 3).
                if self.version < 2
                    || self.suite_closed
                    || self.open.is_some()
                    || !self.ended_by(test.reason)
                    || !matches!(
                        test.step.path.as_slice(),
                        [ScopeSeg::File, ScopeSeg::Test(_)]
                    )
                {
                    return Err(Refusal::Misplaced);
                }
                self.not_run.push(test.clone());
            }
            // A second header.
            EventBody::Header(_) => return Err(Refusal::Misplaced),
            EventBody::Refused(_) => self.refused = true,
            // From record version 3 a lost port cuts the open test or file scope (FX-PORT): the
            // judging lines it cut are `not_evaluated(port_lost)` after this line, as after the
            // line of any other end (`hbs_engine.md` 17.12.4). The line has no step: it cuts
            // whatever is open, and a cut line of a teardown has no place all the same. In a
            // record of version 1 or 2 it cuts nothing: those lines have no place there.
            EventBody::Fault(fault) => {
                if fault.kind == FaultKind::PortLost
                    && self.version >= 3
                    && let Some(open) = &mut self.open
                {
                    open.cut_by(NotRunReason::PortLost);
                }
                self.faults.push(fault.kind);
            }
            // The safing of the run belongs to no test and gives no verdict; how it ended
            // shows in the end states. A subscription and the stream lines stand anywhere
            // after the header and give no verdict (rules 2, 4 and 7 of section 6.5).
            EventBody::SafePlan(_) | EventBody::Subscribe(_) | EventBody::Stream(_) => {}
            EventBody::Safe(safe) => self.sessions.safe(safe),
            EventBody::Enter(enter) => self.enter(enter)?,
            EventBody::Leave(leave) => self.leave(n, leave)?,
            // A release of the scope of a file without a teardown stands after the file's last
            // test, where its teardown would stand, outside any open scope: such a file has no
            // file scope open after its tests (S2-C decision 47's C1, which corrects decision 41
            // item 3 (a)). It belongs to the file scope its step names.
            EventBody::Action(action) if action.engine_release && self.open.is_none() => {
                let done = action.outcome == ActionOutcome::Issued(LineOutcome::Done);
                if action.step.path.first() == Some(&ScopeSeg::Suite) {
                    // The release of a suite's scope without a teardown (record version 5): at
                    // the suite setup's step, after every file.
                    self.suite_released(&action.step, done)?;
                } else {
                    self.file_released(Some(&action.step.input), done)?;
                }
                if !done {
                    self.cleanup(
                        n,
                        Some(&action.step),
                        exchange_kind(&action.outcome, action.detail.as_ref()),
                    );
                }
            }
            EventBody::Action(action) => {
                let open = self.open()?;
                let place = open.place(&action.step)?;
                let done = action.outcome == ActionOutcome::Issued(LineOutcome::Done);
                if action.engine_release {
                    open.released(done);
                } else {
                    open.exchange(n, place, done);
                }
                if !done && (action.engine_release || place.context == Context::Teardown) {
                    self.cleanup(
                        n,
                        Some(&action.step),
                        exchange_kind(&action.outcome, action.detail.as_ref()),
                    );
                }
            }
            EventBody::Read(read) => match (&read.step, read.cause) {
                // The confirm read of the safing has no step and belongs to no test.
                (None, ReadCause::SafeConfirm | ReadCause::Manual) => {}
                (Some(_), ReadCause::SafeConfirm | ReadCause::Manual) | (None, _) => {
                    return Err(Refusal::Misplaced);
                }
                (Some(step), _) => {
                    let open = self.open()?;
                    let place = open.place(step)?;
                    let done = read.outcome == ActionOutcome::Issued(LineOutcome::Done);
                    open.exchange(n, place, done);
                    if !done && place.context == Context::Teardown {
                        self.cleanup(
                            n,
                            Some(step),
                            exchange_kind(&read.outcome, read.detail.as_ref()),
                        );
                    }
                }
            },
            EventBody::Verdict(verdict) => {
                // A line an end other than a person's stop cut is a spelling of record version 3
                // (FX-ENG5): only a line of that version cuts with its end (`run_end`, and
                // `control_lost` from version 3), so in a record of version 1 or 2 such a line
                // finds no cut and has no place.
                //
                // Record version 4 (FX-ASK1): a verdict of mode `ask` and the reasons of the
                // person lines stand nowhere before it. A judged `ask` (anything but 미평가)
                // follows its `ask` line, holds nothing but the verdict of that line's answer;
                // the 판정 불가 reasons of the person lines are an `ask`'s only.
                if self.version < 4 && (verdict.mode == Mode::Ask || person_reason(verdict.verdict))
                {
                    return Err(Refusal::Misplaced);
                }
                let answer = asked.map(|(_, answer)| answer);
                if verdict.mode == Mode::Ask {
                    // An `ask` that did not run has no `ask` line; one that ran is judged.
                    let judged = !matches!(verdict.verdict, Verdict::NotEvaluated(_));
                    // One whose text the run could not show errs without an `ask` line.
                    let fits = match answer {
                        Some(answer) => {
                            judged && answer.ask_verdict() == Some(verdict.verdict) && bare(verdict)
                        }
                        None => !judged || verdict.verdict == Verdict::Error,
                    };
                    if !fits {
                        return Err(Refusal::Misplaced);
                    }
                } else if matches!(verdict.verdict, Verdict::Inconclusive(_))
                    && person_reason(verdict.verdict)
                {
                    return Err(Refusal::Misplaced);
                }
                // Record version 6 (ADR 0067): its spellings and members stand in no record of
                // an earlier version, and `ordinal` and `read_late` stand with their modes only
                // (rule 4). They change no verdict.
                match slot_members(verdict) {
                    Some(fits) if !fits || self.version < SLOT_SINCE => {
                        return Err(Refusal::Misplaced);
                    }
                    _ => {}
                }
                let open = self.open()?;
                let place = open.verdict_place(verdict)?;
                open.judged(n, place, verdict, answer);
                if place.context == Context::Teardown && verdict.verdict != Verdict::Pass {
                    self.cleanup(
                        n,
                        Some(&verdict.step),
                        verdict
                            .verdict
                            .reason()
                            .unwrap_or(verdict.verdict.kind().as_str()),
                    );
                }
            }
            // Record version 4 (FX-ASK1): an `ask` line has the place of its step and an answer
            // of an `ask`; its verdict line comes next.
            EventBody::Ask(line) => {
                if self.version < 4 || !line.answer.of_ask() {
                    return Err(Refusal::Misplaced);
                }
                self.open()?.place(&line.step)?;
                self.asked = Some((line.step.clone(), line.answer));
            }
            // An `operator` line without an answer cut its part (design 6.6): in a setup or a
            // body the test (in a file setup the file's setup) is 판정 불가 for it, and the judging
            // lines it cut are not evaluated for it after this line. In a teardown it cuts
            // nothing: it is a failed cleanup and the cleanup goes on.
            EventBody::Operator(line) => {
                if self.version < 4 || !line.answer.of_operator() {
                    return Err(Refusal::Misplaced);
                }
                let open = self.open()?;
                let place = open.place(&line.step)?;
                if let Some(reason) = line.answer.cut() {
                    // The test's deciding line in a report (judgment C2): the first cut.
                    if let Outer::Test(test) = &mut open.outer
                        && place.context != Context::Teardown
                        && test.operator_cut.is_none()
                    {
                        test.operator_cut = Some(PersonCut {
                            step: line.step.clone(),
                            answer: line.answer,
                            after: test.lines.len(),
                        });
                    }
                    open.unanswered(n, place, reason);
                    if place.context == Context::Teardown {
                        self.cleanup(n, Some(&line.step), reason.as_str());
                    }
                }
            }
            // A wait, a mark and a `let` give no verdict; they have their place.
            EventBody::Wait(wait) => {
                self.open()?.place(&wait.step)?;
            }
            EventBody::Mark(mark) => {
                let slots = self.version >= SLOT_SINCE;
                let open = self.open()?;
                // Record version 6 (ADR 0067): the barrier of the next slot of the grid stands
                // in the scope of the slot before it and names a line of the next slot's step,
                // not entered yet: the step right after the innermost open step in its list
                // (round 3 of package SLOT-N2, J192).
                if slots {
                    open.place(&mark.step)
                        .or_else(|_| open.next_sibling_step(&mark.step))?;
                } else {
                    open.place(&mark.step)?;
                }
            }
            EventBody::Slot(slot) => self.slot(slot)?,
            EventBody::CommandValue(line) => {
                self.open()?.place(&line.step)?;
            }
            EventBody::Let(line) => {
                // A command output and a copied name are spellings of record version 2.
                if self.version < 2 && !matches!(line.source, crate::LetSource::Reading { .. }) {
                    return Err(Refusal::Misplaced);
                }
                self.open()?.place(&line.step)?;
            }
            EventBody::Resource(resource) => {
                self.resource(n, resource)?;
                if resource.engine_release && resource.outcome != ResourceOutcome::Done {
                    self.cleanup(n, resource.step.as_ref(), resource_kind(resource));
                }
            }
            EventBody::Artifact(artifact) => self.artifact(artifact)?,
            EventBody::EndState(end) => self.end_states.push(EndStateResult {
                role: end.role.clone(),
                channel: end.channel.clone(),
                state: end.state,
            }),
            EventBody::Tail => self.complete = true,
            EventBody::SuiteStop(stop) => self.suite_stopped(stop, left)?,
        }
        Ok(())
    }

    /// A `slot` line (record version 6, rules 1 to 3, ADR 0067): it stands in the open step
    /// scope its `step` names, the innermost one, right before that scope's `leave`; `held_to`
    /// and `overrun` never stand together, and a line with neither is a cut slot, whose step is
    /// not left `ran_to_end`. An overrun is the test's warning: it changes no verdict.
    fn slot(&mut self, slot: &SlotEvent) -> Result<(), Refusal> {
        if self.version < SLOT_SINCE || (slot.held_to.is_some() && slot.overrun.is_some()) {
            return Err(Refusal::Misplaced);
        }
        let open = self.open()?;
        let place = open.place(&slot.step)?;
        let innermost = open.inner.len().checked_sub(1);
        let fits = place.scope.is_some()
            && place.scope == innermost
            && open.inner.last().is_some_and(|scope| {
                scope.kind == ScopeKind::Step && scope.step.path == slot.step.path
            });
        if !fits {
            return Err(Refusal::Misplaced);
        }
        let scope_step = open
            .inner
            .last()
            .map(|scope| scope.step.clone())
            .ok_or(Refusal::Misplaced)?;
        if let Some(overrun) = &slot.overrun {
            let warning = (slot.step.clone(), overrun.clone());
            match &mut open.outer {
                Outer::Test(test) => test.slot_overruns.push(warning),
                Outer::File(file) => file.result.slot_overruns.push(warning),
            }
        }
        let cut = slot.held_to.is_none() && slot.overrun.is_none();
        self.slot_taken = Some((scope_step, cut));
        Ok(())
    }

    /// Record version 5, rule 1 (ADR 0058): the `suite_stop` line of a suite run stands right
    /// after the `leave` of the test it names, outside every scope, once per record and before
    /// the suite's teardown; its verdict is that test's folded verdict, and a word of the
    /// header's `suite.stop_on` stops on it.
    fn suite_stopped(
        &mut self,
        stop: &SuiteStopEvent,
        left: Option<(StepRef, Verdict)>,
    ) -> Result<(), Refusal> {
        let Some(words) = &self.suite else {
            return Err(Refusal::Misplaced);
        };
        let fits = self.open.is_none()
            && self.suite_stop.is_none()
            && !self.suite_closed
            && left.is_some_and(|(step, verdict)| {
                step == stop.step
                    && verdict.kind() == stop.verdict
                    && words.iter().any(|word| word.stops(&verdict))
            });
        if !fits {
            return Err(Refusal::Misplaced);
        }
        self.suite_stop = Some(stop.clone());
        Ok(())
    }

    /// A person's stop (record version 2, the FX-STOP section of `hbs_record.md`). With a step it
    /// stands in the open test or file scope there. In a setup or a body it cuts the test or the
    /// file's setup: [`Verdict::Aborted`] for the scope it stands in and for the test (or the
    /// file's root), the stop's kind as the test's reason, and the not-evaluated lines the engine
    /// writes for what did not run are no failed setup and may stand under the scopes the stop
    /// left unentered (section 6.5 rule 8, widened to a stop). In a teardown a first stop cuts
    /// nothing (the cleanup goes on); a second stop skips the rest of the cleanup, a failed
    /// cleanup of that kind. Without a step it changes no test. Every stop folds the exit code 2.
    fn stop(&mut self, n: u64, stop: &StopEvent) -> Result<(), Refusal> {
        if self.version < 2 {
            return Err(Refusal::Misplaced);
        }
        if let Some(step) = &stop.step {
            let open = self.open()?;
            let place = open.position(step)?;
            match place.context {
                Context::Setup | Context::Body => open.stopped(n, place, stop.kind),
                Context::Teardown => {
                    if stop.kind == StopKind::SecondStop {
                        open.cleanup_cut();
                        self.cleanup(n, Some(step), stop.kind.as_str());
                    }
                }
            }
        }
        self.stops.push(stop.clone());
        Ok(())
    }

    /// The run's end that has no line of its own (record version 3, FX-END, `hbs_record.md`
    /// 「끝 자체를 적는 줄」). Its reason is one of those ends: a person's stop, a lost control
    /// side and a lost port are said by their own lines, so a `run_end` line with their reason
    /// has no place. With a step it stands where a person's stop stands (the open test or file
    /// scope there, rule 1 of the FX-STOP section): in a setup or a body it cuts the test or the
    /// file's setup, [`Verdict::Aborted`] for the scope it stands in and for the test (or the
    /// file's root), and the first end that cut the test is its reason (`TestResult::cut_by`);
    /// nothing failed, so it sets no failed setup and counts no check. In a teardown it skipped
    /// the rest of that cleanup (design 7: such an end goes to the safety sequence without the
    /// cleanup): a failed cleanup of the end's spelling. Without a step it changes no test.
    /// Every such line folds the exit code 2: the run was cut (중단).
    ///
    /// A later end that skipped what was left of the run has its line too (FX-ENG5: a "make
    /// safe" during the cleanup of a person's first stop); the first end that cut a test stays its
    /// reason. The same end is said once: a second line of one reason has no place. The judging
    /// lines an end cut in a setup or a body are not evaluated for it after its line.
    fn run_end(&mut self, n: u64, end: &RunEndEvent) -> Result<(), Refusal> {
        if self.version < 3
            || end.reason.has_own_line()
            || self.ends.iter().any(|said| said.reason == end.reason)
        {
            return Err(Refusal::Misplaced);
        }
        if let Some(step) = &end.step {
            let open = self.open()?;
            let place = open.position(step)?;
            match place.context {
                Context::Setup | Context::Body => {
                    open.aborted(n, place, end.reason);
                    open.cut_by(end.reason);
                }
                Context::Teardown => {
                    open.cleanup_cut();
                    self.cleanup(n, Some(step), end.reason.as_str());
                }
            }
        }
        self.ends.push(end.clone());
        Ok(())
    }

    /// An `enter` line. A test or a file's setup or teardown opens when nothing is open; a
    /// step, a call or an iteration opens inside the innermost open scope.
    fn enter(&mut self, enter: &Enter) -> Result<(), Refusal> {
        // Record version 5, rule 3 (ADR 0058): the segment `suite` begins the path of a suite's
        // setup and teardown only.
        let in_suite = enter.step.path.first() == Some(&ScopeSeg::Suite);
        let outer = match enter.scope {
            ScopeKind::Step | ScopeKind::Call | ScopeKind::Iteration => {
                return self.open()?.enter(enter);
            }
            // After a suite's teardown began, no test and no file scope is entered; after the
            // suite's stop no test is (rules 1 and 2: every selected test left is `not_run`
            // `suite_stopped`; the teardown of the file under way still stands).
            _ if self.suite_closed
                || in_suite != is_suite_scope(enter.scope)
                || (enter.scope == ScopeKind::Test && self.suite_stop.is_some()) =>
            {
                return Err(Refusal::Misplaced);
            }
            // A test has a title and no round: its result holds a title and no round.
            ScopeKind::Test => match (&enter.title, &enter.iter) {
                (Some(title), None) => Outer::Test(OpenTest::new(enter, title)),
                _ => return Err(Refusal::Misplaced),
            },
            // A file scope has neither: its result holds neither.
            ScopeKind::FileSetup | ScopeKind::FileTeardown => {
                if enter.title.is_some() || enter.iter.is_some() {
                    return Err(Refusal::Misplaced);
                }
                Outer::File(OpenFile::new(enter))
            }
            // A suite's setup before every test and file scope and once, its teardown after
            // every one, each at its part's own path, in a record whose header has a `suite`
            // (rule 3).
            ScopeKind::SuiteSetup | ScopeKind::SuiteTeardown => {
                let (part, first) = if enter.scope == ScopeKind::SuiteSetup {
                    let first = self.tests.is_empty()
                        && self.files.is_empty()
                        && self.not_run.is_empty()
                        && self.suite_scope.is_none();
                    (ScopeSeg::Setup, first)
                } else {
                    (ScopeSeg::Teardown, true)
                };
                let fits = self.suite.is_some()
                    && first
                    && self.open.is_none()
                    && enter.title.is_none()
                    && enter.iter.is_none()
                    && enter.step.path == [ScopeSeg::Suite, part];
                if !fits {
                    return Err(Refusal::Misplaced);
                }
                if enter.scope == ScopeKind::SuiteTeardown {
                    self.suite_closed = true;
                }
                Outer::File(OpenFile::new(enter))
            }
        };
        if self.open.is_some() {
            return Err(Refusal::Misplaced);
        }
        self.open = Some(Open {
            outer,
            inner: Vec::new(),
            cut: Vec::new(),
            unanswered: Vec::new(),
        });
        Ok(())
    }

    /// A `leave` line: it leaves the innermost open scope, which it names by the step and the
    /// kind of its `enter`. A reason stands with the flow `skipped` only.
    fn leave(&mut self, n: u64, leave: &Leave) -> Result<(), Refusal> {
        if (leave.flow == Flow::Skipped) != leave.reason.is_some()
            || (leave.flow == Flow::SuiteSetupFailed && self.suite.is_none())
        {
            return Err(Refusal::Misplaced);
        }
        let given = given_by(leave);
        let open = self.open()?;
        if !open.inner.is_empty() {
            let scope = open
                .inner
                .pop_if(|scope| scope.step == leave.step && scope.kind == leave.scope)
                .ok_or(Refusal::Misplaced)?;
            open.close_scope(scope, n, given);
            return Ok(());
        }
        let Some(open) = self.open.take_if(|open| open.outer.is_left_by(leave)) else {
            return Err(Refusal::Misplaced);
        };
        match open.outer {
            Outer::Test(mut test) => {
                if let Some(verdict) = given {
                    test.weighing.give(n, verdict);
                }
                test.file_setup_failed = leave.flow == Flow::FileSetupFailed;
                test.suite_setup_failed = leave.flow == Flow::SuiteSetupFailed;
                let left = test.close();
                self.left_test = Some((left.step.clone(), left.verdict));
                self.tests.push(left);
            }
            Outer::File(mut file) => {
                if let Some(verdict) = given {
                    file.root.weighing.give(n, verdict);
                }
                if is_suite_scope(file.kind) {
                    self.suite_left(file.close());
                } else {
                    self.file_left(file.close());
                }
            }
        }
        Ok(())
    }

    /// A suite's setup or teardown was left (record version 5): its flags join the suite
    /// scope's result, and a failed setup is the suite's (rule 3).
    fn suite_left(&mut self, left: FileResult) {
        self.suite_setup_failed |= left.setup_failed;
        match &mut self.suite_scope {
            Some(scope) => {
                scope.setup_failed |= left.setup_failed;
                scope.cleanup_failed |= left.cleanup_failed;
                scope.engine_released |= left.engine_released;
                scope.slot_overruns.extend(left.slot_overruns);
                scope.session_ends.extend(left.session_ends);
                scope.artifacts.extend(left.artifacts);
                if let Some(setup) = left.setup {
                    scope.setup = Some(setup);
                } else {
                    scope.teardown = left.teardown;
                }
            }
            None => self.suite_scope = Some(left),
        }
    }

    /// A `resource` line. One with a step stands where its step is; one without (a release by
    /// the engine) stands anywhere, and a release belongs to the open test or file scope. A
    /// release of a run suite's scope carries the suite's step (record version 5, F3 of the
    /// SUITE-N1 review): inside the suite's teardown it is the teardown's, outside every scope
    /// the suite setup's ([`Folder::suite_released`]). An `attach` that ended `done` makes its
    /// file part of the result. A session's lines (record version 7) are [`Folder::session`]'s.
    fn resource(&mut self, n: u64, resource: &ResourceEvent) -> Result<(), Refusal> {
        let done = resource.outcome == ResourceOutcome::Done;
        self.session(n, resource)?;
        if let Some(step) = &resource.step {
            if resource.engine_release && self.open.is_none() {
                return self.suite_released(step, done);
            }
            let open = self.open()?;
            let place = open.place(step)?;
            if resource.engine_release {
                open.released(done);
            } else if went_wrong(resource) {
                open.exchange(n, place, false);
                if place.context == Context::Teardown {
                    self.cleanup(n, Some(step), resource_kind(resource));
                }
            }
        } else if resource.engine_release {
            match self.open.as_mut() {
                Some(open) => open.released(done),
                // After the last test of a file without a teardown: the file's (above).
                None => self.file_released(None, done)?,
            }
        }
        if resource.op == ResourceOp::Attach
            && done
            && let Some(path) = &resource.path
        {
            self.attachments.push(path.clone());
        }
        Ok(())
    }

    /// What a session's `resource` line is besides a line of its step (record version 7, rules 1
    /// and 3): a fact of its session, and for an `ended` with the state `failed` or `unknown` a
    /// warning of the open test or file scope; outside every scope, of the file or the suite
    /// whose scope started the session. An `ended` has no step and releases nothing. An `attach`
    /// makes the session's saved artifacts part of the result, those still to come too.
    fn session(&mut self, n: u64, line: &ResourceEvent) -> Result<(), Refusal> {
        if line.op == ResourceOp::Ended && (line.step.is_some() || line.engine_release) {
            return Err(Refusal::Misplaced);
        }
        let owner = match &self.open {
            Some(Open {
                outer: Outer::File(file),
                ..
            }) if is_suite_scope(file.kind) => Some(Owner::Suite),
            Some(Open {
                outer: Outer::File(file),
                ..
            }) => Some(Owner::File(file.step.input.clone())),
            _ => None,
        };
        self.sessions.line(line, owner);
        let Some(part) = &line.session else {
            return Ok(());
        };
        let Some(id) = &part.session_id else {
            return Ok(());
        };
        if line.op == ResourceOp::Attach
            && line.outcome == ResourceOutcome::Done
            && let Some(session) = self.sessions.of_id(id)
        {
            session.attached = true;
            self.attachments.append(&mut session.saved);
        }
        if line.op != ResourceOp::Ended {
            return Ok(());
        }
        let Some(state @ (SessionWord::Failed | SessionWord::Unknown)) = part.state else {
            return Ok(());
        };
        let warning = SessionEndWarning {
            n,
            session_id: id.clone(),
            handle: line.handle.clone(),
            state,
            detail: line.detail.clone(),
        };
        let owner = self.sessions.of_id(id).and_then(|s| s.owner.clone());
        let warnings = match &mut self.open {
            Some(open) => match &mut open.outer {
                Outer::Test(test) => &mut test.session_ends,
                Outer::File(file) => &mut file.result.session_ends,
            },
            None => match owner {
                Some(Owner::Suite) => self.suite_scope.as_mut(),
                Some(Owner::File(input)) => self.files.iter_mut().rfind(|file| file.input == input),
                None => None,
            }
            .map_or(&mut self.session_warnings, |file| &mut file.session_ends),
        };
        warnings.push(warning);
        Ok(())
    }

    /// An `artifact` line (record version 7, rule 4): with a step it has the place of its step,
    /// without one it stands anywhere. It belongs to the open test or file scope, or to the run,
    /// and gives no verdict. Outside every open scope a step is that of a release by the engine
    /// of what a file's or a run suite's scope held: the artifact is that scope's.
    fn artifact(&mut self, artifact: &ArtifactEvent) -> Result<(), Refusal> {
        if let (Some(step), Some(open)) = (&artifact.step, &self.open) {
            open.place(step)?;
        }
        if artifact.outcome == ArtifactOutcome::Saved
            && let Some(handle) = &artifact.handle
            && let Some(session) = self.sessions.of_handle(handle)
        {
            if session.attached {
                self.attachments.push(artifact.path.clone());
            } else {
                session.saved.push(artifact.path.clone());
            }
        }
        if let Some(open) = &mut self.open {
            match &mut open.outer {
                Outer::Test(test) => &mut test.artifacts,
                Outer::File(file) => &mut file.result.artifacts,
            }
        } else if let Some(step) = &artifact.step {
            // As for the release itself, no file's comes after the suite's teardown began.
            if self.suite_closed {
                return Err(Refusal::Misplaced);
            }
            let scope = self.released_outside(step).ok_or(Refusal::Misplaced)?;
            &mut scope.artifacts
        } else {
            &mut self.artifacts
        }
        .push(artifact.clone());
        Ok(())
    }

    /// A release by the engine outside every open scope: it belongs to the file scope that
    /// `input` names, or to the last file scope left when the line names none. A release with
    /// no such file scope has no place. A run suite's releases carry its step
    /// ([`Folder::suite_released`]): one without a step is never the suite's, and none stands
    /// after the suite's teardown began, when every file is done (record version 5).
    fn file_released(&mut self, input: Option<&Digest>, done: bool) -> Result<(), Refusal> {
        if self.suite_closed {
            return Err(Refusal::Misplaced);
        }
        let file = match input {
            Some(input) => self.files.iter_mut().rfind(|file| file.input == *input),
            None => self.files.last_mut(),
        }
        .ok_or(Refusal::Misplaced)?;
        file.engine_released = true;
        file.cleanup_failed |= !done;
        Ok(())
    }

    /// A release by the engine of what a run suite's scope held, outside every open scope
    /// (record version 5, F3 of the SUITE-N1 review): a suite without a teardown releases at its
    /// setup's step (`suite`, `setup`), after every file, as a file without one does. The line
    /// names the suite's scope by that step; any other step has no place here.
    fn suite_released(&mut self, step: &StepRef, done: bool) -> Result<(), Refusal> {
        if step.path.first() != Some(&ScopeSeg::Suite) {
            return Err(Refusal::Misplaced);
        }
        let scope = self.released_outside(step).ok_or(Refusal::Misplaced)?;
        scope.engine_released = true;
        scope.cleanup_failed |= !done;
        Ok(())
    }

    /// The scope a release by the engine outside every open scope stands for, by its step
    /// (S2-C decision 47's C1, record version 5): the latest file scope, or the run suite's
    /// scope when the step's path begins with `suite`, whose setup stood at that step and that
    /// has no teardown.
    fn released_outside(&mut self, step: &StepRef) -> Option<&mut FileResult> {
        let fits = |scope: &FileResult| {
            scope.input == step.input
                && scope.teardown.is_none()
                && scope
                    .setup
                    .as_ref()
                    .is_some_and(|setup| setup.step == *step)
        };
        if step.path.first() == Some(&ScopeSeg::Suite) {
            self.suite_scope.as_mut().filter(|scope| fits(scope))
        } else {
            self.files.iter_mut().rfind(|file| fits(file))
        }
    }

    /// A file scope was left: its flags join the file's result.
    fn file_left(&mut self, left: FileResult) {
        match self.files.last_mut().filter(|file| {
            file.input == left.input
                && if left.setup.is_some() {
                    file.setup.is_none()
                } else {
                    file.teardown.is_none()
                }
        }) {
            Some(file) => {
                file.setup_failed |= left.setup_failed;
                file.cleanup_failed |= left.cleanup_failed;
                file.engine_released |= left.engine_released;
                file.slot_overruns.extend(left.slot_overruns);
                file.session_ends.extend(left.session_ends);
                file.artifacts.extend(left.artifacts);
                if let Some(setup) = left.setup {
                    file.setup = Some(setup);
                } else {
                    file.teardown = left.teardown;
                }
            }
            None => self.files.push(left),
        }
    }

    /// The result. A scope still open at the end of the record was never left.
    pub(crate) fn finish(mut self) -> RunResult {
        if let Some(mut open) = self.open.take() {
            while let Some(scope) = open.inner.pop() {
                open.close_scope(scope, NEVER_LEFT, Some(Verdict::Error));
            }
            match open.outer {
                Outer::Test(mut test) => {
                    test.weighing.give(NEVER_LEFT, Verdict::Error);
                    self.tests.push(test.close());
                }
                Outer::File(mut file) => {
                    file.root.weighing.give(NEVER_LEFT, Verdict::Error);
                    if is_suite_scope(file.kind) {
                        self.suite_left(file.close());
                    } else {
                        self.file_left(file.close());
                    }
                }
            }
        }
        RunResult {
            complete: self.complete,
            rehearsal: self.rehearsal,
            control_lost: self.control_lost,
            refused: self.refused,
            arm_refusal: self.arm_refusal.filter(|_| self.tests.is_empty()),
            faults: self.faults,
            source: self.source,
            tests: self.tests,
            end_states: self.end_states,
            files: self.files,
            attachments: self.attachments,
            cleanup_failures: self.cleanup_failures,
            stops: self.stops,
            not_run: self.not_run,
            ends: self.ends,
            node_errors: self.node_errors,
            suite_stop: self.suite_stop,
            suite_setup_failed: self.suite_setup_failed,
            suite_scope: self.suite_scope,
            session_ends: self.sessions.rows(),
            session_warnings: self.session_warnings,
            artifacts: self.artifacts,
            secrets: self.secrets,
        }
    }
}

/// Whether a scope is a run suite's setup or teardown (record version 5, ADR 0058).
fn is_suite_scope(kind: ScopeKind) -> bool {
    matches!(kind, ScopeKind::SuiteSetup | ScopeKind::SuiteTeardown)
}

/// Where a line stands: the open step, call or iteration that holds it (`None`: the test or
/// the file scope itself), and its context.
#[derive(Clone, Copy)]
struct Place {
    scope: Option<usize>,
    context: Context,
}

/// The test or file scope that is open, and the steps, calls and iterations open in it.
#[derive(Clone, Debug)]
struct Open {
    outer: Outer,
    /// Outermost first.
    inner: Vec<OpenScope>,
    /// The ends of the run that cut its setup or body, by their lines, each once: a person's
    /// stop (record version 2), and from record version 3 a `run_end` line and a lost control
    /// side (FX-ENG5) and a lost port (FX-PORT). The judging lines an end cut are not evaluated
    /// for it.
    cut: Vec<NotRunReason>,
    /// The reasons of the `operator` lines without an answer that cut its setup or body (record
    /// version 4, FX-ASK1), each once. The judging lines they cut are not evaluated for them.
    unanswered: Vec<NotEvaluatedReason>,
}

#[derive(Clone, Debug)]
enum Outer {
    Test(OpenTest),
    File(OpenFile),
}

impl Outer {
    /// The `leave` names this scope: the step and the kind of its `enter`.
    fn is_left_by(&self, leave: &Leave) -> bool {
        match self {
            Outer::Test(test) => leave.scope == ScopeKind::Test && leave.step == test.step,
            Outer::File(file) => leave.scope == file.kind && leave.step == file.step,
        }
    }
}

impl Open {
    /// Where a line with this step stands (section 6.5 rule 7): in the innermost open scope
    /// whose path is a prefix of the step's path. A step, a call, an iteration and a file
    /// scope hold the lines of exactly their path; a test holds its path followed by nothing
    /// (body), by `setup` or by `teardown`. The lines of a scope are in the file of its
    /// `enter`, except in a call, whose lines are in the group's file (`hbs_plan.md` 3.2),
    /// which the record does not name. Any other step has no place.
    fn place(&self, step: &StepRef) -> Result<Place, Refusal> {
        for (index, scope) in self.inner.iter().enumerate().rev() {
            let Some(rest) = step.path.strip_prefix(scope.step.path.as_slice()) else {
                continue;
            };
            if !rest.is_empty() || !scope.holds_lines_of(&step.input) {
                return Err(Refusal::Misplaced);
            }
            return Ok(Place {
                scope: Some(index),
                context: scope.context,
            });
        }
        let context = match &self.outer {
            Outer::Test(test) => {
                if step.input != test.step.input {
                    return Err(Refusal::Misplaced);
                }
                match step.path.strip_prefix(test.step.path.as_slice()) {
                    Some([]) => Context::Body,
                    Some([ScopeSeg::Setup]) => Context::Setup,
                    Some([ScopeSeg::Teardown]) => Context::Teardown,
                    _ => return Err(Refusal::Misplaced),
                }
            }
            Outer::File(file) => {
                if step.input != file.step.input || step.path != file.step.path {
                    return Err(Refusal::Misplaced);
                }
                file.part
            }
        };
        Ok(Place {
            scope: None,
            context,
        })
    }

    /// A line of the step right after the innermost open scope, a step, in the same list: its
    /// path is that scope's path with the step's ordinal one higher, in the same file (record
    /// version 6: the barrier of the next slot of the grid). It stands in that open step.
    fn next_sibling_step(&self, step: &StepRef) -> Result<Place, Refusal> {
        let index = self.inner.len().checked_sub(1).ok_or(Refusal::Misplaced)?;
        let scope = self.inner.get(index).ok_or(Refusal::Misplaced)?;
        if scope.kind != ScopeKind::Step || step.input != scope.step.input {
            return Err(Refusal::Misplaced);
        }
        let (Some((ScopeSeg::Step(open), parent)), Some((ScopeSeg::Step(next), rest))) =
            (scope.step.path.split_last(), step.path.split_last())
        else {
            return Err(Refusal::Misplaced);
        };
        if rest != parent || open.checked_add(1) != Some(*next) {
            return Err(Refusal::Misplaced);
        }
        Ok(Place {
            scope: Some(index),
            context: scope.context,
        })
    }

    /// Where the run stood when a stop or a control loss came (`step` of `stop` and of
    /// `control_lost`): a line's place, or the node that was about to open a step or a call not
    /// entered yet (a breakpoint before a group call), which stands in its nearest open scope.
    fn position(&self, step: &StepRef) -> Result<Place, Refusal> {
        self.place(step)
            .or_else(|_| self.planned_owner(step).map(|(_, place)| place))
    }

    /// Locate an unentered descendant. Only a group call can cross input files.
    fn planned_owner(&self, planned: &StepRef) -> Result<(&StepRef, Place), Refusal> {
        let (owner, context, scope, group) = if let Some((index, scope)) = self
            .inner
            .iter()
            .enumerate()
            .rev()
            .find(|(_, scope)| planned.path.starts_with(&scope.step.path))
        {
            (
                &scope.step,
                scope.context,
                Some(index),
                scope.kind == ScopeKind::Call,
            )
        } else {
            match &self.outer {
                Outer::Test(test) => (&test.step, Context::Body, None, false),
                Outer::File(file) => (&file.step, file.part, None, false),
            }
        };
        let suffix = planned
            .path
            .strip_prefix(owner.path.as_slice())
            .ok_or(Refusal::Misplaced)?;
        let (context, suffix) = match suffix {
            [ScopeSeg::Setup, remaining @ ..]
                if scope.is_none() && matches!(self.outer, Outer::Test(_)) =>
            {
                (Context::Setup, remaining)
            }
            _ => (context, suffix),
        };
        if suffix.is_empty()
            || !suffix
                .iter()
                .all(|s| matches!(s, ScopeSeg::Step(_) | ScopeSeg::Call(_)))
            || (owner.input != planned.input
                && !group
                && !suffix.iter().any(|s| matches!(s, ScopeSeg::Call(_))))
        {
            return Err(Refusal::Misplaced);
        }
        Ok((owner, Place { scope, context }))
    }

    fn verdict_place(&self, verdict: &crate::VerdictEvent) -> Result<Place, Refusal> {
        use hbs_schema::NotEvaluatedReason::{EarlierError, EarlierFailure};
        let bare = bare(verdict);
        // A line an `operator` without an answer cut (record version 4, FX-ASK1): after that
        // `operator` line of this scope, holding nothing, no line blocked it, and no line of a
        // teardown (an `operator` there cuts nothing).
        if let Verdict::NotEvaluated(
            reason @ (NotEvaluatedReason::NoOperator | NotEvaluatedReason::OperatorTimeout),
        ) = verdict.verdict
        {
            if !self.unanswered.contains(&reason) || verdict.unrun.is_some() || !bare {
                return Err(Refusal::Misplaced);
            }
            let place = match self.place(&verdict.step) {
                Ok(place) => place,
                Err(_) => self.planned_owner(&verdict.step)?.1,
            };
            if place.context == Context::Teardown {
                return Err(Refusal::Misplaced);
            }
            return Ok(place);
        }
        // A line an end of the run cut (`not_evaluated(<end>)`): a person's stop (record version
        // 2, FR judgment D-1) or another end (record version 3, FX-ENG5). It comes after the line
        // of that end that cut this scope's setup or body (the stop, the `run_end`, the
        // `control_lost`; from FX-PORT the `fault` `port_lost`, which has no step and cuts the
        // open scope), it holds nothing, no line blocked it, and it is no line of a teardown (a
        // first stop cuts no cleanup, an end that skips a cleanup is its failure, and a port lost
        // in a cleanup cuts no line of it).
        if let Verdict::NotEvaluated(reason) = verdict.verdict
            && let Some(end) = NotRunReason::of_cut_line(reason)
        {
            if !self.cut.contains(&end) || verdict.unrun.is_some() || !bare {
                return Err(Refusal::Misplaced);
            }
            let place = match self.place(&verdict.step) {
                Ok(place) => place,
                Err(_) => self.planned_owner(&verdict.step)?.1,
            };
            if place.context == Context::Teardown {
                return Err(Refusal::Misplaced);
            }
            return Ok(place);
        }
        if verdict.unrun.is_none()
            && let Ok(place) = self.place(&verdict.step)
        {
            return Ok(place);
        }
        if !matches!(
            verdict.verdict,
            Verdict::NotEvaluated(EarlierError | EarlierFailure)
        ) || !bare
        {
            return Err(Refusal::Misplaced);
        }
        if let Some(unrun) = &verdict.unrun {
            let (owner, place) = self.planned_owner(&unrun.planned_step)?;
            let cause = &unrun.blocked_by;
            let setup = match &self.outer {
                Outer::Test(test) => {
                    test.setup_failed
                        && cause
                            .path
                            .strip_prefix(test.step.path.as_slice())
                            .is_some_and(|rest| matches!(rest, [ScopeSeg::Setup, ..]))
                }
                Outer::File(file) => {
                    file.result.setup_failed
                        && file.part == Context::Setup
                        && cause.path.starts_with(&file.step.path)
                }
            };
            if owner != &verdict.step
                || verdict.verdict != Verdict::NotEvaluated(EarlierError)
                || !setup
            {
                return Err(Refusal::Misplaced);
            }
            return Ok(place);
        }
        let (_, place) = self.planned_owner(&verdict.step)?;
        // Rule 8 widened to an end of the run (a person's stop, FX-STOP; any end, FX-ENG5): the
        // end cut a setup or a body, and what it left unentered stands under its nearest open
        // scope with its planned path.
        if !self.cut.is_empty() && place.context != Context::Teardown {
            return Ok(place);
        }
        let Outer::Test(test) = &self.outer else {
            return Err(Refusal::Misplaced);
        };
        let failed = |w: &Weighing| matches!(w.verdict(), Verdict::Fail | Verdict::Error);
        if place.context != Context::Body
            || test.setup_failed
            || !(failed(&test.weighing) || self.inner.iter().any(|scope| failed(&scope.weighing)))
        {
            return Err(Refusal::Misplaced);
        }
        Ok(place)
    }

    /// Opens a step, a call or an iteration inside the innermost open scope: its path is that
    /// scope's path followed by its own segment (`step:<k>`, `call:<line>`, `iter:<i>`), and
    /// after a test's path also by `setup` or `teardown` first. It is one level deeper.
    fn enter(&mut self, enter: &Enter) -> Result<(), Refusal> {
        let (path, input, context, in_test) = match self.inner.last() {
            Some(parent) => (
                parent.step.path.as_slice(),
                (parent.kind != ScopeKind::Call).then_some(&parent.step.input),
                parent.context,
                false,
            ),
            None => match &self.outer {
                Outer::Test(test) => (
                    test.step.path.as_slice(),
                    Some(&test.step.input),
                    Context::Body,
                    true,
                ),
                Outer::File(file) => (
                    file.step.path.as_slice(),
                    Some(&file.step.input),
                    file.part,
                    false,
                ),
            },
        };
        let (context, segment) = match enter.step.path.strip_prefix(path) {
            Some([segment]) => (context, segment),
            Some([ScopeSeg::Setup, segment]) if in_test => (Context::Setup, segment),
            Some([ScopeSeg::Teardown, segment]) if in_test => (Context::Teardown, segment),
            _ => return Err(Refusal::Misplaced),
        };
        let fits = match enter.scope {
            ScopeKind::Step => matches!(segment, ScopeSeg::Step(_)),
            ScopeKind::Call => matches!(segment, ScopeSeg::Call(_)),
            ScopeKind::Iteration => matches!(segment, ScopeSeg::Iter(_)),
            ScopeKind::Test
            | ScopeKind::FileSetup
            | ScopeKind::FileTeardown
            | ScopeKind::SuiteSetup
            | ScopeKind::SuiteTeardown => false,
        };
        if !fits || input.is_some_and(|input| *input != enter.step.input) {
            return Err(Refusal::Misplaced);
        }
        // The test or the file scope is one level, each open scope in it one more.
        if self.inner.len() + 2 > MAX_SCOPE_DEPTH {
            return Err(Refusal::TooDeep);
        }
        self.inner.push(OpenScope::new(enter, context));
        Ok(())
    }

    /// Leaves a step, call or iteration that `given` (from its leaving) may still decide: its
    /// result joins its parent, and its candidates reach the parent (design 6.7). A scope of a
    /// test's setup or teardown gives the test nothing through its verdict: its lines already
    /// set the test's flags. A file root retains the child and its weighing.
    fn close_scope(&mut self, mut scope: OpenScope, at: u64, given: Option<Verdict>) {
        if let Some(verdict) = given {
            scope.weighing.give(at, verdict);
        }
        let (weighing, context) = (scope.weighing, scope.context);
        let result = scope.result();
        match self.inner.last_mut() {
            Some(parent) => {
                parent.weighing.take_in(&weighing);
                parent.children.push(result);
            }
            None => match &mut self.outer {
                Outer::Test(test) => {
                    if context == Context::Body {
                        test.weighing.take_in(&weighing);
                    }
                    test.scopes.push(result);
                }
                Outer::File(file) => {
                    file.root.weighing.take_in(&weighing);
                    file.root.children.push(result);
                }
            },
        }
    }

    /// The scope that holds a placed line.
    fn scope_at(&mut self, place: Place) -> Option<&mut OpenScope> {
        place.scope.and_then(|index| self.inner.get_mut(index))
    }

    /// An action or a read that is no release by the engine. One that did not end `done` is
    /// an error of its scope, and of the test in the body, a failed setup in the setup and a
    /// failed cleanup in the teardown.
    fn exchange(&mut self, at: u64, place: Place, done: bool) {
        if done {
            return;
        }
        if let Some(scope) = self.scope_at(place) {
            scope.weighing.give(at, Verdict::Error);
        }
        match &mut self.outer {
            Outer::Test(test) => test.given(at, place, Verdict::Error),
            Outer::File(file) => {
                if place.scope.is_none() {
                    file.root.weighing.give(at, Verdict::Error);
                }
                file.went_wrong();
            }
        }
    }

    /// A control loss is not a fabricated assertion or an additional check. Its explicit
    /// position aborts a body, fails a setup, or marks cleanup without rewriting the body.
    fn interrupted(&mut self, at: u64, place: Place) {
        let verdict = if place.context == Context::Body {
            Verdict::Aborted
        } else {
            Verdict::Error
        };
        if let Some(scope) = self.scope_at(place) {
            scope.weighing.give(at, verdict);
        }
        match &mut self.outer {
            Outer::Test(test) => test.given(at, place, verdict),
            Outer::File(file) => {
                if place.scope.is_none() {
                    file.root.weighing.give(at, verdict);
                }
                file.went_wrong();
            }
        }
    }

    /// A verdict line. It is a line of its scope and of the test. In the body it is a check
    /// when it carries a weight; in a setup or a teardown it is no check, and one that is not
    /// `pass` fails the setup or the cleanup. A not-evaluated line of a setup an end of the run
    /// cut (a person's stop, any end from record version 3) is what the end left unrun: it fails
    /// no setup. An `ask` of a test's setup without an answer fails no setup either: it cut that
    /// setup as an `operator` does ([`Open::unanswered`], record version 4, judgment C1).
    fn judged(
        &mut self,
        at: u64,
        place: Place,
        event: &crate::VerdictEvent,
        answer: Option<OperatorAnswer>,
    ) {
        let verdict = event.verdict;
        let unanswered = answer
            .and_then(OperatorAnswer::cut)
            .filter(|_| place.context == Context::Setup && matches!(self.outer, Outer::Test(_)));
        let cut = (!self.cut.is_empty() || !self.unanswered.is_empty())
            && place.context == Context::Setup
            && matches!(verdict, Verdict::NotEvaluated(_));
        let line = LineResult {
            blocked_by: event.unrun.as_ref().map(|unrun| unrun.blocked_by.clone()),
            step: event
                .unrun
                .as_ref()
                .map_or(&event.step, |unrun| &unrun.planned_step)
                .clone(),
            verdict,
            evidence: LineEvidence::of(event, answer),
            notes: event.notes.clone(),
        };
        if let Some(reason) = unanswered {
            if let Some(scope) = self.scope_at(place) {
                scope.lines.push(line.clone());
            }
            if let Outer::Test(test) = &mut self.outer {
                test.lines.push(line);
            }
            self.unanswered(at, place, reason);
            return;
        }
        if let Some(scope) = self.scope_at(place) {
            scope.lines.push(line.clone());
            scope.weighing.give(at, verdict);
        }
        match &mut self.outer {
            Outer::Test(test) => {
                test.lines.push(line);
                if place.context == Context::Body && verdict.weight().is_some() {
                    // No record that fits in memory reaches the end of the count; saturating
                    // keeps the fold free of a panic on any input.
                    test.checks = test.checks.saturating_add(1);
                }
                if place.context == Context::Body || (verdict != Verdict::Pass && !cut) {
                    test.given(at, place, verdict);
                }
            }
            Outer::File(file) => {
                if place.scope.is_none() {
                    file.root.lines.push(line);
                    file.root.weighing.give(at, verdict);
                }
                if verdict != Verdict::Pass && !cut {
                    file.went_wrong();
                }
            }
        }
    }

    /// A person's stop cut a setup or a body (record version 2): the scope it stands in and the
    /// test, or the file's root, are aborted, and the test keeps the stop's kind as its reason.
    /// No check is counted and no failed setup is set: nothing failed.
    fn stopped(&mut self, at: u64, place: Place, kind: StopKind) {
        self.cut_by(NotRunReason::Stopped);
        self.aborted(at, place, NotRunReason::Stopped);
        if let Outer::Test(test) = &mut self.outer {
            test.stopped = Some(kind);
        }
    }

    /// An end of the run cut a setup or a body (a person's stop, or a `run_end` line, FX-END):
    /// the scope it stands in and the test, or the file's root, are aborted, and the test keeps
    /// the first end that cut it as its reason. No check is counted and no failed setup is set.
    fn aborted(&mut self, at: u64, place: Place, end: NotRunReason) {
        if let Some(scope) = self.scope_at(place) {
            scope.weighing.give(at, Verdict::Aborted);
        }
        match &mut self.outer {
            Outer::Test(test) => {
                test.weighing.give(at, Verdict::Aborted);
                test.cut_by.get_or_insert(end);
            }
            Outer::File(file) => {
                if place.scope.is_none() {
                    file.root.weighing.give(at, Verdict::Aborted);
                }
            }
        }
    }

    /// A person line without an answer that cut its part (record version 4, FX-ASK1): an
    /// `operator` line, or the verdict line of an `ask` of a test's setup (judgment C1), with the
    /// reason of its cut. In a setup or a body it is 판정 불가 for its scope and the test, without
    /// a failed setup (nothing failed), and the lines it cut stand after it, not evaluated for it.
    /// In a file setup it is 판정 불가 for the root and a failed file setup: the file's tests do
    /// not run. In a teardown it is a failed cleanup and cuts nothing.
    fn unanswered(&mut self, at: u64, place: Place, reason: NotEvaluatedReason) {
        let verdict = Verdict::Inconclusive(match reason {
            NotEvaluatedReason::OperatorTimeout => InconclusiveReason::OperatorTimeout,
            _ => InconclusiveReason::NoOperator,
        });
        if let Some(scope) = self.scope_at(place) {
            scope.weighing.give(at, verdict);
        }
        match &mut self.outer {
            Outer::Test(test) => match place.context {
                Context::Body | Context::Teardown => test.given(at, place, verdict),
                Context::Setup => test.weighing.give(at, verdict),
            },
            Outer::File(file) => {
                if place.scope.is_none() {
                    file.root.weighing.give(at, verdict);
                }
                file.went_wrong();
            }
        }
        if place.context != Context::Teardown && !self.unanswered.contains(&reason) {
            self.unanswered.push(reason);
        }
    }

    /// The line of `end` cut this scope's setup or body: the judging lines it cut stand after it,
    /// not evaluated for it (FX-ENG5). Each end once.
    fn cut_by(&mut self, end: NotRunReason) {
        if !self.cut.contains(&end) {
            self.cut.push(end);
        }
    }

    /// A second stop in a teardown skips the rest of that cleanup: a failed cleanup.
    fn cleanup_cut(&mut self) {
        match &mut self.outer {
            Outer::Test(test) => test.cleanup_failed = true,
            Outer::File(file) => file.result.cleanup_failed = true,
        }
    }

    /// A release by the engine (section 6.5 rule 5): it belongs to the open test or file
    /// scope, whatever is open in it. It changes neither the verdict nor the exit code; one
    /// that did not end `done` is a failed cleanup.
    fn released(&mut self, done: bool) {
        match &mut self.outer {
            Outer::Test(test) => {
                test.engine_released = true;
                test.cleanup_failed |= !done;
            }
            Outer::File(file) => {
                file.result.engine_released = true;
                file.result.cleanup_failed |= !done;
            }
        }
    }
}

/// A test that was entered and not yet left.
#[derive(Clone, Debug)]
struct OpenTest {
    step: StepRef,
    title: String,
    weighing: Weighing,
    checks: u32,
    setup_failed: bool,
    cleanup_failed: bool,
    lines: Vec<LineResult>,
    scopes: Vec<ScopeResult>,
    engine_released: bool,
    file_setup_failed: bool,
    suite_setup_failed: bool,
    stopped: Option<StopKind>,
    cut_by: Option<NotRunReason>,
    operator_cut: Option<PersonCut>,
    slot_overruns: Vec<(StepRef, Overrun)>,
    session_ends: Vec<SessionEndWarning>,
    artifacts: Vec<ArtifactEvent>,
}

impl OpenTest {
    fn new(enter: &Enter, title: &str) -> OpenTest {
        OpenTest {
            step: enter.step.clone(),
            title: title.to_owned(),
            weighing: Weighing::default(),
            checks: 0,
            setup_failed: false,
            cleanup_failed: false,
            lines: Vec::new(),
            scopes: Vec::new(),
            engine_released: false,
            file_setup_failed: false,
            suite_setup_failed: false,
            stopped: None,
            cut_by: None,
            operator_cut: None,
            slot_overruns: Vec::new(),
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        }
    }

    /// What a line of the test gives it, by its context (section 6.3 rules 2 and 3): in the
    /// body `verdict` is a candidate (one of a step, call or iteration reaches the test through
    /// that scope when it is left); in the setup the line failed it, so the test is an error;
    /// in the teardown the line failed the cleanup.
    fn given(&mut self, at: u64, place: Place, verdict: Verdict) {
        match place.context {
            Context::Setup => {
                // 준비 실패: the test is an error.
                self.setup_failed = true;
                self.weighing.give(at, Verdict::Error);
            }
            Context::Body => {
                if place.scope.is_none() {
                    self.weighing.give(at, verdict);
                }
            }
            Context::Teardown => self.cleanup_failed = true,
        }
    }

    fn close(self) -> TestResult {
        TestResult {
            step: self.step,
            title: self.title,
            verdict: self.weighing.verdict(),
            checks: self.checks,
            setup_failed: self.setup_failed,
            cleanup_failed: self.cleanup_failed,
            lines: self.lines,
            scopes: self.scopes,
            engine_released: self.engine_released,
            file_setup_failed: self.file_setup_failed,
            suite_setup_failed: self.suite_setup_failed,
            stopped: self.stopped,
            cut_by: self.cut_by,
            operator_cut: self.operator_cut,
            slot_overruns: self.slot_overruns,
            session_ends: self.session_ends,
            artifacts: self.artifacts,
        }
    }
}

/// A file's setup or teardown that was entered and not yet left, or a run suite's (record
/// version 5).
#[derive(Clone, Debug)]
struct OpenFile {
    step: StepRef,
    kind: ScopeKind,
    /// [`Context::Setup`] for the file's setup, [`Context::Teardown`] for its teardown.
    part: Context,
    result: FileResult,
    root: OpenScope,
}

impl OpenFile {
    fn new(enter: &Enter) -> OpenFile {
        let part = if matches!(enter.scope, ScopeKind::FileSetup | ScopeKind::SuiteSetup) {
            Context::Setup
        } else {
            Context::Teardown
        };
        OpenFile {
            root: OpenScope::new(enter, part),
            step: enter.step.clone(),
            kind: enter.scope,
            part,
            result: FileResult {
                setup: None,
                teardown: None,
                input: enter.step.input.clone(),
                setup_failed: false,
                cleanup_failed: false,
                engine_released: false,
                slot_overruns: Vec::new(),
                session_ends: Vec::new(),
                artifacts: Vec::new(),
            },
        }
    }

    fn close(mut self) -> FileResult {
        let scope = Some(Box::new(self.root.result()));
        if self.part == Context::Setup {
            self.result.setup = scope;
        } else {
            self.result.teardown = scope;
        }
        self.result
    }

    /// An exchange that did not end `done` or a verdict line that is not `pass`: the file's
    /// setup failed (파일 준비 실패), or its cleanup did (6.3 rule 3, for the file).
    fn went_wrong(&mut self) {
        match self.part {
            Context::Setup => self.result.setup_failed = true,
            // A file scope is its setup or its teardown, never a body.
            Context::Body | Context::Teardown => self.result.cleanup_failed = true,
        }
    }
}

/// A step, call or iteration that was entered and not yet left.
#[derive(Clone, Debug)]
struct OpenScope {
    step: StepRef,
    kind: ScopeKind,
    title: Option<String>,
    iter: Option<IterInfo>,
    /// Where in its test it stands (for a file scope, that scope's part).
    context: Context,
    weighing: Weighing,
    children: Vec<ScopeResult>,
    lines: Vec<LineResult>,
}

impl OpenScope {
    fn new(enter: &Enter, context: Context) -> OpenScope {
        OpenScope {
            step: enter.step.clone(),
            kind: enter.scope,
            title: enter.title.clone(),
            iter: enter.iter.clone(),
            context,
            weighing: Weighing::default(),
            children: Vec::new(),
            lines: Vec::new(),
        }
    }

    /// A line in this file may stand in this scope: the file of its `enter`, or any file in a
    /// call (the group's file).
    fn holds_lines_of(&self, input: &Digest) -> bool {
        self.kind == ScopeKind::Call || *input == self.step.input
    }

    fn result(self) -> ScopeResult {
        ScopeResult {
            verdict: self.weighing.verdict(),
            step: self.step,
            scope: self.kind,
            title: self.title,
            iter: self.iter,
            children: self.children,
            lines: self.lines,
        }
    }
}

/// The exit code of a folded record: the first rule that matches.
///
/// 1. [`ExitCode::Unconfirmed`] for an incomplete record or an unconfirmed bench/rehearsal end of
///    a channel or (record version 7) of a session.
/// 2. [`ExitCode::Errored`] for an unconfirmed simulated end, lost control, a person's stop
///    (record version 2), a selected test the run's end left unrun, the run's end without a line
///    of its own (`run_end`, record version 3), refusal, fault, or test whose verdict is `Error`
///    or `Aborted`.
/// 3. [`ExitCode::Failed`] when a test's verdict is `Fail` or `Inconclusive`.
/// 4. [`ExitCode::NothingRan`] when no test ran: none was entered, or every test's verdict is
///    `Skipped` (a skipped test did not run, section 6.5 rule 6).
/// 5. [`ExitCode::Clean`] otherwise. A test whose verdict is `NoVerdict` does not change the
///    code; nothing calls it passed.
pub fn exit_code(result: &RunResult) -> ExitCode {
    let any_verdict =
        |wanted: fn(&Verdict) -> bool| result.tests.iter().any(|test| wanted(&test.verdict));
    if !result.complete {
        return ExitCode::Unconfirmed;
    }
    let ends = result.end_states.iter().map(|end| end.state);
    let session_ends = result.session_ends.iter().map(|row| row.end);
    if ends
        .chain(session_ends)
        .any(|end| end != EndState::Confirmed)
    {
        return if result.source == Source::Bench || result.rehearsal {
            ExitCode::Unconfirmed
        } else {
            ExitCode::Errored
        };
    }
    // A selected test the run's end left unrun, or an end said by its `run_end` line (FX-END):
    // the run was cut (중단, design 7), whatever cut it, and whether or not a test was left.
    // A run suite's stop (record version 5, ADR 0058) is no end of the run: the tests it left
    // unrun give no 2.
    let errored = result.control_lost
        || !result.stops.is_empty()
        || result
            .not_run
            .iter()
            .any(|test| test.reason != NotRunReason::SuiteStopped)
        || !result.ends.is_empty()
        || result.arm_refusal.is_some()
        || result.refused
        || !result.faults.is_empty()
        || any_verdict(|verdict| matches!(verdict, Verdict::Error | Verdict::Aborted));
    if errored {
        return ExitCode::Errored;
    }
    if any_verdict(|verdict| matches!(verdict, Verdict::Fail | Verdict::Inconclusive(_))) {
        return ExitCode::Failed;
    }
    if !any_verdict(|verdict| !matches!(verdict, Verdict::Skipped(_))) {
        return ExitCode::NothingRan;
    }
    ExitCode::Clean
}
