//! The record lines: one struct per line kind, and the event that numbers them.
//!
//! The members, their order on the line and when an optional member is present are in the
//! description document (`docs/interfaces/hbs_record.md`, section 4). The field names of the
//! line live in `hbs_wire`; here every member is a typed field.

use hbs_schema::{
    ClockName, Detail, Digest, EffectClass, Layer, Name, Nanos, Origin, Severity, SkipReason,
    Source, StepRef, TimeInterval, TimeSpan, TypeId, TypeName, UnitDecl, Verdict,
};
use hbs_text::{ByteRange, Position};

use crate::spelling::spellings;
use crate::value::{LineLimitNote, LineQuantity, LineValue};

/// The version of the record format this crate reads and writes: the `record` member of the
/// header. Contract 29 adds lines and optional members and does not raise it (OD-9, ADR 0028).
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
    /// The packs of the run's registry with the state each was used in, and one entry for
    /// each pack place the run did not read (OD-8, OD-62). Empty in a stage-1 record: such a
    /// record says nothing about packs.
    pub packs: Vec<PackItem>,
    /// The unit declarations of the run's registry that are not product units, each with the
    /// pack that declares it: a record is read with the unit table of its own header, never
    /// with a registry of another day (OD-8, plan section 2 item 18).
    pub units: Vec<PackUnit>,
    /// The selection the run was given, as written (`--test`, `--tag`; OD-66 (a)). Empty: the
    /// run was given none, and every test of its files was selected.
    pub selection: RunSelection,
    /// The hashes of the images the run used (design 7: hashed when the run starts and left in
    /// the header). Empty in a stage-1 record and for a run that hashed no image.
    pub images: Vec<ImageRef>,
}

/// The selection of a run, as the command line wrote it (OD-66 (a)). The record does not say
/// what it selected: that is the plan's (`hbs_plan::Selection`, contract 25).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunSelection {
    /// The texts of `--test`, titles or ids as written, in command-line order.
    pub tests: Vec<String>,
    /// The names of `--tag`, in command-line order.
    pub tags: Vec<Name>,
}

impl RunSelection {
    /// Whether the run was given no selection.
    pub fn is_empty(&self) -> bool {
        self.tests.is_empty() && self.tags.is_empty()
    }
}

/// The hash of one image of the run's DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRef {
    /// The name of the profile's `[image]` entry.
    pub name: Name,
    /// The digest of the image file's bytes, taken when the run started.
    pub input: Digest,
}

/// Where a pack was found (design 4 "위치").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackPlace {
    Product,
    User,
    Project,
}

spellings!(PackPlace {
    Product => "product",
    User => "user",
    Project => "project",
});

/// One entry of the header's pack list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackItem {
    /// A pack of the run's registry.
    Pack(PackRef),
    /// A pack place the run did not read. In stage 2 the user place is not read (OD-62).
    NotRead { place: PackPlace },
}

/// A pack the run's registry selected, and the state it was used in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackRef {
    pub id: TypeName,
    /// The version as the manifest writes it (`x.y.z`).
    pub version: String,
    /// The pack digest (plan 3.5).
    pub digest: Digest,
    /// The state the registry gave the pack, in the spelling of the registry's state table
    /// (contract 26), kept as that table writes it. This crate does not close that table: the
    /// states are named by contract 26 (OD-46), and stage 3 adds the enabling ones.
    pub state: String,
}

/// One unit a pack of the run's registry declares, and that pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackUnit {
    pub pack: TypeName,
    pub unit: UnitDecl,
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
    /// A file of the run's DUT profile chain (the profile and the files it extends).
    Dut,
    Sim,
    Type,
    /// A command file a test file imports, directly or through another import.
    Import,
    /// The procedure file of the run's DUT profile (`procedures`).
    Procedure,
    /// A file of a profile a `duts` line lists and the run was not given, or of its chain
    /// (OD-69).
    ListedDut,
}

spellings!(InputKind {
    Test => "test",
    Dut => "dut",
    Sim => "sim",
    Type => "type",
    Import => "import",
    Procedure => "procedure",
    ListedDut => "listed_dut",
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
    pub exceeded: Option<LineLimitNote>,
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
    /// The file's `setup`.
    FileSetup,
    /// The file's `teardown`.
    FileTeardown,
    Step,
    /// One `call` of a group.
    Call,
    /// One round of a `repeat` or a `for each`.
    Iteration,
}

spellings!(ScopeKind {
    Test => "test",
    FileSetup => "file_setup",
    FileTeardown => "file_teardown",
    Step => "step",
    Call => "call",
    Iteration => "iteration",
});

/// The round of an iteration scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IterInfo {
    /// The 1-based round.
    pub index: u32,
    /// The number of rounds, when it is known when the round starts.
    pub count: Option<u32>,
    /// The loop variables of the round, in the order the loop names them.
    pub vars: Vec<(Name, LineValue)>,
}

