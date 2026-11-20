//! The record lines: one struct per line kind, and the event that numbers them.
//!
//! The members, their order on the line and when an optional member is present are in the
//! description document (`docs/interfaces/hbs_record.md`, section 4). The field names of the
//! line live in `hbs_wire`; here every member is a typed field.

use hbs_schema::{
    ClockName, Detail, Digest, EffectClass, Layer, LimitNote, Name, Nanos, Origin, Quantity,
    Severity, Source, StepRef, TimeInterval, TimeSpan, TypeId, Value, Verdict,
};
use hbs_text::{ByteRange, Position};

use crate::spelling::spellings;

/// The version of the record format this crate reads and writes: the `record` member of the
/// header.
pub const RECORD_VERSION: u32 = 1;

/// The first line of a record. Members `tool.version`, `run`, `started_utc` and
/// `inputs[].path` change from run to run; a reference record holds `*` there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// [`RECORD_VERSION`] when the record was written by this version.
    pub record: u32,
    /// The protocol version of the device protocol (`hbs_wire::PROTOCOL`).
    pub protocol: u32,
    pub tool: Tool,
    /// The run id the host chose.
    pub run: String,
    /// When the run started, UTC, as the host wrote it.
    pub started_utc: String,
    /// What the run drove. Every line of the record carries it as its source.
    pub target: Source,
    /// The clock of every time of the record.
    pub clock: ClockName,
    /// What the run checked, in order (`test`, `plan`, `engine` for a simulated run).
    pub checked: Vec<String>,
    pub dut: DutRef,
    /// The digest of the simulation model. `None`: the run had no model ("DUT 모델 없음").
    pub sim_model: Option<Digest>,
    /// The registry digest.
    pub registry: Digest,
    /// The run input digest.
    pub input_digest: Digest,
    /// The input files: tests in command-line order, then the DUT profile, the simulation
    /// model and the type files.
    pub inputs: Vec<InputRef>,
    /// The roles of the plan, in plan order.
    pub roles: Vec<RoleRef>,
    /// Run flags. None exists in stage 1.
    pub flags: Vec<String>,
}

/// The program that wrote the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

/// The DUT profile of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutRef {
    pub name: Name,
    /// The digest of the profile file.
    pub input: Digest,
}

/// What an input file of the run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    Test,
    Dut,
    Sim,
    Type,
}

spellings!(InputKind {
    Test => "test",
    Dut => "dut",
    Sim => "sim",
    Type => "type",
});

/// One input file of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputRef {
    pub kind: InputKind,
    /// The path as the host was given it.
    pub path: String,
    /// The digest of the file's bytes.
    pub input: Digest,
}

/// One role of the run and what drove it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleRef {
    pub role: Name,
    pub type_id: TypeId,
    pub source: Source,
    /// The driver of a bench role. `None` in a simulated run.
    pub driver: Option<String>,
}

/// The stage that refused the run.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalStage {
    Preflight,
}

spellings!(RefusalStage {
    Preflight => "preflight",
});

/// The plan was not run: the diagnostics that refused it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub stage: RefusalStage,
    /// The refusing diagnostics (severity error or unresolved), in the plan's order.
    pub diagnostics: Vec<RefusedDiagnostic>,
}

/// One refusing diagnostic, without its message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedDiagnostic {
    /// The digest of the file that holds it.
    pub input: Digest,
    /// The position of the start of its range.
    pub position: Position,
    pub range: ByteRange,
    pub severity: Severity,
    pub layer: Layer,
    /// The fixed name of its kind.
    pub kind: String,
    /// The limit it names, for a diagnostic that carries one.
    pub exceeded: Option<LimitNote>,
}

/// A fault of the run, not of a test.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultKind {
    LaunchFailed,
    HandshakeFailed,
    OpenFailed,
    PortLost,
    SimNotExited,
}

