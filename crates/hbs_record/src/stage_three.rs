//! Contract 53: record data and spellings. These values confer no permission to arm.
//! Execution, identity comparison and device safety remain the engine/bench contracts.

use crate::LineValue;
use crate::spelling::spellings;
use hbs_schema::{ClockName, Detail, Digest, Name, Nanos, NotEvaluatedReason, StepRef};

/// Includes header and tail. A finite ceiling also bounds a streaming fold's result.
pub const MAX_RECORD_LINES: u64 = 1_000_000;
/// Maximum on-disk bytes for a record or attachment line, including the terminating LF.
pub const MAX_RECORD_LINE_BYTES: usize = 4 * 1024 * 1024;

/// Stage 3 has no real-device verification level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerificationLevel {
    Declared,
    SelfSimulated,
}

impl VerificationLevel {
    pub const ALL: [Self; 2] = [Self::Declared, Self::SelfSimulated];
}

spellings!(VerificationLevel {
    Declared => "declared",
    SelfSimulated => "self_simulated",
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Capability {
    Base,
    Group(Name),
    SafetyEof,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityVerification {
    pub capability: Capability,
    pub level: VerificationLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunFlag {
    Debug,
    ManualIntervention,
    DevelopmentPack,
}

spellings!(RunFlag { Debug => "debug", ManualIntervention => "manual_intervention", DevelopmentPack => "development_pack" });

/// What the host observed about the immediate containing Job. An error stays an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobCheck {
    pub connection: String,
    pub in_job: Result<bool, String>,
    pub kill_on_close: Result<bool, String>,
    pub breakaway: Result<bool, String>,
}

/// Present for rehearsal/bench sessions. Its absence in a simulated header means that
/// arming is inapplicable, preserving the bytes of the earlier simulation records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmingHeader {
    pub rehearsal: bool,
    pub permit: Option<String>,
    pub fingerprint: Digest,
    pub jobs: Vec<JobCheck>,
}

/// Only the recorded label. The authoritative state (including mismatch gaps) and its
/// computation remain hbs_bench::IdentityState / identity_state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityLabel {
    Matched,
    NotDeclared,
    Unverifiable,
    Mismatched,
}

spellings!(IdentityLabel {
    Matched => "matched",
    NotDeclared => "not_declared",
    Unverifiable => "unverifiable",
    Mismatched => "mismatched",
});

/// A lossless record projection of the report, not another identity comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentityReport {
    NoQuery,
    Absent,
    Unreadable { raw: String },
    Fields(Vec<(String, String)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceIdentity {
    pub device: String,
    pub state: IdentityLabel,
    pub expected: Vec<(Name, String)>,
    pub reported: IdentityReport,
    /// The layer of each of the device's bench values that has one (record version 5, ADR
    /// 0057). `None`: a header of a version before 5.
    pub layer: Option<crate::version5::DeviceLayers>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchHeader {
    pub devices: Vec<DeviceIdentity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmState {
    Armed,
    Refused,
    Disarmed,
    Kept,
}

spellings!(ArmState {
    Armed => "armed", Refused => "refused", Disarmed => "disarmed", Kept => "kept",
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevocationReason {
    FingerprintChanged,
    SafetyRequested,
    ConnectionLost,
    AdapterRestarted,
    IdleExpired,
    PauseExpired,
    Suspended,
}

spellings!(RevocationReason {
    FingerprintChanged => "fingerprint_changed",
    SafetyRequested => "safety_requested",
    ConnectionLost => "connection_lost",
    AdapterRestarted => "adapter_restarted",
    IdleExpired => "idle_expired",
    PauseExpired => "pause_expired",
    Suspended => "suspended",
});

/// Refusal details retain the engine's typed reason spelling and its original text. A
/// disarming reason uses RevocationReason; an armed line carries no fabricated reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmEvent {
    pub state: ArmState,
    pub reason: Option<Detail>,
    pub at: Nanos,
    pub clock: ClockName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseAction {
    Paused,
    Resumed,
    Kept,
}

spellings!(PauseAction { Paused => "paused", Resumed => "resumed", Kept => "kept" });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PauseEvent {
    pub action: PauseAction,
    pub at: Nanos,
    pub clock: ClockName,
    /// Deadline on the same clock. Resuming has none. A simulator held on its
    /// virtual clock can pause without a deadline; a bench pause and each keep require one.
    pub until: Option<Nanos>,
}

impl PauseEvent {
    pub fn requires_deadline(&self, source: hbs_schema::Source) -> bool {
        match self.action {
            PauseAction::Resumed => false,
            PauseAction::Kept => true,
            PauseAction::Paused => {
                source != hbs_schema::Source::Simulated || self.clock != ClockName::Virtual
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LadderStep {
    Cancel,
    WaitT1,
    EndAdapter,
    RestartSafeOnly,
    Safe,
    WaitT2,
    Unknown,
}

spellings!(LadderStep {
    Cancel => "cancel", WaitT1 => "wait_t1", EndAdapter => "end_adapter",
    RestartSafeOnly => "restart_safe_only", Safe => "safe", WaitT2 => "wait_t2",
    Unknown => "unknown",
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LadderEvent {
    pub connection: String,
    pub step: LadderStep,
    pub at: Nanos,
    pub clock: ClockName,
    pub deadline: Option<Nanos>,
    pub detail: Option<Detail>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionAction {
    Unresponsive,
    Lost,
    Restarted,
    RestartFailed,
    /// Record version 5 (ENG-LATE): the result of the ladder's safe-only restart came after the
    /// ladder closed the connection's channels unknown at that step's deadline, and it opened the
    /// connection. The engine sends it nothing and ends its adapter; the end states stay.
    RestartedLate,
    /// Record version 5 (ENG-LATE): that late result failed. The detail is its cause.
    RestartFailedLate,
    /// Record version 5 (ENG-LATE): the end of the connection's adapter was confirmed after the
    /// ladder closed its channels unknown (the ladder's own `end_adapter` answered late, or the
    /// engine ended an adapter a late restart opened).
    EndedLate,
    /// Record version 5 (ENG-LATE): such an end was not confirmed. The detail is its cause.
    EndFailedLate,
}

spellings!(ConnectionAction {
    Unresponsive => "unresponsive", Lost => "lost", Restarted => "restarted",
    RestartFailed => "restart_failed", RestartedLate => "restarted_late",
    RestartFailedLate => "restart_failed_late", EndedLate => "ended_late",
    EndFailedLate => "end_failed_late",
});

impl ConnectionAction {
    /// Whether this is a late result of the ladder (record version 5, ENG-LATE): a fact of the
    /// connection after the ladder closed its channels unknown.
    pub fn is_late(self) -> bool {
        matches!(
            self,
            Self::RestartedLate | Self::RestartFailedLate | Self::EndedLate | Self::EndFailedLate
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionEvent {
    pub connection: String,
    pub action: ConnectionAction,
    pub at: Nanos,
    pub clock: ClockName,
    pub detail: Option<Detail>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlLoss {
    Eof,
    HeartbeatExpired,
    OutputFailed,
    /// Record version 2 (FR-FNB-13): the control side sent a line the engine control cannot
    /// take (no JSON, a reply nothing asked for, a line over its bound). The control input was
    /// not closed. The diagnostic line names the same fault with its transport text.
    ProtocolFault,
}

spellings!(ControlLoss {
    Eof => "eof", HeartbeatExpired => "heartbeat_expired", OutputFailed => "output_failed",
    ProtocolFault => "protocol_fault",
});

/// Which of a person's stops the engine accepted (design 7, the end paths): the first goes on
/// to the cleanup after the current call, the second cancels it and skips the cleanup. A Stop
/// of a debug run and a Stop of a run are the same line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopKind {
    Stop,
    SecondStop,
}

spellings!(StopKind { Stop => "stop", SecondStop => "second_stop" });

/// Record version 2 (FR judgment D-1): a person asked the run to stop and the engine accepted
/// it. `step` is where the run was when the engine accepted it (the node of a setup, a body or
/// a teardown, or the test while its watches are being armed); absent outside them. The time is
/// the engine's on the record's clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopEvent {
    pub kind: StopKind,
    pub step: Option<StepRef>,
    pub at: Nanos,
    pub clock: ClockName,
}

/// The end of a run that came before its plan was over: why a selected test did not run (a
/// `not_run` line: the test is 미평가 with it), and why a test whose setup or body the end cut is
/// 중단 ([`crate::TestResult::cut_by`]). A reason, not a verdict word. The table grows with the
/// ends a run can have (FX-ENG4); a reader shows a spelling it does not know as such, with the
/// spelling. Record version 3 (FX-END): an end without a line of its own ([`has_own_line`]
/// is false) has its `run_end` line ([`RunEndEvent`]).
///
/// [`has_own_line`]: NotRunReason::has_own_line
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotRunReason {
    /// A person's stop (화면 글 「정지」/「Stop」).
    Stopped,
    /// A person's "make safe" (`SessionControl::Safety`, also a console closed): the run went
    /// to its safety sequence without the cleanup.
    SafetyRequested,
    /// The control side was lost (`control_lost` line).
    ControlLost,
    /// The port of the run or a connection of its session was lost (`fault` line `port_lost`).
    PortLost,
    /// The idle limit of the armed session expired.
    IdleExpired,
    /// The pause limit expired.
    PauseExpired,
    /// A safe plan the run needed was not stored.
    SafePlanUnstored,
    /// The host is suspending.
    Suspended,
    /// The identity read before a destructive call did not match the profile.
    IdentityMismatch,
    /// Another error the engine met that ended the run with its safety sequence (a failed write
    /// of the energize journal, a code command or a manual call that did not end, a connection
    /// that changed, an arming deadline): its cause is in the lines before.
    RunError,
    /// Record version 5 (ADR 0058): the run suite's stop policy stopped the suite after a test
    /// whose verdict it names; its line is `suite_stop`. It is no end of the run: the run goes on
    /// with its cleanup as a run that ran to its end, and it gives no exit code 2.
    SuiteStopped,
}

spellings!(NotRunReason {
    Stopped => "stopped",
    SafetyRequested => "safety_requested",
    ControlLost => "control_lost",
    PortLost => "port_lost",
    IdleExpired => "idle_expired",
    PauseExpired => "pause_expired",
    SafePlanUnstored => "safe_plan_unstored",
    Suspended => "suspended",
    IdentityMismatch => "identity_mismatch",
    RunError => "run_error",
    SuiteStopped => "suite_stopped",
});

impl NotRunReason {
    /// Whether the end has a line of its own in every record that says it: a person's stop
    /// (`stop`), a lost control side (`control_lost`), a lost port (`fault` `port_lost`), a run
    /// suite's stop (`suite_stop`, record version 5). Every other end is said by its `run_end`
    /// line (record version 3, FX-END).
    pub fn has_own_line(&self) -> bool {
        matches!(
            self,
            NotRunReason::Stopped
                | NotRunReason::ControlLost
                | NotRunReason::PortLost
                | NotRunReason::SuiteStopped
        )
    }

    /// The reason a judging line this end cut is not evaluated for, when nothing failed before
    /// it (FR judgment 96 on the FX-END request 3b, FX-ENG5): the end itself, with the same
    /// spelling. A person's stop is `stopped` (record version 2, FX-ENG2); every other end is of
    /// record version 3. `None` for a run suite's stop (ADR 0058): it stops the suite between two
    /// tests and cuts no line.
    pub fn cut_line(&self) -> Option<NotEvaluatedReason> {
        Some(match self {
            NotRunReason::SuiteStopped => return None,
            NotRunReason::Stopped => NotEvaluatedReason::Stopped,
            NotRunReason::SafetyRequested => NotEvaluatedReason::SafetyRequested,
            NotRunReason::ControlLost => NotEvaluatedReason::ControlLost,
            NotRunReason::PortLost => NotEvaluatedReason::PortLost,
            NotRunReason::IdleExpired => NotEvaluatedReason::IdleExpired,
            NotRunReason::PauseExpired => NotEvaluatedReason::PauseExpired,
            NotRunReason::SafePlanUnstored => NotEvaluatedReason::SafePlanUnstored,
            NotRunReason::Suspended => NotEvaluatedReason::Suspended,
            NotRunReason::IdentityMismatch => NotEvaluatedReason::IdentityMismatch,
            NotRunReason::RunError => NotEvaluatedReason::RunError,
        })
    }

    /// The end whose cut a not-evaluated line says ([`NotRunReason::cut_line`] backwards).
    /// `None` for a line a failure or an error before it stopped.
    pub fn of_cut_line(reason: NotEvaluatedReason) -> Option<NotRunReason> {
        match reason {
            NotEvaluatedReason::Stopped => Some(NotRunReason::Stopped),
            NotEvaluatedReason::SafetyRequested => Some(NotRunReason::SafetyRequested),
            NotEvaluatedReason::ControlLost => Some(NotRunReason::ControlLost),
            NotEvaluatedReason::PortLost => Some(NotRunReason::PortLost),
            NotEvaluatedReason::IdleExpired => Some(NotRunReason::IdleExpired),
            NotEvaluatedReason::PauseExpired => Some(NotRunReason::PauseExpired),
            NotEvaluatedReason::SafePlanUnstored => Some(NotRunReason::SafePlanUnstored),
            NotEvaluatedReason::Suspended => Some(NotRunReason::Suspended),
            NotEvaluatedReason::IdentityMismatch => Some(NotRunReason::IdentityMismatch),
            NotEvaluatedReason::RunError => Some(NotRunReason::RunError),
            // A failure or an error before the line (and no reason this build does not read).
            _ => None,
        }
    }
}

/// Record version 3 (FX-END, FR judgment 96 on the FX-ENG4 request 1): the end of the run that
/// has no line of its own ([`NotRunReason::has_own_line`] is false: a "make safe", an expired
/// limit, a suspend, an unstored safe plan, an identity mismatch, an error that ended the run),
/// as the engine accepted it. The same shape as a person's stop ([`StopEvent`]): `step` is where
/// the run was then (the node of a setup, a body or a teardown, or the test while its watches
/// are being armed), absent outside them; the time is the engine's on the record's clock. A line
/// for the run's first end (the tests it leaves unrun are `not_run` lines with its reason), and
/// one for each later end that skipped what was left of the run (FX-ENG5: a "make safe" during
/// the cleanup of a person's first stop); each end once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEndEvent {
    pub reason: NotRunReason,
    pub step: Option<StepRef>,
    pub at: Nanos,
    pub clock: ClockName,
}

/// Record version 2 (FR judgment D-1, FX-ENG4): a test the run selected that did not run, with
/// the end that came before it. The step is the test's (`[file, test:<k>]`), the title the one
/// its `enter` would have had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotRunEvent {
    pub step: StepRef,
    pub title: String,
    pub reason: NotRunReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseScope {
    Test,
    File,
}
spellings!(ReleaseScope { Test => "test", File => "file" });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlLostEvent {
    pub reason: ControlLoss,
    /// The interrupted plan position. Absent outside an active setup, body or teardown.
    pub step: Option<hbs_schema::StepRef>,
    pub engine_release: Option<ReleaseScope>,
    pub at: Nanos,
    pub clock: ClockName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalFailureEvent {
    pub device: String,
    pub detail: Detail,
    pub at: Nanos,
    pub clock: ClockName,
}

/// New detail spellings closing bundle-B limits 4 and 5. The existing open Detail shape
/// keeps these like every other reason; consumers must not branch on its human text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageThreeDetail {
    ReceivedMessageLost,
    EmptySubscription,
}

spellings!(StageThreeDetail {
    ReceivedMessageLost => "received_message_lost",
    EmptySubscription => "empty_subscription",
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodePhase {
    Command,
    Wait,
    Repeat,
    ForEach,
    Teardown,
    /// An `operator` line whose text the run could not show (record version 4, FX-ASK1).
    Operator,
}

spellings!(NodePhase { Command => "command", Wait => "wait", Repeat => "repeat", ForEach => "for_each", Teardown => "teardown", Operator => "operator" });

/// An error of a node without a verdict line. The step is the failing node itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeErrorEvent {
    pub step: StepRef,
    pub phase: NodePhase,
    pub cause: Detail,
    /// The value if it was available; no value is invented for an unbound expression.
    pub value: Option<LineValue>,
}

/// A member unknown at message level, in received order; not a second copy of the items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownMember {
    pub path: String,
    pub raw: String,
}