/// A scope was entered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enter {
    /// The step of the line that opens the scope (the `test` line for a test).
    pub step: StepRef,
    pub scope: ScopeKind,
    /// The title of a test or of a titled step, the qualified group name of a call. `None`
    /// when the scope has none.
    pub title: Option<String>,
    pub at: Nanos,
    pub clock: ClockName,
    /// The round, for an iteration scope only.
    pub iter: Option<IterInfo>,
}

/// Why the body of a scope ended. It is not a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    RanToEnd,
    StoppedOnFail,
    StoppedOnError,
    PortLost,
    /// A `watch` with `on fail stop` was violated.
    StoppedOnWatch,
    /// Nothing of the scope ran: `duts` or `needs` left it out. The reason is on the line.
    Skipped,
    /// Nothing of the test ran because the file's setup failed.
    FileSetupFailed,
}

spellings!(Flow {
    RanToEnd => "ran_to_end",
    StoppedOnFail => "stopped_on_fail",
    StoppedOnError => "stopped_on_error",
    PortLost => "port_lost",
    StoppedOnWatch => "stopped_on_watch",
    Skipped => "skipped",
    FileSetupFailed => "file_setup_failed",
});

/// A scope was left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leave {
    /// The step of the line that opened the scope, as in [`Enter`].
    pub step: StepRef,
    pub scope: ScopeKind,
    pub flow: Flow,
    pub at: Nanos,
    pub clock: ClockName,
    /// Why the scope was skipped, with [`Flow::Skipped`] only.
    pub reason: Option<SkipReason>,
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
    AboveMax(LineLimitNote),
    /// The value is below zero.
    Negative {
        limit_kind: Name,
        got: LineQuantity,
        /// `arg:<name>` or `role.reading.field`.
        from: String,
    },
    /// The value cannot be compared with the role's binding of this limit kind. `got` is the
    /// value as the plan or the reply held it.
    Incomparable {
        limit_kind: Name,
        got: LineValue,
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
    pub args: Vec<(Name, LineValue)>,
    /// [send instant, reply instant] on the engine clock. `None` when no request was written.
    pub t: Option<TimeSpan>,
    /// Present exactly when `t` is.
    pub clock: Option<ClockName>,
    pub outcome: ActionOutcome,
    /// Values below a minimum of the role's limits, each with its limit.
    pub below_min: Vec<LineLimitNote>,
    pub detail: Option<Detail>,
    /// The engine issued the call to release a holding at the end of a scope; `step` is then
    /// the step of that scope.
    pub engine_release: bool,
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
    /// A sample of a `watch`.
    Watch,
    /// The read of a `let`.
    Let,
    /// A sample of a `wait until`.
    WaitUntil,
}

spellings!(ReadCause {
    Line => "line",
    Window => "window",
    Precondition => "precondition",
    SafeConfirm => "safe_confirm",
    Watch => "watch",
    Let => "let",
    WaitUntil => "wait_until",
});

/// One value a read returned, with the time and clock the adapter reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadValue {
    pub field: Name,
    pub value: LineValue,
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
    /// The arguments of the reading, in the order the line wrote them. Empty for a reading
    /// without arguments.
    pub args: Vec<(Name, LineValue)>,
}

/// A `wait` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitEvent {
    pub step: StepRef,
    /// [the instant the wait began, the instant the host reported].
    pub t: TimeSpan,
    pub clock: ClockName,
    /// Nanoseconds past the lower bound of a `wait D`. `None` for a `wait until` that was met:
    /// the time to the holding sample is no lateness.
    pub late: Option<u64>,
    /// A `wait until` was met.
    pub until_met: bool,
}

/// Which judging line gave a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Expect,
    Always,
    Never,
    WatchAlways,
    WatchNever,
    /// A `let` in a window that got no value.
    Let,
    /// A `wait until` that timed out.
    WaitUntil,
}

spellings!(Mode {
    Expect => "expect",
    Always => "always",
    Never => "never",
    WatchAlways => "watch_always",
    WatchNever => "watch_never",
    Let => "let",
    WaitUntil => "wait_until",
});

/// A note a verdict line carries beside its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictNote {
    /// The stimulus of the window was not confirmed (annex C E7).
    StimulusUnconfirmed,
}

