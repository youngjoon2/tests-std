//! Engine control over parent stdio (contract 33c, `hbs_wire.md` 25).
//! Progress is a coalesced position, never a verdict. A start is never retried.

mod bench;
pub use crate::discovery::{
    CANDIDATES_MAX, DiscoveryCandidate, DiscoveryHint, DiscoveryQuery, DiscoveryResult,
};
pub use bench::*;
mod shapes;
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

spelling_table!(Method, 24, {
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
    IssuePermit => "bench.permit",
    BenchChanged => "bench.changed",
    DebugStart => "run.debug_start",
    DebugControl => "run.debug_control",
    DebugChanged => "run.debug_changed",
    Manual => "bench.manual",
    MonitorChanged => "bench.monitor",
    Observe => "bench.observe",
    ManagePack => "pack.manage",
});

impl Method {
    pub fn direction(&self) -> Direction {
        match self {
            Self::Progress
            | Self::Finished
            | Self::BenchChanged
            | Self::DebugChanged
            | Self::MonitorChanged => Direction::EngineToClient,
            _ => Direction::ClientToEngine,
        }
    }

    pub fn kind(&self) -> MessageKind {
        match self {
            Self::Heartbeat
            | Self::Progress
            | Self::Credit
            | Self::Finished
            | Self::BenchChanged
            | Self::DebugChanged
            | Self::MonitorChanged => MessageKind::Notification,
            _ => MessageKind::Request,
        }
    }

    pub fn class(&self) -> MessageClass {
        match self {
            Self::Stop | Self::MakeSafe | Self::CloseBench => MessageClass::Urgent,
            Self::Heartbeat | Self::Credit => MessageClass::Flow,
            _ => MessageClass::Normal,
        }
    }
}

mod packs;
pub use packs::*;
spelling_table!(Target, 2, {Simulated => "simulated", Bench => "bench"});
spelling_table!(EvidenceKind, 59, {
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
});
spelling_table!(EvidenceSource, 8, {
    ManualSession => "manual_session",
    BenchFile => "bench_file",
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
spelling_table!(FrameKind, 3, {Test => "test", Group => "group", Step => "step"});
spelling_table!(StartKind, 2, {Started => "started", NotStarted => "not_started"});
spelling_table!(RefusalKind, 4, {
    DigestMismatch => "digest_mismatch", Usage => "usage", Load => "load", Busy => "busy",
});
spelling_table!(ErrorKind, 7, {
    NotSent => "not_sent", OutcomeUnknown => "outcome_unknown", Io => "io",
    Unsupported => "unsupported", ProtocolMismatch => "protocol_mismatch",
    InvalidRequest => "invalid_request", Busy => "busy",
});

impl ErrorKind {
    /// Codes 101..107 distinguish the control table from device errors 1..6.
    pub fn code(&self) -> i64 {
        match self {
            Self::NotSent => 101,
            Self::OutcomeUnknown => 102,
            Self::Io => 103,
            Self::Unsupported => 104,
            Self::ProtocolMismatch => 105,
            Self::InvalidRequest => 106,
            Self::Busy => 107,
        }
    }
}

/// Exact mask paths, relative to the message body. Only the listed message shapes apply.
pub const MASKED_TRANSCRIPT_FIELDS: [&str; 11] = [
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
