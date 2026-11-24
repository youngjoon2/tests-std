//! Contract 53: record data and spellings. These values confer no permission to arm.
//! Execution, identity comparison and device safety remain the engine/bench contracts.

use crate::LineValue;
use crate::spelling::spellings;
use hbs_schema::{ClockName, Detail, Digest, Name, Nanos, StepRef};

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
}

spellings!(ConnectionAction {
    Unresponsive => "unresponsive", Lost => "lost", Restarted => "restarted",
    RestartFailed => "restart_failed",
});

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
}

spellings!(ControlLoss {
    Eof => "eof", HeartbeatExpired => "heartbeat_expired", OutputFailed => "output_failed",
});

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
}

spellings!(NodePhase { Command => "command", Wait => "wait", Repeat => "repeat", ForEach => "for_each", Teardown => "teardown" });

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
