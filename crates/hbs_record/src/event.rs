//! The record lines: one struct per line kind, and the event that numbers them.
//!
//! The members, their order on the line and when an optional member is present are in the
//! description document (`docs/interfaces/hbs_record.md`, section 4). The field names of the
//! line live in `hbs_wire`; here every member is a typed field.

use hbs_schema::{
    AddressRange, ClockName, Detail, Digest, EffectClass, Layer, Name, Nanos, Origin, Severity,
    SkipReason, Source, StepRef, TimeInterval, TimeSpan, TypeId, TypeName, UnitDecl, Verdict,
};
use hbs_text::{ByteRange, Position};

use crate::spelling::spellings;
use crate::stage_three::{
    ArmEvent, ArmingHeader, BenchHeader, CapabilityVerification, ConnectionEvent, ControlLostEvent,
    JournalFailureEvent, LadderEvent, NodeErrorEvent, NotRunEvent, PauseEvent, RunEndEvent,
    StopEvent, UnknownMember,
};
use crate::value::{LineLimitNote, LineQuantity, LineValue};
use crate::version7::{ArtifactEvent, Basis, SafeSessionLine, SessionPart};

/// The version of the record format this crate writes: the `record` member of the header.
/// Contract 29 adds lines and optional members and does not raise it (OD-9, ADR 0028). Version 2
/// (FX-STOP, FR judgment D-1) adds the lines of a person's stop ([`StopEvent`]) and of the
/// selected tests the stop left unrun ([`NotRunEvent`]), and the control loss of a wrong control
/// line ([`ControlLoss::ProtocolFault`](crate::ControlLoss::ProtocolFault)). Version 3 (FX-GEN2,
/// FR judgment D-22) changes what the header's [`InputKind::Procedure`] inputs are: every
/// procedure file the run used (the one of each layer of the run's profile chain that writes
/// `procedures`, each followed by the files its imports reach), where a header of version 1 or
/// 2 names at most one, the nearest layer's. A reader of an earlier version would take the
/// first of them for the profile's one procedure file. FX-END adds to version 3 the line of a
/// run's end that has no line of its own ([`RunEndEvent`]), and FX-CLI5 the optional member of
/// each input that says what its path is ([`Header::path_kinds`]); neither stands anywhere in a
/// record of version 1 or 2. Version 4 (FX-ASK1) adds the person lines: the `ask` and
/// `operator` lines ([`EventBody::Ask`], [`EventBody::Operator`]), the verdict of mode `ask`
/// ([`Mode::Ask`]), and the reasons `no_operator` and `operator_timeout` of 판정 불가 and 미평가;
/// none of them stands anywhere in a record of version 1 to 3. The header member that says an AI
/// operation started the run ([`Header::started_by`], contract 59) grows version 4 too: it stands
/// in no header of version 1 to 3. Version 5 (contract change P2-C, `hbs_record.md`, "기록 판
/// 5") gathers the second stage of improvements, raised once; its members stand nowhere in a
/// record of version 1 to 4. Package CALC-N1 added the origin `computed` of a code command's
/// computed value and its inputs ([`CommandValue::from`], [`LetEvent::computed_from`],
/// [`VerdictEvent::computed_from`]). Package LB-N added the two layers of a bench run's bench to
/// the header's inputs ([`InputKind::Bench`], [`InputKind::BenchLocal`]) and the layer of each
/// value of its devices ([`DeviceIdentity::layer`]). A record of version 5 that uses none of them
/// has the bytes of version 4 but the header's `record`. Version 6 (contract change SLOT-C,
/// package SLOT-N2, ADR 0067; `hbs_record.md`, "기록 판 6") adds a step's slot: the line `slot`
/// ([`EventBody::Slot`]), the place of an ordered expectation's line
/// ([`VerdictEvent::ordinal`]), the lateness of an end read ([`VerdictEvent::read_late`]), the
/// mode [`Mode::ExpectAtEnd`] and the note [`VerdictNote::SlotOverrun`]. None of them stands in a
/// record of version 1 to 5; a record of version 6 without a slot has the bytes of version 5 but
/// the header's `record`. Version 7 (contract change P3-C2, package P3-N3R, ADR 0061 and 0062;
/// `hbs_record.md`, "기록 판 7") adds a session's `resource` lines ([`ResourceEvent::session`]),
/// the line `artifact` ([`EventBody::Artifact`]), an aggregate's basis ([`ReadEvent::basis`],
/// [`VerdictEvent::basis`]), a handle's read ([`ReadEvent::handle`]), the sessions of a safe line
/// ([`SafeEvent::sessions`]), the markers of secret and sensitive values ([`LineValue::Secret`]),
/// the header's secrets ([`Header::secrets`]), the table inputs ([`InputKind::Table`]) and the
/// count of masked places ([`Event::redacted`]). None of them stands in a record of version 1 to
/// 6; a record of version 7 that uses none has the bytes of version 6 but the header's `record`.
pub const RECORD_VERSION: u32 = crate::version7::VERSION;