spellings!(VerdictNote {
    StimulusUnconfirmed => "stimulus_unconfirmed",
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
    pub value: Option<LineValue>,
    pub origin: Option<Origin>,
    pub samples: u32,
    /// The longest distance between samples, in ns. `None` when no sample exists and outside
    /// a window.
    pub gap: Option<u64>,
    pub verdict: Verdict,
    /// The `for` length of a held condition, in ns.
    pub hold: Option<u64>,
    /// The watermark on the run clock when the line was decided: event observers only.
    pub through: Option<Nanos>,
    pub notes: Vec<VerdictNote>,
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

/// The engine's name of one subscription of a run: the text `s<n>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StreamRef(pub u32);

/// The first letter of the text of a [`StreamRef`].
const STREAM_PREFIX: char = 's';

impl StreamRef {
    /// The text form `s<n>`, `n` in decimal.
    pub fn as_text(&self) -> String {
        format!("{STREAM_PREFIX}{}", self.0)
    }

    /// The stream reference with exactly this text form: the inverse of
    /// [`StreamRef::as_text`]. The number is a decimal number without sign and without a
    /// leading zero that fits `u32`; every other text is `None`.
    pub fn parse(text: &str) -> Option<StreamRef> {
        let digits = text.strip_prefix(STREAM_PREFIX)?;
        let plain = !digits.is_empty()
            && digits.bytes().all(|byte| byte.is_ascii_digit())
            && !(digits.len() > 1 && digits.starts_with('0'));
        if !plain {
            return None;
        }
        digits.parse().ok().map(StreamRef)
    }
}

/// A `subscribe` line: one subscription of an event stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubscribeEvent {
    pub stream: StreamRef,
    pub role: Name,
    /// The event reading the stream delivers.
    pub reading: Name,
    /// [send instant, reply instant] on the engine clock. `None` when no request was written.
    pub t: Option<TimeSpan>,
    /// Present exactly when `t` is.
    pub clock: Option<ClockName>,
    pub outcome: LineOutcome,
    pub detail: Option<Detail>,
}

/// A `mark` line: one barrier on a stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkEvent {
    pub stream: StreamRef,
    /// The line whose window the mark arms or closes (a judging line or a `watch`).
    pub step: StepRef,
    /// The adapter's mark number. Only with [`LineOutcome::Done`].
    pub mark_seq: Option<u64>,
    /// [send instant, reply instant] of the exchange on the engine clock.
    pub t: Option<TimeSpan>,
    /// Present exactly when `t` is.
    pub clock: Option<ClockName>,
    pub outcome: LineOutcome,
    pub detail: Option<Detail>,
}

/// One item of an `event` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamItemLine {
    /// An item the host understood: the time and clock the adapter reported, its origin and
    /// the fields of the reading.
    Understood {
        t: TimeInterval,
        clock: ClockName,
        origin: Origin,
        data: Vec<(Name, LineValue)>,
    },
    /// An item the host did not understand: the JSON text it received, as received. It is no
    /// evidence.
    Raw(String),
}

/// An `event` line: one `device.event` message handed to the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamEvent {
    pub stream: StreamRef,
    /// The adapter's message number on the subscription.
    pub seq: u64,
    /// The hand-over instant on the run clock.
    pub at: Nanos,
    pub clock: ClockName,
    pub items: Vec<StreamItemLine>,
    /// The watermark the message carried, with its clock, as received whatever its clock.
    pub through: Option<(Nanos, ClockName)>,
}

/// A `let` line: the value a `let` got.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LetEvent {
    pub step: StepRef,
    /// The name the value is bound to.
    pub name: Name,
    pub role: Name,
    pub reading: Name,
    pub value: LineValue,
    pub origin: Origin,
    pub evidence: Option<TimeInterval>,
    /// Present exactly when `evidence` is.
    pub clock: Option<ClockName>,
}

/// What a `resource` line did with a handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceOp {
    Start,
    Stop,
    Attach,
}

spellings!(ResourceOp {
    Start => "start",
    Stop => "stop",
    Attach => "attach",
});

/// How a `resource` line ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceOutcome {
    Done,
    /// The handle was never started: its `start` did not end `done`.
    NotStarted,
    Failed,
}

spellings!(ResourceOutcome {
    Done => "done",
    NotStarted => "not_started",
    Failed => "failed",
});

/// A `resource` line: `start`, `stop` or `attach` of a handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceEvent {
    /// The line that asked for it. `None` for a release by the engine.
    pub step: Option<StepRef>,
    pub op: ResourceOp,
    pub handle: Name,
    /// The role and the reading a `start` started.
    pub reading: Option<(Name, Name)>,
    pub outcome: ResourceOutcome,
    /// The engine released the handle at the end of a scope.
    pub engine_release: bool,
    /// The attachment file, relative to the run folder, with `attach` only.
    pub path: Option<String>,
    /// The number of lines captured, with `stop` and `attach`.
    pub items: Option<u64>,
    pub detail: Option<Detail>,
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
    Subscribe(SubscribeEvent),
    Mark(MarkEvent),
    Stream(StreamEvent),
    Let(LetEvent),
    Resource(ResourceEvent),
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