spellings!(FaultKind {
    LaunchFailed => "launch_failed",
    HandshakeFailed => "handshake_failed",
    OpenFailed => "open_failed",
    PortLost => "port_lost",
    SimNotExited => "sim_not_exited",
});

/// A fault line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaultEvent {
    pub kind: FaultKind,
    pub detail: Option<Detail>,
    /// When it happened on the engine clock, when that clock was running.
    pub at: Option<Nanos>,
    /// Present exactly when `at` is.
    pub clock: Option<ClockName>,
}

/// How an exchange with the device side ended, as the host saw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineOutcome {
    /// The exchange ended as asked.
    Done,
    /// The device answered with a refusal.
    DeviceRejected,
    /// The adapter refused before the device was touched.
    AdapterRejected,
    /// The device answered that it failed.
    Failed,
    /// Nobody knows how it ended.
    Unknown,
    /// The request did not reach the device.
    NotSent,
}

spellings!(LineOutcome {
    Done => "done",
    DeviceRejected => "device_rejected",
    AdapterRejected => "adapter_rejected",
    Failed => "failed",
    Unknown => "unknown",
    NotSent => "not_sent",
});

/// One entry of a stored safe plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePlanLine {
    pub channel: String,
    /// The verb that reaches the safe state.
    pub target: Name,
    pub delay_ms: u64,
    pub grace_ms: u64,
}

/// The safe plan the host stored for a role, and how storing it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafePlanEvent {
    pub role: Name,
    pub revision: u64,
    pub plan: Vec<SafePlanLine>,
    /// `Done`, `AdapterRejected`, `NotSent` or `Unknown`.
    pub outcome: LineOutcome,
    pub detail: Option<Detail>,
}

/// The kind of scope a line enters or leaves.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind {
    Test,
}

spellings!(ScopeKind {
    Test => "test",
});

/// A test was entered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enter {
    /// The step of the `test` line.
    pub step: StepRef,
    pub scope: ScopeKind,
    pub title: String,
    pub at: Nanos,
    pub clock: ClockName,
}

/// Why the body of a test ended. It is not a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    RanToEnd,
    StoppedOnFail,
    StoppedOnError,
    PortLost,
}

spellings!(Flow {
    RanToEnd => "ran_to_end",
    StoppedOnFail => "stopped_on_fail",
    StoppedOnError => "stopped_on_error",
    PortLost => "port_lost",
});

/// A test was left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leave {
    /// The step of the `test` line, as in [`Enter`].
    pub step: StepRef,
    pub scope: ScopeKind,
    pub flow: Flow,
    pub at: Nanos,
    pub clock: ClockName,
}

/// Why the precondition of a verb could not be verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreconditionCause {
    /// The read ended `failed`.
    ReadFailed,
    /// The read ended `device_rejected` or `adapter_rejected`.
    ReadRejected,
    /// The read ended `not_sent`.
    ReadNotSent,
    /// The read ended `unknown`.
    ReadUnknown,
    /// The read ended `done` without a limit-bound field.
    FieldMissing,
    /// A limit-bound field does not fit its declared type and unit.
    ValueUnreadable,
    /// A limit-bound field came with an origin other than the one the type declares.
    OriginLowered,
}

spellings!(PreconditionCause {
    ReadFailed => "read_failed",
    ReadRejected => "read_rejected",
    ReadNotSent => "read_not_sent",
    ReadUnknown => "read_unknown",
    FieldMissing => "field_missing",
    ValueUnreadable => "value_unreadable",
    OriginLowered => "origin_lowered",
});

/// A limit kind the role has no binding for, and where the value came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnboundNote {
    pub limit_kind: Name,
    /// `arg:<name>` or `role.reading.field`.
    pub from: String,
}

/// Which rule of the guard a limit-bound value broke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitRule {
    /// Above the maximum of the role's binding.
    AboveMax,
    /// Below zero (design 7: a negative value is refused). No limit of the role was broken.
    Negative,
    /// Not comparable with the role's binding of its kind: another dimension, or not a quantity.
    Incomparable,
}