/// The record versions the fold reads: versions 1 to 6 as before and this version. A line that
/// only a later version has stands nowhere in a record of an earlier one (`hbs_record.md`,
/// FX-STOP section); each version has every line of the one before.
pub const RECORD_VERSIONS_READ: [u32; 7] = [1, 2, 3, 4, 5, 6, RECORD_VERSION];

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
    /// The `path_kind` member of each input of [`Header::inputs`], in the same place (record
    /// version 3, FX-CLI5): what its path is, a path from the run's project root or the text as
    /// received. `None`: the input has no such member, and its path is the text as received, as
    /// in every record of before. Empty: no input has one (every header of version 1 or 2).
    /// Otherwise one entry per input; [`Header::path_kind`] reads it.
    pub path_kinds: Vec<Option<PathKind>>,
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
    /// Rehearsal/bench arming facts. None in the earlier simulated records.
    pub arming: Option<Box<ArmingHeader>>,
    /// Device identity reports. No inferred bench identity in a simulation.
    pub bench: Option<Box<BenchHeader>>,
    /// Who started the run, as the control side said in the start's `requested_by` (record
    /// version 4, contract 59 section 8; ADR 0045): the engine copies it and does not check it.
    /// The app says it only for a run an AI operation of a conversation started. `None`: the
    /// header has no such member, so no AI operation of this app started the run (a person's
    /// start, the command line `hbs run`, a record of before); which of them it was, the record
    /// does not say. A header of version 1 to 3 that holds it does not fold
    /// ([`FoldError::Misplaced`](crate::FoldError::Misplaced) of line 0).
    pub started_by: Option<crate::started_by::StartedByRecord>,
    /// The run suite of a suite run (record version 5, ADR 0058, the header's member
    /// `suite`): its name, the digest of its file and its stop policy. `None`: the run is no
    /// suite run. A header of version 1 to 4 that holds it does not fold.
    pub suite: Option<crate::version5::SuiteHeader>,
    /// The secrets the plan calls (record version 7, ADR 0062, the header's last member
    /// `secrets`): their names and whether the run read this PC's store. `None`: the plan calls
    /// none. No value and no digest of one.
    pub secrets: Option<crate::version7::SecretsHeader>,
}

impl Header {
    /// The `path_kind` member of the input at `index` of [`Header::inputs`]: `None` when it has
    /// none (its path is then the text as received), or when there is no input at `index`.
    pub fn path_kind(&self, index: usize) -> Option<PathKind> {
        self.path_kinds.get(index).copied().flatten()
    }
}

/// What the path of an input of the header is (record version 3, FX-CLI5; `hbs_cli.md` 7.5,
/// "기록 머리의 경로"). The writer says it on every input: a reader cannot tell from the text
/// alone, since a text received as `tests/boot.hbt` reads as one written from the root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathKind {
    /// The path of the file from the run's project root, plain names joined by `/`.
    FromRoot,
    /// The text of the path as the run was given it: the file is outside the project root, or
    /// the run had no project.
    AsReceived,
}

spellings!(PathKind {
    FromRoot => "from_root",
    AsReceived => "as_received",
});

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
    /// Operator-entered binding and limits pinned at manual bench opening.
    ManualSession,
    Test,
    /// A file of the run's DUT profile chain (the profile and the files it extends).
    Dut,
    Sim,
    Type,
    /// A command file a test file imports, directly or through another import.
    Import,
    /// A procedure file of the run's DUT profile (`procedures`), or a file one imports. Record
    /// version 3: every one the run used; versions 1 and 2: the nearest layer's only.
    Procedure,
    /// A file of a profile a `duts` line lists and the run was not given, or of its chain
    /// (OD-69).
    ListedDut,
    /// The shared layer of a bench run's bench, `<name>.bench.toml` (record version 5, ADR 0057).
    Bench,
    /// The local layer of a bench run's bench, `<name>.bench.local.toml`, when it was there
    /// (record version 5, ADR 0057).
    BenchLocal,
    /// The run suite file of a suite run, `<name>.suite.toml` (record version 5, ADR 0058): the
    /// first input of the header.
    Suite,
    /// The scope file of a suite run's suite, when the suite names one (record version 5, ADR
    /// 0058): right after the suite file.
    SuiteScope,
    /// A table file a session's `table` argument names (record version 7, ADR 0061 decision 7).
    Table,
}

