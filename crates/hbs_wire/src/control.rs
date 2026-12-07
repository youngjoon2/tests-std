//! Engine control over parent stdio (contract 33c, `hbs_wire.md` 25).
//! Progress is a coalesced position, never a verdict. A start is never retried.

mod bench;
pub use crate::discovery::{
    CANDIDATES_MAX, DiscoveryCandidate, DiscoveryHint, DiscoveryIssue, DiscoveryQuery,
    DiscoveryResult,
};
pub use bench::*;
mod shapes;
/// Who started a run, the value of a start's `requested_by` (contract 59, 8): the record's types,
/// as `PersonReply` is the record's answer.
pub use hbs_record::started_by::{AgentApproval, AgentName, StartedBy};
pub use shapes::*;

use crate::WireError;
use crate::device::{MessageClass, MessageKind};

/// Independent of the device protocol version, even while both have the value one.
pub const CONTROL_PROTOCOL: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    ClientToEngine,
    EngineToClient,
}

macro_rules! spelling_table {
    ($name:ident, $count:expr, {$($variant:ident => $text:literal),+ $(,)?}) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {$($variant),+}

        impl $name {
            pub const ALL: [Self; $count] = [$(Self::$variant),+];

            pub fn as_str(&self) -> &'static str {
                match self {$(Self::$variant => $text),+}
            }

            pub fn parse(text: &str) -> Option<Self> {
                Self::ALL.into_iter().find(|value| value.as_str() == text)
            }
        }
    };
}

spelling_table!(Method, 33, {
    Initialize => "engine.initialize",
    Start => "run.start",
    Stop => "run.stop",
    Heartbeat => "engine.heartbeat",
    Progress => "run.progress",
    Credit => "run.credit",
    Finished => "run.finished",
    Shutdown => "engine.shutdown",
    Discover => "bench.discover",
    Inspect => "bench.preflight",
    Connect => "bench.connect",
    Arm => "bench.arm",
    Keep => "bench.keep",
    MakeSafe => "bench.safe",
    CloseBench => "bench.close",
    // FX-SAFE (FR-GAP-12): the channels this PC's energization ledger holds for a bench
    // file's addresses, made safe without a bench connection (`hbs safe --bench`).
    Recover => "bench.recover",
    IssuePermit => "bench.permit",
    BenchChanged => "bench.changed",
    DebugStart => "run.debug_start",
    DebugControl => "run.debug_control",
    DebugChanged => "run.debug_changed",
    Manual => "bench.manual",
    MonitorChanged => "bench.monitor",
    MonitorCredit => "bench.monitor_credit",
    Observe => "bench.observe",
    ManagePack => "pack.manage",
    // FX-SIMMON: the monitor of a simulation run whose start asked for it (`monitor`), and
    // its credit. The bench connection's pair above is unchanged.
    RunMonitorChanged => "run.monitor",
    RunMonitorCredit => "run.monitor_credit",
    // FX-LIVE (fix round 1, F2): a halt's new inspection, at the same token, when what the engine
    // holds changed while it is held (a manual call or read).
    DebugInspection => "run.debug_inspection",
    // FX-ASK2: a person line the engine asks the client's person, that person's answer, and the
    // end of the asking.
    PersonAsked => "run.person_asked",
    PersonAnswer => "run.person_answer",
    PersonEnded => "run.person_ended",
    // UXR-C4 (package UXR-W3I): this PC's unattended permits listed, and one revoked by a person.
    PermitManage => "permit.manage",
});

impl Method {
    pub fn direction(&self) -> Direction {
        match self {
            Self::Progress
            | Self::Finished
            | Self::BenchChanged
            | Self::DebugChanged
            | Self::DebugInspection
            | Self::PersonAsked
            | Self::PersonEnded
            | Self::MonitorChanged
            | Self::RunMonitorChanged => Direction::EngineToClient,
            _ => Direction::ClientToEngine,
        }
    }

    pub fn kind(&self) -> MessageKind {
        match self {
            Self::Heartbeat
            | Self::Progress
            | Self::Credit
            | Self::MonitorCredit
            | Self::RunMonitorCredit
            | Self::Finished
            | Self::BenchChanged
            | Self::DebugChanged
            | Self::DebugInspection
            | Self::PersonAsked
            | Self::PersonEnded
            | Self::MonitorChanged
            | Self::RunMonitorChanged => MessageKind::Notification,
            _ => MessageKind::Request,
        }
    }