spellings!(LimitRule {
    AboveMax => "above_max",
    Negative => "negative",
    Incomparable => "incomparable",
});

/// One limit-bound value the guard refused, with the rule it broke.
///
/// Each variant holds what that rule is about and nothing else: only a value above the maximum
/// names a limit and its bound, because only there a bound of the role was broken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LimitRefusal {
    /// The value is above the maximum: the note names the limit, its bound, the value and where
    /// it came from.
    AboveMax(LimitNote),
    /// The value is below zero.
    Negative {
        limit_kind: Name,
        got: Quantity,
        /// `arg:<name>` or `role.reading.field`.
        from: String,
    },
    /// The value cannot be compared with the role's binding of this limit kind. `got` is the
    /// value as the plan or the reply held it.
    Incomparable {
        limit_kind: Name,
        got: Value,
        /// `arg:<name>` or `role.reading.field`.
        from: String,
    },
}

impl LimitRefusal {
    /// The rule the value broke.
    pub fn rule(&self) -> LimitRule {
        match self {
            LimitRefusal::AboveMax(_) => LimitRule::AboveMax,
            LimitRefusal::Negative { .. } => LimitRule::Negative,
            LimitRefusal::Incomparable { .. } => LimitRule::Incomparable,
        }
    }
}

/// Why the guard refused a call.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalError {
    /// Limit-bound values the guard refused, each with the rule it broke.
    LimitRefused(Vec<LimitRefusal>),
    /// Limit kinds the role has no binding for.
    LimitUnbound(Vec<UnboundNote>),
    /// The precondition reading could not be verified.
    PreconditionUnverified {
        reading: Name,
        cause: PreconditionCause,
    },
    /// The verb's effect class is not allowed on this target.
    EffectRefused { effect: EffectClass },
}

impl RefusalError {
    /// The spelling of the refusal: `limit_refused`, `limit_unbound`,
    /// `precondition_unverified`, `effect_refused`.
    pub fn as_str(&self) -> &'static str {
        match self {
            RefusalError::LimitRefused(_) => "limit_refused",
            RefusalError::LimitUnbound(_) => "limit_unbound",
            RefusalError::PreconditionUnverified { .. } => "precondition_unverified",
            RefusalError::EffectRefused { .. } => "effect_refused",
        }
    }
}

/// How an action line ended: issued by the guard and answered, or refused by it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionOutcome {
    /// The guard let the call through; this is how the exchange ended.
    Issued(LineOutcome),
    /// The guard refused the call. No request was written.
    Refused(RefusalError),
}

/// The spelling of the outcome of a refused action.
const REFUSED: &str = "refused";

impl ActionOutcome {
    /// The spelling of the outcome: the [`LineOutcome`] spelling of an issued call, `refused`
    /// for a refused one.
    pub fn as_str(&self) -> &'static str {
        match self {
            ActionOutcome::Issued(outcome) => outcome.as_str(),
            ActionOutcome::Refused(_) => REFUSED,
        }
    }
}

/// An action line: one verb call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionEvent {
    pub step: StepRef,
    pub role: Name,
    pub verb: Name,
    /// The arguments, in the order the line wrote them.
    pub args: Vec<(Name, Value)>,
    /// [send instant, reply instant] on the engine clock. `None` when no request was written.
    pub t: Option<TimeSpan>,
    /// Present exactly when `t` is.
    pub clock: Option<ClockName>,
    pub outcome: ActionOutcome,
    /// Values below a minimum of the role's limits, each with its limit.
    pub below_min: Vec<LimitNote>,
    pub detail: Option<Detail>,
}

/// Why the engine read a reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadCause {
    /// An `expect` outside a window.
    Line,
    /// A sample of a judging line in a window.
    Window,
    /// The precondition of a verb.
    Precondition,
    /// The confirmation of the safe state at the end of the run.
    SafeConfirm,
}

