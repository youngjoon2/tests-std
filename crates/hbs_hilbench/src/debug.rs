//! P1 proposal only: one-shot mock debug requests and unverified observations.
use crate::*;
use std::{path::PathBuf, sync::Arc};

/// Exact nonnegative JSON integer, without a machine-integer upper bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugNumber(pub(crate) String);
impl DebugNumber {
    pub fn new(value: u64) -> Self {
        Self(value.to_string())
    }
    pub fn from_token(value: &str) -> Result<Self, ErrorKind> {
        wire::debug_number(value)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugBreakpoint {
    pub tc: DebugNumber,
    pub sequence: DebugNumber,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugOptions {
    pub pause_on_entry: bool,
    pub breakpoints: Vec<DebugBreakpoint>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebugFeature {
    Start,
    Continue,
    Step,
    Pause,
    SetBreakpoints,
    Events,
}
impl DebugFeature {
    pub fn contracts(self) -> &'static [Contract] {
        wire::debug_contracts()
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugCapability {
    pub pause_points: Vec<String>,
    pub modes: Vec<String>,
    pub max_pause_ms: Option<DebugNumber>,
}
#[derive(Clone, Debug)]
pub enum DebugUnavailableReason {
    CapabilityAbsent,
    UnknownSchema(RawJson),
    SlotStartAbsent,
    MockAbsent,
    Shape(ErrorKind),
    Tool {
        feature: DebugFeature,
        reason: Box<UnavailableReason>,
    },
    Request(Box<UnavailableReason>),
}
#[derive(Clone, Debug)]
pub struct DebugAvailability {
    pub raw: Option<RawJson>,
    pub result: Result<DebugCapability, DebugUnavailableReason>,
    pub contracts: &'static [Contract],
}
impl DebugAvailability {
    /// The caller must supply capabilities and the list from the same target.
    pub fn assess(capabilities: &Capabilities, tools: &hbs_rpc::mcp::ToolList) -> Self {
        wire::debug_availability(capabilities, Some(tools))
    }
}
#[derive(Clone, Debug)]
pub struct DebugUnavailable {
    pub reason: Box<DebugUnavailableReason>,
    pub capability: Option<RawJson>,
    pub workspace: PathBuf,
    pub tool_list: Option<Arc<hbs_rpc::mcp::ToolList>>,
    pub contracts: &'static [Contract],
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugState {
    Running,
    Paused,
    Other(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugReason {
    Entry,
    Breakpoint,
    Step,
    PauseRequest,
    Other(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugStop {
    None,
    Slot,
    Tc,
    Other(String),
}
/// Received integer tokens; HC-234 does not constrain these to nonnegative.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugSlot {
    pub tc: String,
    pub sequence: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedBreakpoint {
    pub slot: DebugSlot,
    pub verified: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugSnapshot {
    pub schema: Option<String>,
    pub state: Option<DebugState>,
    pub pause_seq: DebugNumber,
    pub reason: Option<DebugReason>,
    pub next_slot: Option<DebugSlot>,
    pub paused_ms: Option<DebugNumber>,
    pub max_pause_ms: Option<DebugNumber>,
    pub pending_stop: Option<DebugStop>,
    pub breakpoints: Option<Vec<VerifiedBreakpoint>>,
    pub last_event_seq: Option<DebugNumber>,
    pub raw: RawJson,
}
impl StartedJob {
    /// Already validated by StartOutcome::decode. Publicly constructed data is
    /// checked too, rather than silently converting invalid data to absence.
    pub fn debug(&self) -> Result<Option<DebugSnapshot>, ErrorKind> {
        wire::debug_from_data(&self.data, &self.status)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebugStep {
    Slot,
    Tc,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugControl {
    Continue {
        pause_seq: DebugNumber,
    },
    Step {
        pause_seq: DebugNumber,
        unit: DebugStep,
    },
    Pause,
    SetBreakpoints(Vec<DebugBreakpoint>),
}
impl DebugControl {
    pub fn feature(&self) -> DebugFeature {
        match self {
            Self::Continue { .. } => DebugFeature::Continue,
            Self::Step { .. } => DebugFeature::Step,
            Self::Pause => DebugFeature::Pause,
            Self::SetBreakpoints(_) => DebugFeature::SetBreakpoints,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebugRejectionKind {
    StalePause,
    NotPaused,
    NotEnabled,
    UnsupportedMode,
    Other,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugRejection {
    pub kind: DebugRejectionKind,
    pub code: String,
    pub message: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugAccepted {
    pub status: JobStatus,
    pub debug: DebugSnapshot,
    pub data: RawJson,
}
#[derive(Clone, Debug)]
pub enum DebugControlOutcome {
    Accepted(Box<DebugAccepted>),
    Rejected(DebugRejection),
    Unknown(JobFailure),
}
impl DebugControlOutcome {
    pub fn decode(message: &hbs_rpc::Message, id: &JobId) -> Self {
        wire::debug_control_decode(message, id)
    }
    pub fn contracts(&self) -> &'static [Contract] {
        wire::debug_contracts()
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugEventsRequest {
    pub after_seq: DebugNumber,
    pub limit: Option<DebugNumber>,
    pub wait_ms: Option<DebugNumber>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugEventKind {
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
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugEvent {
    pub seq: DebugNumber,
    pub t_ms: DebugNumber,
    pub kind: DebugEventKind,
    /// Optional P1 kind-specific values. Types not specified by HC-235 stay raw.
    pub fields: std::collections::BTreeMap<String, RawJson>,
    pub source_line: Option<RawJson>,
    pub raw: RawJson,
}
impl DebugEvent {
    /// Studio's HC-235 interpretation, not a confirmed hilbench value type.
    /// Absence precedes invalid values; invalid TC precedes invalid Sequence.
    /// Leaves all received fields and source bytes untouched.
    pub fn slot(&self) -> Result<DebugEventSlot, DebugEventSlotUnavailable> {
        wire::debug_event_slot(self)
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugEventSlot {
    pub tc: DebugNumber,
    pub sequence: DebugNumber,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebugSlotComponent {
    Tc,
    Sequence,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugEventSlotUnavailable {
    BothAbsent,
    Missing(DebugSlotComponent),
    InvalidNumber {
        component: DebugSlotComponent,
        raw: RawJson,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugEvents {
    pub events: Vec<DebugEvent>,
    pub last_seq: DebugNumber,
    pub more: bool,
    pub data: RawJson,
}
#[derive(Clone, Debug)]
pub enum DebugEventsOutcome {
    Events(DebugEvents),
    Rejected(JobRejection),
    Failed(JobFailure),
}
impl DebugEventsOutcome {
    pub fn decode(message: &hbs_rpc::Message, after_seq: &DebugNumber) -> Self {
        wire::debug_events_decode(message, after_seq)
    }
    pub fn contracts(&self) -> &'static [Contract] {
        wire::debug_contracts()
    }
}
#[derive(Clone, Debug)]
pub struct DebugRecord {
    pub feature: DebugFeature,
    pub workspace: PathBuf,
    pub protocol_version: String,
    pub tool: RawJson,
    pub arguments: RawJson,
    pub availability: DebugAvailability,
}
#[derive(Clone, Debug)]
pub struct DebugStartRecord {
    pub call: DebugRecord,
    pub input: MockRun,
    pub options: DebugOptions,
    pub sent_script: String,
}

pub(crate) fn finish<R, O>(
    record: R,
    result: Result<hbs_rpc::Message, hbs_rpc::mcp::McpError>,
    decode: impl FnOnce(&hbs_rpc::Message) -> O,
    failure: impl FnOnce(JobFailure) -> O,
) -> JobResponse<R, O> {
    let mut response = job::finish(record, result, decode, failure);
    response.contracts = wire::debug_contracts();
    response
}