    pub fn class(&self) -> MessageClass {
        match self {
            Self::Stop | Self::MakeSafe | Self::CloseBench | Self::Recover => MessageClass::Urgent,
            Self::Heartbeat | Self::Credit | Self::MonitorCredit | Self::RunMonitorCredit => {
                MessageClass::Flow
            }
            _ => MessageClass::Normal,
        }
    }
}

mod packs;
pub use packs::*;
mod permits;
pub use permits::*;
spelling_table!(Target, 2, {Simulated => "simulated", Bench => "bench"});
// P2-C (ADR 0057): `no_address`, a device neither bench layer gives an address.
spelling_table!(EvidenceAbsence, 3, {
    FileMissing => "file_missing",
    FileUnreadable => "file_unreadable",
    NoAddress => "no_address",
});
spelling_table!(EvidenceKind, 60, {
    BenchName => "bench_name",
    ProfileName => "profile_name",
    DeclaredIdle => "declared_idle",
    DeclaredPause => "declared_pause",
    Unguarded => "unguarded",
    RoleType => "role_type",
    Feeds => "feeds",
    Switches => "switches",
    SafePosition => "safe_position",
    RoleLimit => "role_limit",
    FlashRegion => "flash_region",
    ProfileValue => "profile_value",
    DeclaredOrder => "declared_order",
    Image => "image",
    Driver => "driver",
    PackVersion => "pack_version",
    OpenEffects => "open_effects",
    PackTrust => "pack_trust",
    Address => "address",
    IdentityField => "identity_field",
    Wiring => "wiring",
    OpenSent => "open_sent",
    OpenReceived => "open_received",
    ControlLine => "control_line",
    Groups => "groups",
    IdentityRaw => "identity_raw",
    ProtectionReadback => "protection_readback",
    RatingMin => "rating_min",
    RatingMax => "rating_max",
    Verification => "verification",
    DeadlineMs => "deadline_ms",
    T1Ms => "t1_ms",
    T2Ms => "t2_ms",
    EofDeadlineMs => "eof_deadline_ms",
    LatencyMs => "latency_ms",
    InJob => "in_job",
    KillOnClose => "kill_on_close",
    Breakaway => "breakaway",
    EffectiveOrder => "effective_order",
    PauseNs => "pause_ns",
    IdleNs => "idle_ns",
    PlanStored => "plan_stored",
    WorstSafeMs => "worst_safe_ms",
    HardwareProtection => "hardware_protection",
    SoftwareOnly => "software_only",
    ProtectionRequest => "protection_request",
    ReadbackMember => "readback_member",
    ArmingCall => "arming_call",
    CallResult => "call_result",
    CallValue => "call_value",
    SafeRevision => "safe_revision",
    SafeOutcome => "safe_outcome",
    SafeTarget => "safe_target",
    DelayMs => "delay_ms",
    GraceMs => "grace_ms",
    ConnectionFact => "connection_fact",
    DeviceFact => "device_fact",
    ChannelFact => "channel_fact",
    AdapterVersion => "adapter_version",
    FirstExchangeFailure => "first_exchange_failure",
});
spelling_table!(EvidenceSource, 9, {
    ManualSession => "manual_session",
    BenchFile => "bench_file",
    // P2-C (ADR 0057): a value the bench's local layer wrote.
    BenchLocal => "bench_local",
    Profile => "profile",
    DriverDeclaration => "driver_declaration",
    Engine => "engine",
    BenchDriver => "bench_driver",
    File => "file",
    HostRecord => "host_record",
});
spelling_table!(BenchPhase, 8, {
    Disarmed => "disarmed",
    Armed => "armed",
    Running => "running",
    Paused => "paused",
    MakingSafe => "making_safe",
    SafeConfirmed => "safe_confirmed",
    SafeCommanded => "safe_commanded",
    SafeUnconfirmed => "safe_unconfirmed",
});

spelling_table!(DevicePhase, 7, {
    Disconnected => "disconnected",
    Connecting => "connecting",
    Connected => "connected",
    Mismatch => "identity_mismatch",
    Unverified => "identity_unverifiable",
    NoResponse => "unresponsive",
    Unknown => "unknown",
});

spelling_table!(DeviceIdentity, 4, {
    Matched => "matched",
    Undeclared => "not_declared",
    Unverifiable => "unverifiable",
    Mismatched => "mismatched",
});