spellings!(InputKind {
    ManualSession => "manual_session",
    Test => "test",
    Dut => "dut",
    Sim => "sim",
    Type => "type",
    Import => "import",
    Procedure => "procedure",
    ListedDut => "listed_dut",
    Bench => "bench",
    BenchLocal => "bench_local",
    Suite => "suite",
    SuiteScope => "suite_scope",
    Table => "table",
});

/// One input file of the run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputRef {
    pub kind: InputKind,
    /// The path of the file: from the run's project root or as the host was given it
    /// (`hbs_cli.md` 7.5); the header's [`Header::path_kind`] of this input says which.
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
    /// Per-capability levels; empty means no verification facts were reported.
    pub verification: Vec<CapabilityVerification>,
}

/// The stage that refused the run.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalStage {
    Preflight,
    StaticCheck,
    BenchSession,
}

spellings!(RefusalStage {
    Preflight => "preflight",
    StaticCheck => "static_check",
    BenchSession => "bench_session",
});

/// Why the live session refused an already prepared selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchRefusalKind {
    PreparationCancelled,
    ArmLost,
    InputsChanged,
    StreamReconnectRequired,
    SelectionRejected,
    SessionEnded,
}

spellings!(BenchRefusalKind {
    PreparationCancelled => "preparation_cancelled",
    ArmLost => "arm_lost",
    InputsChanged => "inputs_changed",
    StreamReconnectRequired => "stream_reconnect_required",
    SelectionRejected => "selection_rejected",
    SessionEnded => "session_ended",
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchRefusal {
    pub kind: BenchRefusalKind,
    pub detail: String,
}

/// The stage and evidence that refused a run before its selected tests could start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub stage: RefusalStage,
    /// Present only for a refusal by an open bench session.
    pub session: Option<BenchRefusal>,
    /// The refusing diagnostics (severity error or unresolved), in the plan's order.
    pub diagnostics: Vec<RefusedDiagnostic>,
    /// The refusals of preflight (contract 25), in the order preflight gave them. Empty for a
    /// plan its diagnostics refused, and for every stage-1 record.
    pub preflight: Vec<PreflightRefusal>,
}

/// One refusal of preflight (contract 25's `hbs_plan::Refusal`), without a message.
///
/// Preflight is its own stage (design 1, rule 3): its refusals have no layer of the plan's
/// checks and no severity, and a refusal about the profile or the target (an image, a role's
/// type) has no place in a test file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreflightRefusal {
    /// The fixed spelling of its kind, as contract 25 gives it (`PreflightKind::as_str`).
    pub kind: String,
    /// What it is about, as preflight names it: a role, a member, an image.
    pub subject: String,
    /// The line it is about. `None` when preflight names no line.
    pub place: Option<RefusedPlace>,
}

/// Where in a test file a refusal of preflight is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedPlace {
    /// The digest of the file that holds the line.
    pub input: Digest,
    /// The position of the start of its range.
    pub position: Position,
    pub range: ByteRange,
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
    /// The limit it names, for a diagnostic that carries one: the note of `Limit`, and the
    /// note of `Profile` when the finding is about a limit.
    pub exceeded: Option<LineLimitNote>,
    /// The rest of the diagnostic's data (contract 25's `DiagnosticData`): what it was found
    /// against, or what it names (`hbs_record.md` 19.2). `None` for `None` and `Limit`.
    pub about: Option<RefusedAbout>,
}

/// The data of a refusing diagnostic besides its limit note (contract 25's `DiagnosticData`),
/// so that a refused run's record keeps the profile, the name or the file the finding names
/// (S2-C decisions 39 item 2).
///
/// Not `#[non_exhaustive]`: the three arms are what a diagnostic of contract 25 names besides
/// a limit; a later data arm of `DiagnosticData` adds one here in the same package (C-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusedAbout {
    /// `Profile { profile, .. }`: the DUT profile the finding was found against (member
    /// `profile`).
    Profile(Name),
    /// `SafeOrder { profile, role }`: the profile (member `profile`) and the name its
    /// `safe_order` holds that is no role of it, or the role it leaves out (member
    /// `safe_order`).
    SafeOrder { profile: Name, name: Name },
    /// `File { input }`: the other file of the input the finding names (member `file`), by
    /// its digest.
    File(Digest),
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
    /// The run stopped: an identity check found that the board is not the profile's
    /// (`hbs_engine.md` 16.11, step 7). The refused action before it holds both values; the
    /// tests and files after it did not run.
    IdentityMismatch,
    JournalWriteFailed,
}

