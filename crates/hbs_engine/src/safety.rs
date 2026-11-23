//! Address-free values of contract 32a. IO owners translate their results into these values;
//! none of them is an arming token or a permission to bypass the guard.

use hbs_bench::{IdentityState, ReportedIdentity};
use hbs_catalog::PackState;
use hbs_record::{CapabilityVerification, ControlLoss, JobCheck, SafePlanLine};
use hbs_schema::{Detail, Digest, Name, Nanos, TimeSpan};

use crate::{CallSerial, ExchangeOutcome, OpenedRole, Outstanding};

/// Bounds the independent safety ladders and their pending exchanges.
pub const MAX_CONNECTIONS: usize = 16;
/// Matches contract 33a's finite kick lane. Refuse arming rather than drop a device's kick.
pub const MAX_KICK_DEVICES_PER_CONNECTION: usize = 8;
/// Five minutes of unattended arming; profiles may only shorten this ceiling.
pub const IDLE_LIMIT_MS: u64 = 300_000;
/// A paused test may retain power for at most one minute without explicit keep.
pub const PAUSE_LIMIT_MS: u64 = 60_000;
/// One second to cooperate after cancellation; a declared longer call grace still applies.
pub const T1_MS: u64 = 1_000;
/// Five seconds for the second safety attempt; declared longer bounds take precedence.
pub const T2_MS: u64 = 5_000;
/// Each scope's teardown is bounded even if all individual calls keep completing.
pub const TEARDOWN_LIMIT_MS: u64 = 10_000;
/// Kick four times per second; a stalled engine stops producing these effects.
pub const KICK_PERIOD_MS: u64 = 250;
/// Requested device watchdog duration (decision 30). Not a user setting.
pub const WATCHDOG_PERIOD: Nanos = Nanos(2_000_000_000);
/// Accepted device watchdog duration is between four kicks and the requested duration.
pub const WATCHDOG_MIN_PERIOD: Nanos = Nanos(1_000_000_000);

/// A connection already opened by the host. No executable, port, address or transport is
/// accepted here. The runtime's timing declarations are optional, never replaced by zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionConnection {
    pub name: Name,
    pub request_deadline_ms: u64,
    pub eof_finish_ms: Option<u64>,
    pub latency_bound_ms: Option<u64>,
    /// Host-verified product runtime using the common monotonic counter, not a peer claim.
    pub common_counter: bool,
    pub job: JobCheck,
}

/// The single endpoint of a stage-three device, checked against the complete open reply
/// and the endpoint names used by its wiring. Both bench and rehearsal sessions use this type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEndpoint(Name);

impl SessionEndpoint {
    pub fn resolve(device: &Name, reported: &[&str], wired: &[&str]) -> Result<Self, Detail> {
        if let [only] = reported
            && wired.iter().all(|endpoint| endpoint == only)
            && let Some(name) = Name::new(only)
        {
            return Ok(Self(name));
        }
        Err(crate::session::reason(
            "endpoint_mismatch",
            format!(
                "장비 {}의 끝점: 열기 [{}], 배선 [{}]",
                device.as_str(),
                reported.join(", "),
                wired.join(", ")
            ),
        ))
    }