spelling_table!(ChannelOutcome, 4, {
    Confirmed => "confirmed",
    Commanded => "commanded",
    Failed => "failed",
    Unknown => "unknown",
});
spelling_table!(DiscoveryIssueKind, 16, {
    TransportMissing => "transport_missing",
    TransportMismatch => "transport_mismatch",
    TransportUnknown => "transport_unknown",
    UsbIdentity => "usb_identity",
    SerialForm => "serial_form",
    ComNumberRange => "com_number_range",
    TcpForm => "tcp_form",
    HostName => "host_name",
    Ipv6Host => "ipv6_host",
    HostForm => "host_form",
    Ipv4Form => "ipv4_form",
    PortForm => "port_form",
    PortRange => "port_range",
    InterfaceOsError => "interface_os_error",
    InterfaceProperty => "interface_property",
    InterfaceUnavailable => "interface_unavailable",
});
spelling_table!(FrameKind, 3, {Test => "test", Group => "group", Step => "step"});
spelling_table!(StartKind, 2, {Started => "started", NotStarted => "not_started"});
spelling_table!(RefusalKind, 4, {
    DigestMismatch => "digest_mismatch", Usage => "usage", Load => "load", Busy => "busy",
});
spelling_table!(ErrorKind, 21, {
    NotSent => "not_sent", OutcomeUnknown => "outcome_unknown", Io => "io",
    Unsupported => "unsupported", ProtocolMismatch => "protocol_mismatch",
    InvalidRequest => "invalid_request", Busy => "busy",
    ArmAuthorityMissing => "arm_authority_missing",
    IdentityMismatch => "identity_mismatch",
    PermitExpired => "permit_expired",
    PermitLifetimeExceeded => "permit_lifetime_exceeded",
    PermitBindingMismatch => "permit_binding_mismatch",
    PermitPlanUnfit => "permit_plan_unfit",
    FingerprintMismatch => "fingerprint_mismatch",
    DeviceApprovalMissing => "device_approval_missing",
    PackNotAllowed => "pack_not_allowed",
    SafePlanUnstored => "safe_plan_unstored",
    KickCapacity => "kick_capacity",
    PermitWatchdogMissing => "permit_watchdog_missing",
    SafetyBoundUnknown => "safety_bound_unknown",
    ProtectionUnconfirmed => "protection_unconfirmed",
});

impl ErrorKind {
    /// General control errors start at 101. Bench admission refusals start at 108.
    pub fn code(&self) -> i64 {
        match self {
            Self::NotSent => 101,
            Self::OutcomeUnknown => 102,
            Self::Io => 103,
            Self::Unsupported => 104,
            Self::ProtocolMismatch => 105,
            Self::InvalidRequest => 106,
            Self::Busy => 107,
            Self::ArmAuthorityMissing => 108,
            Self::IdentityMismatch => 109,
            Self::PermitExpired => 110,
            Self::PermitLifetimeExceeded => 111,
            Self::PermitBindingMismatch => 112,
            Self::PermitPlanUnfit => 113,
            Self::FingerprintMismatch => 114,
            Self::DeviceApprovalMissing => 115,
            Self::PackNotAllowed => 116,
            Self::SafePlanUnstored => 117,
            Self::KickCapacity => 118,
            Self::PermitWatchdogMissing => 119,
            Self::SafetyBoundUnknown => 120,
            Self::ProtectionUnconfirmed => 121,
        }
    }
}

/// Exact mask paths, relative to the message body. Only the listed message shapes apply.
pub const MASKED_TRANSCRIPT_FIELDS: [&str; 26] = [
    "client.version",
    "engine.version",
    "run",
    "started_utc",
    "directory",
    "tests[].path",
    "profile_chain[].path",
    "output_parent",
    "data.path",
    "data.run",
    "bench.path",
    // P2-C (ADR 0057): the bench's local layer, beside `bench.path`.
    "bench_local.path",
    "start.tests[].path",
    "start.profile_chain[].path",
    "start.output_parent",
    // P2-C (ADR 0058): the run suite file of a start, and of a debug start's inner start.
    "suite.path",
    "start.suite.path",
    // FX-START: the image overrides of a start.
    "images[].path",
    "start.images[].path",
    "idle.output_parent",
    "halted.run",
    "folder",
    "project",
    "interpreter",
    "revoke.interpreter",
    "grant.interpreter",
];

/// Replaces only the named variable values with `*`, preserving all remaining bytes.
/// Heartbeats are not recorded in reference transcripts.
pub fn mask_transcript_line(line: &str) -> Result<String, WireError> {
    crate::mask::control_line(line)
}

mod monitor;
pub use monitor::*;

mod debug;
pub use debug::*;

mod person;
pub use person::*;
