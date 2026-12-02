//! Bench session requests and host observations (contract 37). All evidence belongs to
//! the host that reported it. Missing readbacks and unrecognized states are preserved.

use super::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, InputFile};
use crate::Known;

/// The `detail` of the refusal `invalid_request` of a bench input whose local layer is not the
/// one the engine reads at its own place: present or absent otherwise, at another place, or of
/// other bytes (P2-C, ADR 0057).
pub const BENCH_LOCAL_MISMATCH: &str = "bench_local_mismatch";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchFiles {
    pub bench: InputFile,
    /// The bench's local layer beside `bench` as the client read it (P2-C, ADR 0057). `None`:
    /// the client found no local layer there. The engine reads the layer at its own fixed place
    /// and refuses with `bench_local_mismatch` when presence, place or digest differ.
    pub bench_local: Option<InputFile>,
    pub profile_chain: Vec<InputFile>,
    /// The explicit, session-local binding inspected before equipment opening.
    pub manual: Option<Box<super::ManualBinding>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchConnection {
    pub session: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchApproval {
    pub session: u64,
    pub fingerprint: String,
    pub unreadable_protection: Vec<String>,
    pub unverified_safety: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchPermitRequest {
    pub approval: BenchApproval,
    pub expires_utc: i64,
    /// Only an explicit true authorizes the recorded watchdog exception.
    pub without_watchdog: Option<bool>,
    /// If supplied, the host must verify this against its selected test bundle.
    pub test_bundle: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchEvidence {
    pub kind: Known<super::EvidenceKind>,
    /// Provenance of the declared or observed evidence. Origin of a measured value is independent.
    pub source: Known<super::EvidenceSource>,
    pub subject: EvidenceSubject,
    pub unavailable: Option<Known<super::EvidenceAbsence>>,
    pub requested: Option<EvidenceValue>,
    pub observed: Option<EvidenceValue>,
    pub origin: Option<Known<hbs_schema::Origin>>,
    pub clock: Option<Known<hbs_schema::ClockName>>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EvidenceSubject {
    pub role: Option<String>,
    pub endpoint: Option<String>,
    pub channel: Option<String>,
    pub member: Option<String>,
    pub name: Option<String>,
    pub profile: Option<String>,
    pub path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceValue {
    Text(String),
    Bool(bool),
    Integer(i128),
    Quantity {
        value: hbs_schema::Decimal,
        unit: String,
    },
    List(Vec<String>),
    Range {
        first: u64,
        last: u64,
    },
    Unrecognized {
        kind: String,
        raw: crate::RawJson,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchDevice {
    pub device: String,
    pub connection: String,
    pub state: Known<DevicePhase>,
    pub identity: Known<DeviceIdentity>,
    /// Independent exception requirements of the engine's current arming preview.
    /// Absent before a plan is prepared or in earlier observations.
    pub unreadable_protection: Option<bool>,
    pub unverified_safety: Option<bool>,
    pub evidence: Vec<BenchEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchChannel {
    pub device: String,
    pub endpoint: String,
    pub channel: String,
    pub role: Option<String>,
    pub outcome: Option<Known<ChannelOutcome>>,
    pub detail: Option<String>,
}

/// A sample and deadline in the same session-relative monotonic bench clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchIdleTime {
    pub observed_ns: u64,
    pub deadline_ns: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchObservation {
    pub session: u64,
    /// Strictly increasing within an engine-owned connection. Older request replies
    /// without a revision can be read, but cannot replace a newer observation.
    pub revision: Option<u64>,
    pub idle_time: Option<BenchIdleTime>,
    /// Confirmed closure of this engine-owned session, independent of the safety request.
    pub closed: bool,
    pub state: Known<BenchPhase>,
    pub fingerprint: Option<String>,
    pub devices: Vec<BenchDevice>,
    pub channels: Vec<BenchChannel>,
    pub permit: Option<String>,
    pub evidence: Vec<BenchEvidence>,
    pub detail: Option<String>,
}

/// The bench file of a recovery (FX-SAFE, `hbs_wire.md` 29.1): as `hbs safe --bench <file>`
/// takes it. The engine reads the saved file and this PC's energization ledger; no bench
/// connection is opened or needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchRecovery {
    pub bench: String,
}

/// The engine's answer to a recovery: what it did for each recorded intent the bench file's
/// addresses matched. Only the engine's own readback confirms a channel; `settled` says the
/// engine cleared the ledger entry after the result it reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryReport {
    /// Every matched intent confirmed and nothing left unconfirmed (`hbs safe` exit 0).
    pub all_confirmed: bool,
    pub channels: Vec<RecoveredChannel>,
    pub buses: Vec<RecoveredBus>,
    pub faults: Vec<RecoveryFault>,
}

/// One energize intent, by the names the ledger recorded (contract 51's channel key).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveredChannel {
    pub bench: String,
    pub device: String,
    pub endpoint: String,
    pub channel: String,
    pub role: String,
    /// The end state the engine reached; absent when it sent no safety action for it.
    pub outcome: Option<Known<ChannelOutcome>>,
    pub settled: bool,
    /// The adapter's own reason for this channel, as received.
    pub detail: Option<String>,
    /// The engine's words when it could not command, confirm or settle the channel.
    pub reason: Option<Box<super::ErrorReason>>,
}

/// One bus-open intent of a device (contract 51, "계획을 저장하기 전의 버스 열기").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveredBus {
    pub device: String,
    pub outcome: Option<Known<ChannelOutcome>>,
    pub reason: Option<Box<super::ErrorReason>>,
}

/// A device-level failure after its channels' results: closing or ending its adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryFault {
    pub device: String,
    pub reason: Box<super::ErrorReason>,
}