spellings!(ReadCause {
    Line => "line",
    Window => "window",
    Precondition => "precondition",
    SafeConfirm => "safe_confirm",
});

/// One value a read returned, with the time and clock the adapter reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadValue {
    pub field: Name,
    pub value: Value,
    pub origin: Origin,
    pub t: TimeInterval,
    pub clock: ClockName,
}

/// A read line: one read of a reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadEvent {
    /// The step of the line that asked for it. `None` for [`ReadCause::SafeConfirm`].
    pub step: Option<StepRef>,
    pub role: Name,
    pub reading: Name,
    pub cause: ReadCause,
    /// [send instant, reply instant] on the engine clock. `None` when no request was written.
    pub t: Option<TimeSpan>,
    /// Present exactly when `t` is.
    pub clock: Option<ClockName>,
    pub outcome: LineOutcome,
    /// The values, in the order the reply gave them. Empty when the read is not `Done`.
    pub values: Vec<ReadValue>,
    pub detail: Option<Detail>,
}

/// A `wait` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitEvent {
    pub step: StepRef,
    /// [the instant the wait began, the instant the host reported].
    pub t: TimeSpan,
    pub clock: ClockName,
    /// Nanoseconds past the lower bound.
    pub late: u64,
}

/// Which judging line gave a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Expect,
    Always,
}

spellings!(Mode {
    Expect => "expect",
    Always => "always",
});

/// A verdict line: the result of one judging line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerdictEvent {
    pub step: StepRef,
    pub mode: Mode,
    /// The judgment interval of the window. `None` outside a window.
    pub window: Option<TimeSpan>,
    pub evidence: Option<TimeInterval>,
    /// Present exactly when `window` or `evidence` is.
    pub clock: Option<ClockName>,
    pub value: Option<Value>,
    pub origin: Option<Origin>,
    pub samples: u32,
    /// The longest distance between samples, in ns. `None` when no sample exists and outside
    /// a window.
    pub gap: Option<u64>,
    pub verdict: Verdict,
}

/// What the adapter said about one channel when it was made safe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeChannelLine {
    pub channel: String,
    /// `None` when the reply did not say.
    pub commanded: Option<bool>,
}

/// A safe line: one `device.safe` exchange.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeEvent {
    pub role: Name,
    pub t: Option<TimeSpan>,
    pub clock: Option<ClockName>,
    /// `Done`, `AdapterRejected`, `NotSent` or `Unknown`.
    pub outcome: LineOutcome,
    pub channels: Vec<SafeChannelLine>,
    pub detail: Option<Detail>,
}

/// The state a channel was left in at the end of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndState {
    /// The engine read the safe state back.
    Confirmed,
    /// The adapter said it commanded it; the engine could not read it back.
    Commanded,
    /// The engine read back a state that is not the safe one.
    Failed,
    /// Nobody knows.
    Unknown,
}

spellings!(EndState {
    Confirmed => "confirmed",
    Commanded => "commanded",
    Failed => "failed",
    Unknown => "unknown",
});

/// An end-state line: one channel of one role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndStateEvent {
    pub role: Name,
    pub channel: String,
    pub state: EndState,
}

/// What one record line says.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventBody {
    Header(Header),
    Refused(Refused),
    Fault(FaultEvent),
    SafePlan(SafePlanEvent),
    Enter(Enter),
    Leave(Leave),
    Action(ActionEvent),
    Read(ReadEvent),
    Wait(WaitEvent),
    Verdict(VerdictEvent),
    Safe(SafeEvent),
    EndState(EndStateEvent),
    Tail,
}

/// One record line: its number, the source it carries and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// The line's number, from 0 without a gap. The writer assigns it.
    pub n: u64,
    /// The header's target. The writer stamps it.
    pub source: Source,
    pub body: EventBody,
}