spellings!(FaultKind {
    LaunchFailed => "launch_failed",
    HandshakeFailed => "handshake_failed",
    OpenFailed => "open_failed",
    PortLost => "port_lost",
    SimNotExited => "sim_not_exited",
    IdentityMismatch => "identity_mismatch",
    JournalWriteFailed => "journal_write_failed",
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
    /// The verb that reaches the safe state; of a session's entry the session's declared name.
    pub target: Name,
    pub delay_ms: u64,
    pub grace_ms: u64,
    /// A session's entry (record version 7, ADR 0061 decision 6): the session it stops (`r<n>`).
    /// `None`: an action entry, which every plan without a session has only.
    pub session_id: Option<String>,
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
    /// Why the plan has no entry, for a role whose safe state sends nothing (OD-64 (a)). `None`
    /// for a plan with entries.
    pub nothing: Option<SafeNothing>,
}

/// Why a role's stored safe plan sends nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeNothing {
    /// The profile gives the role this position, and the type's position sends nothing
    /// (`hbs_catalog.md` 16.2, the debugger's `leave`).
    Position(Name),
    /// The role's type declares no safe state.
    NoneDeclared,
}

impl SafeNothing {
    /// The spelling of the reason: `position` or `none_declared`.
    pub fn as_str(&self) -> &'static str {
        match self {
            SafeNothing::Position(_) => "position",
            SafeNothing::NoneDeclared => "none_declared",
        }
    }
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
    /// The `setup` of a run suite's scope file (record version 5, ADR 0058): before the first
    /// test of the suite.
    SuiteSetup,
    /// The `teardown` of a run suite's scope file (record version 5, ADR 0058): after the last
    /// test of the suite.
    SuiteTeardown,
}

spellings!(ScopeKind {
    Test => "test",
    FileSetup => "file_setup",
    FileTeardown => "file_teardown",
    Step => "step",
    Call => "call",
    Iteration => "iteration",
    SuiteSetup => "suite_setup",
    SuiteTeardown => "suite_teardown",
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
    /// Nothing of the test ran because its run suite's setup failed (record version 5, ADR
    /// 0058).
    SuiteSetupFailed,
}

spellings!(Flow {
    RanToEnd => "ran_to_end",
    StoppedOnFail => "stopped_on_fail",
    StoppedOnError => "stopped_on_error",
    PortLost => "port_lost",
    StoppedOnWatch => "stopped_on_watch",
    Skipped => "skipped",
    FileSetupFailed => "file_setup_failed",
    SuiteSetupFailed => "suite_setup_failed",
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
    /// The guard refused the read, so no request was written (`hbs_engine.md` 16.11: a group
    /// the opened endpoint did not report, a limit of a reading argument). The `read` line
    /// before the action holds that refusal; neither the device nor the adapter refused.
    ReadRefused,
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
    ReadRefused => "read_refused",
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
    /// Below the instrument's declared lower rating; distinct from an allowed DUT minimum.
    BelowRatingMin,
    /// Below zero (design 7: a negative value is refused). No limit of the role was broken.
    Negative,
    /// Not comparable with the role's binding of its kind: another dimension, or not a quantity.
    Incomparable,
}

spellings!(LimitRule {
    AboveMax => "above_max",
    BelowRatingMin => "below_rating_min",
    Negative => "negative",
    Incomparable => "incomparable",
});

/// One limit-bound value the guard refused, with the rule it broke.
///
/// Each variant holds what that rule is about: an upper bound or an instrument's lower
/// bound names that limit; negative and incomparable values do not invent a broken bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LimitRefusal {
    /// The value is above the maximum: the note names the limit, its bound, the value and where
    /// it came from.
    AboveMax(LineLimitNote),
    /// The instrument cannot provide this value. The note names `rating` and its lower bound.
    BelowRatingMin(LineLimitNote),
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
            LimitRefusal::BelowRatingMin(_) => LimitRule::BelowRatingMin,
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
    /// The member belongs to a capability group the opened endpoint did not report
    /// (`hbs_engine.md` 16.11, step 2). `group` is the member's group.
    GroupNotOffered { group: Name },
    /// Addresses a `destructive` verb writes are not inside one of the role's flash regions
    /// (step 5): one note per address argument and per image segment outside, in argument
    /// order and then segment order.
    OutsideRegion(Vec<RegionNote>),
    /// The declaration cannot establish the complete span of an address write.
    SpanUnavailable {
        from: String,
        got: Box<LineValue>,
        cause: WriteSpanCause,
    },
    /// An image argument of a `destructive` verb has no image fact that can be checked
    /// (step 5).
    ImageUnavailable {
        /// `arg:<name>`.
        from: String,
        /// The `[image]` entry whose written path is the argument's value. `None` when no
        /// entry has that path.
        image: Option<Name>,
        cause: ImageCause,
    },
    /// The identity check read a value its condition does not hold for (step 7): the board is
    /// not the profile's. The run stops (`FaultKind::IdentityMismatch`). Boxed: the note holds
    /// two values, and a refusal is carried by every call the guard answers.
    IdentityMismatch(Box<IdentityNote>),
    /// The identity check could not show that its condition holds (step 7). Nothing
    /// destructive was sent; the next `destructive` call reads again.
    IdentityUnverified {
        /// The condition's place in the profile's `[identify] check`, from 1.
        check: u32,
        cause: IdentityCause,
    },
    /// Arguments whose value is not one their parameter declares (`hbs_engine.md` 16.11, step
    /// 4): not of the declared type, or outside the declared range (both ends inside). One
    /// entry per such argument, in argument order. The guard holds every value it sends so: a
    /// name the run fills (`let`) has its value only at run time, and a plan built against
    /// other declarations may hold any value.
    ArgUnfit(Vec<UnfitArg>),
}

/// One argument whose value its parameter does not declare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnfitArg {
    /// `arg:<name>`.
    pub from: String,
    /// The value as the call held it.
    pub got: LineValue,
}

