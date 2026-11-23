//! Bench session requests and host observations (contract 37). All evidence belongs to
//! the host that reported it. Missing readbacks and unrecognized states are preserved.

use super::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase, InputFile};
use crate::Known;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchFiles {
    pub bench: InputFile,
    pub profile_chain: Vec<InputFile>,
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryQuery {
    pub driver: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryCandidate {
    pub address: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryResult {
    pub candidates: Vec<DiscoveryCandidate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchEvidence {
    pub label: String,
    pub requested: Option<String>,
    pub observed: Option<String>,
    pub origin: String,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchDevice {
    pub device: String,
    pub connection: String,
    pub state: Known<DevicePhase>,
    pub identity: Known<DeviceIdentity>,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchObservation {
    pub session: u64,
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