    pub fn name(&self) -> &Name {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionDevice {
    pub name: Name,
    pub connection: Name,
    pub endpoint: SessionEndpoint,
    pub roles: Vec<OpenedRole>,
    pub expected: Vec<(Name, String)>,
    pub reported: ReportedIdentity,
    /// Groups the selected driver declares. Reported groups outside this set confer nothing.
    pub declared_groups: Vec<Name>,
    pub pack_state: PackState,
    /// Effective evidence for the current pack digest, supplied by the host.
    pub verification: Vec<CapabilityVerification>,
    pub protection_readback: bool,
}

/// A read-only copy of the checks the engine can derive before the human decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtectionPreview {
    pub role: Name,
    pub verb: Name,
    pub requested: Vec<(Name, hbs_schema::Value)>,
    pub readback: Option<Name>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchDevicePreview {
    pub device: Name,
    pub stored: bool,
    pub worst_safe_ms: Result<u64, Detail>,
    pub unreadable_protection: bool,
    pub unverified_safety: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchArmPreview {
    pub devices: Vec<BenchDevicePreview>,
    pub desired: Result<Vec<ProtectionPreview>, Detail>,
    pub order: Vec<Name>,
    pub pause_limit: Nanos,
    pub idle_limit: Nanos,
}

/// The host supplies names and opened values, never a bench document or an address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionDescription {
    pub bench: Name,
    pub profile: Name,
    pub fingerprint: Digest,
    pub test_bundle: Option<Digest>,
    pub connections: Vec<SessionConnection>,
    pub devices: Vec<SessionDevice>,
}

/// Preserve the report as well as the comparison result: absent, unreadable and missing keys
/// are different evidence even when identity_state returns the same mismatch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionIdentity {
    pub device: Name,
    pub state: IdentityState,
    pub reported: ReportedIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitBinding {
    pub fingerprint: Digest,
    pub bench: Name,
    pub profile: Name,
    pub identities: Vec<SessionIdentity>,
    pub test_bundle: Option<Digest>,
}

/// A value read by the host. The engine checks every binding and expiration; possession of
/// this struct alone grants no authority. Stage 3 has no product permit issuer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionPermit {
    pub name: Name,
    pub binding: PermitBinding,
    pub expires_utc: i64,
    pub without_watchdog: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmRequest {
    pub human_requested: bool,
    pub permit: Option<SessionPermit>,
    pub fingerprint: Digest,
    pub utc_seconds: i64,
    /// Explicit per-device acknowledgments, never inferred from the permit.
    pub approve_unreadable_protection: Vec<Name>,
    pub approve_unverified_safety: Vec<Name>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionControl {
    Stop,
    Safety,
    Pause,
    Resume,
    KeepArmed,
    KeepPaused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleEvent {
    Interrupt,
    Break,
    Close,
    Logoff,
    Shutdown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invalidation {
    Reconnected,
    RemoteLocalChanged,
    Tripped,
    UsbReattached,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionFailure {
    Closed,
    Unresponsive,
}

/// A journal operation is correlated independently of device call numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JournalSerial(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionChannel {
    pub device: Name,
    pub endpoint: Name,
    pub role: Name,
    pub channel: String,
}

/// Channel subset of the exact adapter plan. Entries retain their order within the
/// round. Their absolute start delays order rounds across devices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalPlan {
    pub type_id: hbs_schema::TypeId,
    pub position: Option<Name>,
    pub revision: u64,
    pub entries: Vec<(usize, SafePlanLine)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalIntent {
    Energize(JournalPlan),
    ImageChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalSettlement {
    Confirmed,
    Commanded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalChange {
    Intend(JournalIntent),
    Settle(JournalSettlement),
    ImageCompleted,
}

/// The per-channel reply including its reason (33b). Missing knowledge stays absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionSafeResult {
    pub channel: String,
    pub commanded: Option<bool>,
    pub reason: Option<Detail>,
}

/// Session facts and control requests. Session-only facts cannot turn a simulator into an
/// armed session. This enum has no feature-dependent variant.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafetyInput {
    PlanStored {
        now: Nanos,
        device: Name,
        revision: u64,
        outcome: ExchangeOutcome,
    },
    Safed {
        device: Name,
        outcome: ExchangeOutcome,
        channels: Vec<SessionSafeResult>,
        at: TimeSpan,
    },
    SessionOpened {
        now: Nanos,
        session: SessionDescription,
    },
    Arm {
        now: Nanos,
        request: ArmRequest,
    },
    Control {
        now: Nanos,
        control: SessionControl,
    },
    ControlLost {
        now: Nanos,
        reason: ControlLoss,
    },
    Console {
        now: Nanos,
        event: ConsoleEvent,
    },
    Suspend {
        now: Nanos,
    },
    RecordFailed {
        now: Nanos,
        detail: Detail,
    },
    Wake {
        now: Nanos,
    },
    ConnectionFailed {
        now: Nanos,
        connection: Name,
        failure: ConnectionFailure,
        outstanding: Outstanding,
        detail: Detail,
    },
    AdapterEnded {
        now: Nanos,
        connection: Name,
        outcome: ExchangeOutcome,
    },
    Restarted {
        now: Nanos,
        connection: Name,
        outcome: ExchangeOutcome,
        /// Reopened devices, only on success. Still safe-only; never automatically armed.
        devices: Vec<SessionDevice>,
    },
    Invalidated {
        now: Nanos,
        device: Name,
        reason: Invalidation,
    },
    FingerprintChanged {
        now: Nanos,
        fingerprint: Digest,
    },
    KickRejected {
        now: Nanos,
        device: Name,
        detail: Detail,
    },
    HealthResult {
        device: Name,
        outcome: ExchangeOutcome,
        /// None when the reply cannot state health. Not false and not success.
        healthy: Option<bool>,
        detail: Option<Detail>,
        at: TimeSpan,
    },
    JournalResult {
        serial: JournalSerial,
        now: Nanos,
        result: Result<(), Detail>,
    },
}

/// Host work. Only Engine/guard can issue a CheckedCall; these variants do not smuggle raw
/// device verbs around that boundary. Kick and cancel are protocol control, not invoke.
#[non_exhaustive]
#[derive(Debug, PartialEq, Eq)]
pub enum SafetyEffect {
    StorePlan {
        device: Name,
        revision: u64,
        entries: Vec<SafePlanLine>,
    },
    Safe {
        device: Name,
        /// Remaining round delay/grace plus the bounded safety exchange interval.
        deadline_ms: u64,
    },
    Cancel {
        connection: Name,
        serial: CallSerial,
    },
    /// The simulator has one port and no arming-session connection name.
    CancelSimulator {
        serial: CallSerial,
    },
    WakeAt {
        at: Nanos,
    },
    EndAdapter {
        connection: Name,
    },
    RestartSafeOnly {
        connection: Name,
    },
    Health {
        device: Name,
    },
    Kick {
        device: Name,
    },
    Journal {
        serial: JournalSerial,
        channel: SessionChannel,
        change: JournalChange,
    },
}