impl RefusalError {
    /// The spelling of the refusal: `limit_refused`, `limit_unbound`,
    /// `precondition_unverified`, `effect_refused`, `group_not_offered`, `outside_region`,
    /// `image_unavailable`, `identity_mismatch`, `identity_unverified`, `arg_unfit`.
    pub fn as_str(&self) -> &'static str {
        match self {
            RefusalError::LimitRefused(_) => "limit_refused",
            RefusalError::LimitUnbound(_) => "limit_unbound",
            RefusalError::PreconditionUnverified { .. } => "precondition_unverified",
            RefusalError::EffectRefused { .. } => "effect_refused",
            RefusalError::GroupNotOffered { .. } => "group_not_offered",
            RefusalError::OutsideRegion(_) => "outside_region",
            RefusalError::SpanUnavailable { .. } => "span_unavailable",
            RefusalError::ImageUnavailable { .. } => "image_unavailable",
            RefusalError::IdentityMismatch(_) => "identity_mismatch",
            RefusalError::IdentityUnverified { .. } => "identity_unverified",
            RefusalError::ArgUnfit(_) => "arg_unfit",
        }
    }
}

/// One address range a `destructive` verb writes that no flash region of the role holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionNote {
    /// `arg:<name>`: the address argument, or the image argument the segment belongs to.
    pub from: String,
    /// The complete declared span of an address argument, or the segment
    /// of the image. Both ends are written as address values, the spelling of an address in
    /// the line's `args` (`hbs_record.md` 4.5, 18.1).
    pub range: AddressRange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteSpanCause {
    Missing,
    Zero,
    Overflow,
}

spellings!(WriteSpanCause {
    Missing => "missing",
    Zero => "zero",
    Overflow => "overflow",
});

/// Why an image argument has no image fact the guard can check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageCause {
    /// No `[image]` entry of the profile has the argument's path.
    NoEntry,
    /// The entry's file is not there.
    Missing,
    /// The entry's file could not be read, or is of a form the reader does not take.
    Unreadable,
    /// The entry's file was read and has no segment (an Intel HEX of an end record only, an
    /// ELF without a loadable segment of file size above zero): no segment shows that what
    /// the call writes lies inside a flash region, so the region check does not pass
    /// (fail-closed, `hbs_engine.md` 16.11 step 5).
    NoSegments,
}

spellings!(ImageCause {
    NoEntry => "no_entry",
    Missing => "missing",
    Unreadable => "unreadable",
    NoSegments => "no_segments",
});

/// What an identity check expected and what it read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityNote {
    /// The condition's place in the profile's `[identify] check`, from 1. The condition, its
    /// reading and its operator are the profile's (an input of the record).
    pub check: u32,
    /// The field the condition read.
    pub field: Name,
    /// The values the condition compares with, in the order the condition writes them: one
    /// for `OP value`, two for `in low .. high`.
    pub expected: Vec<LineValue>,
    /// The value the identity read returned for that field.
    pub got: LineValue,
}

/// Why an identity check could not show that its condition holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityCause {
    /// The read ended `failed`.
    ReadFailed,
    /// The read ended `device_rejected` or `adapter_rejected`.
    ReadRejected,
    /// The guard refused the read, so no request was written (`hbs_engine.md` 16.11: a group
    /// the opened endpoint did not report, a limit of a reading argument). The `read` line
    /// before the action holds that refusal; neither the device nor the adapter refused.
    ReadRefused,
    /// The read ended `not_sent`.
    ReadNotSent,
    /// The read ended `unknown`.
    ReadUnknown,
    /// The read ended `done` without the condition's field.
    FieldMissing,
    /// The field holds the word its declaration names as "not known" (`hbs_engine.md` 16.5,
    /// L5).
    NotKnown,
    /// The field came with a weak origin (`Origin::is_weak`).
    OriginWeak,
    /// The field cannot be compared with the condition's values.
    ValueUnreadable,
}

