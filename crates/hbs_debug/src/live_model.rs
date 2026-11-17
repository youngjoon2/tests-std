use std::collections::BTreeSet;

use hbs_plan::SlotKey;

use crate::{Location, Number, Source};

/// P1/HC-231..235 are proposals, not verified hilbench behavior.
pub const LIVE_CONTRACT_NOTICE: &str = "연동 미검증 (P1; HC-231~HC-235)";

/// ST-3: retain 1024 recent observations for inspection without growing with job duration.
/// This bounds event count, not the byte length of a single caller-supplied raw event.
pub const LIVE_EVENT_LIMIT: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObservedSlot {
    pub tc: Number,
    pub sequence: Number,
}

impl ObservedSlot {
    pub(crate) fn key(&self) -> Option<SlotKey> {
        Some(SlotKey {
            tc: self.tc.to_u64()?,
            sequence: self.sequence.to_u64()?,
        })
    }
}

impl From<SlotKey> for ObservedSlot {
    fn from(key: SlotKey) -> Self {
        Self {
            tc: Number::new(key.tc),
            sequence: Number::new(key.sequence),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveState {
    Running,
    Paused,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PauseReason {
    Entry,
    Breakpoint,
    Step,
    PauseRequest,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingStop {
    None,
    Slot,
    Tc,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedBreakpoint {
    pub slot: ObservedSlot,
    /// False means hilbench did not find this slot in its execution script (HC-232).
    pub verified: bool,
}

/// Caller translates the IO client's already validated values. No JSON parser lives here.
/// Optional/unknown fields remain absent/unknown, including on terminal jobs (HC-234).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveSnapshot {
    pub schema: Option<Number>,
    pub state: Option<LiveState>,
    pub pause_seq: Number,
    pub reason: Option<PauseReason>,
    pub next_slot: Option<ObservedSlot>,
    pub paused_ms: Option<Number>,
    pub max_pause_ms: Option<Number>,
    pub pending_stop: Option<PendingStop>,
    pub breakpoints: Option<Vec<VerifiedBreakpoint>>,
    pub last_event_seq: Option<Number>,
    pub raw: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    SlotStarted,
    SlotFinished,
    CommandStarted,
    CommandFinished,
    EvidenceCaptured,
    ResourceStarted,
    ResourceStopped,
    Paused,
    Resumed,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventField {
    pub name: String,
    pub raw: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveEvent {
    pub seq: Number,
    pub t_ms: Number,
    pub kind: EventKind,
    /// Caller supplies this only when both received slot fields are valid number tokens.
    /// Missing/unreadable slot fields stay in fields/raw; they never become a guessed slot.
    pub slot: Option<ObservedSlot>,
    pub fields: Vec<EventField>,
    /// Uninterpreted P4 data; never treated as a CSV row number or RowId.
    pub source_line: Option<String>,
    pub raw: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalObservation {
    pub status: String,
    pub raw: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivePhase {
    Paused,
    Running,
}

/// The referenced observations identify the exact source values, even after log eviction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveEvidence<'a> {
    AwaitingSnapshot,
    Snapshot(&'a LiveSnapshot),
    SlotStarted {
        snapshot: &'a LiveSnapshot,
        event: &'a LiveEvent,
    },
    SlotFinished {
        snapshot: &'a LiveSnapshot,
        started: &'a LiveEvent,
        finished: &'a LiveEvent,
    },
    UnlocatedEvent {
        snapshot: &'a LiveSnapshot,
        event: &'a LiveEvent,
    },
    Terminal(&'a TerminalObservation),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LivePosition<'a> {
    pub source: Source,
    pub job_id: &'a str,
    pub location: Location,
    pub evidence: LiveEvidence<'a>,
    pub contract_notice: &'static str,
}

/// Stable numeric order (TC, Sequence), deduplicated. Unresolved keys are retained.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotBreakpoints(BTreeSet<SlotKey>);

impl SlotBreakpoints {
    pub fn new(keys: impl IntoIterator<Item = SlotKey>) -> Self {
        Self(keys.into_iter().collect())
    }

    pub fn keys(&self) -> impl Iterator<Item = SlotKey> + '_ {
        self.0.iter().copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveBreakpointReason {
    SlotBoundaryOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveBreakpointTarget {
    SlotBoundary(SlotKey),
    /// 실행 복사본에 없는 슬롯. It is still sent to hilbench.
    AbsentFromExecutionCopy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveBreakpointResolution {
    pub source: Source,
    pub slot: SlotKey,
    pub target: LiveBreakpointTarget,
    pub reason: LiveBreakpointReason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakpointDifference {
    pub missing: Vec<SlotKey>,
    pub unexpected: Vec<ObservedSlot>,
    pub duplicates: Vec<ObservedSlot>,
}

impl BreakpointDifference {
    pub fn matches(&self) -> bool {
        self.missing.is_empty() && self.unexpected.is_empty() && self.duplicates.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepUnit {
    Slot,
    Tc,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    Continue { pause_seq: Number },
    Step { pause_seq: Number, unit: StepUnit },
    Pause,
    SetBreakpoints(SlotBreakpoints),
}

/// Local correlation identity, not a hilbench argument. It never authorizes retransmission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestId(pub(crate) u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlRequest {
    pub id: RequestId,
    pub job_id: String,
    pub control: Control,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RejectionKind {
    StalePause,
    NotPaused,
    NotEnabled,
    UnsupportedMode,
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlRejection {
    pub kind: RejectionKind,
    pub code: String,
    pub message: String,
    pub raw: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlOutcome {
    Accepted { raw: String },
    Rejected(ControlRejection),
    Unknown { raw: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlRecord {
    pub request: ControlRequest,
    pub outcome: Option<ControlOutcome>,
    /// A subsequent snapshot proved progress or supplied the state requested for recovery.
    pub observed_after_request: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveUnavailable<'a> {
    SlotBoundaryOnly,
    CancelThroughModel,
    AwaitingSnapshot,
    StateAbsent,
    UnknownState(&'a str),
    Terminal,
    NotPaused,
    NotRunning,
    PendingStop(&'a PendingStop),
    PendingStopAbsent,
    ControlPending(&'a ControlRequest),
    /// 결과 불명: 상태 조회로 확인. Never retry this request.
    OutcomeUnknown(&'a ControlRecord),
    StalePause(&'a ControlRecord),
    PauseAlreadyUsed(&'a Number),
    PauseRequested(&'a ControlRequest),
    RequestIdsExhausted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveError {
    EmptyJobId,
    InvalidPlan(crate::InvalidPlan),
    WrongJob { expected: String, received: String },
    AlreadyTerminal,
    PauseSequenceRegressed { previous: Number, received: Number },
    EventSequence { expected: Number, received: Number },
    EventCountOverflow,
    UnmatchedControlResult(RequestId),
    DuplicateControlResult(RequestId),
}

impl std::fmt::Display for LiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "live observation rejected: {self:?}")
    }
}

impl std::error::Error for LiveError {}
