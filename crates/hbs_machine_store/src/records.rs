//! Values stored by contract 51. These are not wire messages or process handles.

use std::path::PathBuf;

use hbs_bench::{IdentityState, ReportedIdentity, Version};
use hbs_catalog::{PackPlace, PackState};
use hbs_schema::{Digest, Name, TypeName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustEntry {
    pub pack: TypeName,
    pub version: Version,
    pub place: PackPlace,
    pub digest: Digest,
    pub interpreter: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustRecord {
    pub entries: Vec<TrustEntry>,
}

/// One already loaded pack. An id alone cannot distinguish versions or places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackCandidate {
    pub pack: TypeName,
    pub version: Version,
    pub place: PackPlace,
    pub digest: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackTrustState {
    pub candidate: PackCandidate,
    pub state: PackState,
}

/// Only levels that stage 3 can persist. Neither variant satisfies `--require verified`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConformanceLevel {
    Declared,
    SelfSimulation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityLevel {
    pub capability: Name,
    pub level: ConformanceLevel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceKey {
    pub pack: TypeName,
    pub version: Version,
    pub pack_digest: Digest,
    pub driver: TypeName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceResult {
    pub key: ConformanceKey,
    pub capabilities: Vec<CapabilityLevel>,
}

/// Preserves the saved evidence even when a changed digest makes every effective level
/// Declared. Absence of a record is the read method's None, not an invented result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceRead {
    pub saved: ConformanceResult,
    pub effective: Vec<CapabilityLevel>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitIdentity {
    pub device: Name,
    pub state: IdentityState,
    pub reported: ReportedIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitBinding {
    pub safety_digest: Digest,
    pub bench: Name,
    pub profile: Name,
    pub identities: Vec<PermitIdentity>,
    pub test_bundle: Option<Digest>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permit {
    pub id: Name,
    pub binding: PermitBinding,
    /// Unix seconds on the UTC clock. The engine, not this store, checks expiration.
    pub expires_utc: i64,
    pub without_watchdog: bool,
}

/// The two values of an rpc ProcessStamp, without a dependency on process operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProcessIdentity {
    pub pid: u32,
    /// OS creation marker, compared only for equality; never interpreted as a clock.
    pub created: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterOwner {
    pub process: ProcessIdentity,
    /// The adapter's declared EOF completion bound. None is unknown, not zero.
    pub eof_finish_millis: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub session: String,
    pub engine: ProcessIdentity,
    pub adapters: Vec<AdapterOwner>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcessLife {
    Alive,
    Gone,
    Unknown { detail: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessObservation {
    pub process: ProcessIdentity,
    pub life: ProcessLife,
}

/// The device's lock key. Its construction rule is part of contract 51, not an inference
/// from a driver name or an arbitrary identity field.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeviceKey(pub(crate) String);

impl DeviceKey {
    pub fn for_device(device: &hbs_bench::Device) -> Result<Self, hbs_bench::AddressProblem> {
        Self::for_address(&device.address.value)
    }

    /// Decisions 28: always the normalized address, without unit or reported identity.
    pub fn for_address(address: &hbs_bench::Address) -> Result<Self, hbs_bench::AddressProblem> {
        hbs_bench::TransportAddress::read(address).map(|address| Self(address.normal_form()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceLock {
    pub key: DeviceKey,
    pub owner: Owner,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelKey {
    pub bench: Name,
    pub device: Name,
    pub endpoint: Name,
    pub channel: String,
    pub role: Name,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntentKind {
    Energize,
    ImageChange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Survivor {
    pub channel: ChannelKey,
    pub owner: Owner,
    pub intent: IntentKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    Confirmed,
    Commanded,
}