spellings!(IdentityCause {
    ReadFailed => "read_failed",
    ReadRejected => "read_rejected",
    ReadRefused => "read_refused",
    ReadNotSent => "read_not_sent",
    ReadUnknown => "read_unknown",
    FieldMissing => "field_missing",
    NotKnown => "not_known",
    OriginWeak => "origin_weak",
    ValueUnreadable => "value_unreadable",
});

/// How an action or read line ended: issued by the guard and answered, or refused by it.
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
    /// A guarded read requested outside the authored test.
    Manual,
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
    /// The guard's identity check before a `destructive` call (`hbs_engine.md` 16.11, step 7).
    /// Its step is the call's.
    Identity,
}

spellings!(ReadCause {
    Manual => "manual",
    Line => "line",
    Window => "window",
    Precondition => "precondition",
    SafeConfirm => "safe_confirm",
    Watch => "watch",
    Let => "let",
    WaitUntil => "wait_until",
    Identity => "identity",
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
    /// The reading; the session, for a read of a handle's field ([`ReadEvent::handle`]).
    pub reading: Name,
    /// Record version 7 (ADR 0061): the session handle whose field the line read (`h.<field>`).
    pub handle: Option<Name>,
    pub cause: ReadCause,
    /// [send instant, reply instant] on the engine clock. `None` when no request was written.
    pub t: Option<TimeSpan>,
    /// Present exactly when `t` is.
    pub clock: Option<ClockName>,
    /// How the exchange ended, or the guard's refusal of the read (a member of a group the
    /// endpoint did not report, a limit of a reading argument). A refused read wrote no
    /// request: `t`, `clock`, `values` and `detail` are absent.
    pub outcome: ActionOutcome,
    /// The values, in the order the reply gave them. Empty when the read is not `Done`.
    pub values: Vec<ReadValue>,
    /// Record version 7 (ADR 0061 decision 8): what the answer of an aggregate reading stands on.
    pub basis: Option<Basis>,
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
    /// An `ask` (record version 4, FX-ASK1): its `ask` line holds the question and the answer.
    Ask,
    /// An end read `expect C at end` (record version 6, ADR 0067): one read at the slot's
    /// nominal end.
    ExpectAtEnd,
}

spellings!(Mode {
    Expect => "expect",
    Always => "always",
    Never => "never",
    WatchAlways => "watch_always",
    WatchNever => "watch_never",
    Let => "let",
    WaitUntil => "wait_until",
    Ask => "ask",
    ExpectAtEnd => "expect_at_end",
});

/// A note a verdict line carries beside its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictNote {
    /// The stimulus of the window was not confirmed (annex C E7).
    StimulusUnconfirmed,
    /// The line's slot did not keep its time (record version 6, ADR 0067 decision 4): a
    /// warning beside the verdict, which it does not change.
    SlotOverrun,
}

spellings!(VerdictNote {
    StimulusUnconfirmed => "stimulus_unconfirmed",
    SlotOverrun => "slot_overrun",
});

/// A verdict line: the result of one judging line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerdictEvent {
    pub step: StepRef,
    /// A planned line inside a scope that was never entered. `step` names its open owner.
    pub unrun: Option<UnrunPlan>,
    pub mode: Mode,
    /// Record version 6 (ADR 0067): the place of a line of an ordered expectation, from 1 (its
    /// head line is 1). Only with the mode [`Mode::Expect`].
    pub ordinal: Option<u32>,
    /// The judgment interval of the window. `None` outside a window.
    pub window: Option<TimeSpan>,
    pub evidence: Option<TimeInterval>,
    /// Present exactly when `window` or `evidence` is.
    pub clock: Option<ClockName>,
    pub value: Option<LineValue>,
    pub origin: Option<Origin>,
    /// Record version 5 (ADR 0059): the inputs of the computed value the line judged, present
    /// exactly when `origin` is [`Origin::Computed`]; an empty list when it rests on no input
    /// with an origin.
    pub computed_from: Option<Vec<crate::version5::ComputedInput>>,
    pub samples: u32,
    /// The longest distance between samples, in ns. `None` when no sample exists and outside
    /// a window.
    pub gap: Option<u64>,
    /// Record version 6 (ADR 0067): how far the request of an end read came after the slot's
    /// nominal end, in ns (0 included). Only with the mode [`Mode::ExpectAtEnd`].
    pub read_late: Option<u64>,
    /// Record version 7 (ADR 0061 decision 8): the basis of the aggregate reading's sample the
    /// line judged.
    pub basis: Option<Basis>,
    pub verdict: Verdict,
    /// The `for` length of a held condition, in ns.
    pub hold: Option<u64>,
    /// The watermark on the run clock when the line was decided: event observers only.
    pub through: Option<Nanos>,
    pub notes: Vec<VerdictNote>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnrunPlan {
    pub planned_step: StepRef,
    pub blocked_by: StepRef,
}

/// What the adapter said about one channel when it was made safe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeChannelLine {
    pub channel: String,
    /// `None` when the reply did not say.
    pub commanded: Option<bool>,
    pub reason: Option<Detail>,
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
    /// Record version 7: the answers to the session entries of the stored plan, in its order.
    /// Empty when it had none.
    pub sessions: Vec<SafeSessionLine>,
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
    /// The adapter's reason for not commanding, kept even if the final state is unknown.
    pub reason: Option<Detail>,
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
    /// What the subscription receives: the event reading it subscribes, or the type's stream a
    /// `start` started (`s3_cycle`'s `bus.log`, `hbs_engine.md` 16.1). The items of a stream
    /// are read against the reading the stream records.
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
    /// The instant the message carries, on the run clock: on a simulated run the answer of the
    /// `sim.advance` it came under, under any other exchange the engine's now (the `at` of
    /// `Input::Stream`, `hbs_engine.md` 16.1, S2-C decisions 39 item 6). Not the instant before
    /// the exchange.
    pub at: Nanos,
    pub clock: ClockName,
    pub items: Vec<StreamItemLine>,
    /// The watermark the message carried. `None` when it carried none.
    pub through: Option<LineThrough>,
    /// Unknown message-level members, kept with exact JSON text in received order.
    pub unknown_fields: Vec<UnknownMember>,
}

/// The watermark of an `event` line: the `through_ns` and `clock` of its message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineThrough {
    /// The host understood it and handed it to the engine as received, whatever known clock it
    /// is on (B15). Which of them the engine uses is B16's.
    Understood { ns: Nanos, clock: ClockName },
    /// The host did not hand it to the engine as a watermark but as this value of
    /// `StreamBatch::through` (`hbs_cli.md` 21.3, item 5; `hbs_engine.md` 16.1): its
    /// clock is a spelling this version does not know, or the message holds a member this
    /// version does not know at message level (every item of such a line is raw). It is
    /// recorded and not used (B16): the nanoseconds and the clock's text as received.
    Raw { ns: Nanos, clock: String },
}

/// What a `let` took its value from (one of the members `reading`, `command` and `from`).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LetSource {
    /// `let x = role.reading`, outside or in a window: a reading of a role (`reading`).
    Reading { role: Name, reading: Name },
    /// Record version 2 (FR-FNA-25): `let x = call …`, one declared output of a code command
    /// (`command`): the command's id as its `command_value` lines spell it, and the output.
    Command { command: String, output: Name },
    /// Record version 2 (FR-FNA-25): `let y = $x`, the value of another name (`from`, the name
    /// without `$`).
    From(Name),
}

/// A `let` line: the value a `let` got, and where it took it from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LetEvent {
    pub step: StepRef,
    /// The name the value is bound to.
    pub name: Name,
    pub source: LetSource,
    pub value: LineValue,
    /// The origin of the value: always present with a reading and a command output; with a
    /// copied name the origin that name holds, absent when it holds none (a loop variable, whose
    /// values the plan wrote).
    pub origin: Option<Origin>,
    /// Record version 5 (ADR 0059): the inputs of a computed value, present exactly when
    /// `origin` is [`Origin::Computed`] (a copied name carries those of the name it copies). A
    /// computed value has no device time: such a line has no `evidence` and no `clock`.
    pub computed_from: Option<Vec<crate::version5::ComputedInput>>,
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
    /// Record version 7 (ADR 0061): new arguments of a running session.
    Update,
    /// Record version 7 (ADR 0061): the end of a session the engine learned without asking: the
    /// adapter's event, or a lost connection ([`ResourceOutcome::Unknown`]).
    Ended,
}

spellings!(ResourceOp {
    Start => "start",
    Stop => "stop",
    Attach => "attach",
    Update => "update",
    Ended => "ended",
});

/// How a `resource` line ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceOutcome {
    Done,
    /// The handle was never started: its `start` did not end `done`.
    NotStarted,
    Failed,
    /// Record version 7, a session's call: the device answered with a refusal.
    DeviceRejected,
    /// Record version 7, a session's call: the adapter refused before the device was touched.
    AdapterRejected,
    /// Record version 7, a session's call or end: nobody knows how it ended.
    Unknown,
    /// Record version 7, a session's call: the request did not reach the device.
    NotSent,
    /// Record version 7, a session's call: the guard refused it ([`SessionPart::refusal`]).
    ///
    /// [`SessionPart::refusal`]: crate::version7::SessionPart::refusal
    Refused,
}

spellings!(ResourceOutcome {
    Done => "done",
    NotStarted => "not_started",
    Failed => "failed",
    DeviceRejected => "device_rejected",
    AdapterRejected => "adapter_rejected",
    Unknown => "unknown",
    NotSent => "not_sent",
    Refused => "refused",
});

/// A `resource` line: `start`, `update`, `stop` or `attach` of a handle, or the end of its session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceEvent {
    /// The line that asked for it. `None` for a release by the engine and for a session's end.
    pub step: Option<StepRef>,
    pub op: ResourceOp,
    pub handle: Name,
    /// The role and the stream a `start` started (`start bus.log as trace`: `bus`, `log`).
    pub reading: Option<(Name, Name)>,
    /// Record version 7 (ADR 0061): what the line says of the handle's session. `None` for a
    /// stream's handle, and for a `stop` or `attach` of a handle that was never started.
    pub session: Option<Box<SessionPart>>,
    pub outcome: ResourceOutcome,
    /// The engine released the handle at the end of a scope.
    pub engine_release: bool,
    /// The attachment file, relative to the run folder, with a stream's `attach` only.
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
    Arm(ArmEvent),
    Pause(PauseEvent),
    Ladder(LadderEvent),
    Connection(ConnectionEvent),
    ControlLost(ControlLostEvent),
    JournalFailure(JournalFailureEvent),
    NodeError(NodeErrorEvent),
    CommandValue(CommandValue),
    Manual(ManualEvent),
    /// Record version 2: a person's stop the engine accepted.
    Stop(StopEvent),
    /// Record version 2: a selected test that did not run because of the run's end.
    NotRun(NotRunEvent),
    /// Record version 3 (FX-END): the run's end that has no line of its own.
    RunEnd(RunEndEvent),
    /// Record version 4 (FX-ASK1): an `ask` line, the question and its answer. The verdict
    /// line of mode `ask` follows it.
    Ask(crate::PersonEvent),
    /// Record version 4 (FX-ASK1): an `operator` line, the instruction and its answer.
    Operator(crate::PersonEvent),
    /// Record version 5 (ADR 0058): a test whose verdict the run suite's stop policy names
    /// ended; the suite's selected tests after it are not run.
    SuiteStop(crate::version5::SuiteStopEvent),
    /// Record version 6 (ADR 0067): a step's slot ended. It stands after the slot's verdict
    /// lines and right before the step's `leave`.
    Slot(crate::version6::SlotEvent),
    /// Record version 7 (ADR 0061): what became of one declared artifact of one call.
    Artifact(ArtifactEvent),
}

/// A session request has no authored step. Each outcome appends a new line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualOutcome {
    Requested,
    Issued {
        outcome: LineOutcome,
        detail: Option<Detail>,
    },
    Refused(RefusalError),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManualMember {
    Read(Name),
    Verb(Name),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManualEvent {
    pub session: u64,
    pub revision: u64,
    pub halted_token: Option<u64>,
    pub role: Name,
    pub member: ManualMember,
    pub args: Vec<(Name, LineValue)>,
    pub effect: EffectClass,
    pub below_min: Vec<LineLimitNote>,
    pub at: Nanos,
    pub clock: ClockName,
    pub outcome: ManualOutcome,
}
impl ManualEvent {
    pub fn is_intervention(&self) -> bool {
        matches!(self.member, ManualMember::Verb(_))
            && self.effect != EffectClass::Observe
            && matches!(self.outcome, ManualOutcome::Requested)
    }
}
/// A typed result or a pack-authored note. Only a result carries a reported origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandValue {
    pub step: StepRef,
    pub command: String,
    pub label: String,
    pub value: LineValue,
    pub origin: Option<Origin>,
    /// Record version 5 (ADR 0059): the inputs of a computed result, present exactly when
    /// `origin` is [`Origin::Computed`]; `at` is then when the engine took the result.
    pub from: Option<Vec<crate::version5::ComputedInput>>,
    pub at: Nanos,
    pub clock: ClockName,
}

/// One record line: its number, the source it carries and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// The line's number, from 0 without a gap. The writer assigns it.
    pub n: u64,
    /// The header's target. The writer stamps it.
    pub source: Source,
    /// Record version 7 (ADR 0062): how many places of the line's texts the host masked, 1 or
    /// more. `None`: none.
    pub redacted: Option<u64>,
    pub body: EventBody,
}

impl EventBody {
    /// The recorded change of an adapter connection, including its original diagnostic.
    pub fn connection_event(&self) -> Option<&ConnectionEvent> {
        match self {
            Self::Connection(event) => Some(event),
            _ => None,
        }
    }
}
