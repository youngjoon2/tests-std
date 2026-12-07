//! Values stored by contract 51. These are not wire messages or process handles.

use std::collections::BTreeMap;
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
    /// An explicit development admission for this exact project pack directory.
    pub development_folder: Option<PathBuf>,
    /// The digest of each listed file when the pack was admitted, by its path in the manifest
    /// (package UXR-W3O): what changed since is said from it. `None` is a record without them
    /// (one written before this member, or of a pack of too many files): what changed is then
    /// unknown, never "nothing".
    pub listed_files: Option<BTreeMap<String, Digest>>,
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
    /// The key of `device`'s address. `None`: the device has no address (neither layer of its
    /// bench writes one, ADR 0057), so it has no key and is opened by no one; no other key
    /// stands in for it.
    pub fn for_device(
        device: &hbs_bench::Device,
    ) -> Option<Result<Self, hbs_bench::AddressProblem>> {
        device
            .address
            .as_ref()
            .map(|address| Self::for_address(&address.value))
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

/// The plan acknowledged by the adapter before the channel was energized. A channel may
/// require both a primary safe verb and releases of other holdings. An empty list is
/// meaningful when the role declares no target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryPlan {
    pub type_id: hbs_schema::TypeId,
    pub position: Option<Name>,
    /// All resolved driver target keys, including declared defaults. Empty when there are no keys.
    pub open_target: Vec<(Name, String)>,
    pub address: DeviceKey,
    pub unit: Option<u32>,
    pub driver: TypeName,
    pub expected: Vec<(Name, String)>,
    pub profile: Name,
    pub revision: u64,
    pub actions: Vec<RecoveryAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryAction {
    pub order: u32,
    pub target: Name,
    pub delay_ms: u64,
    pub grace_ms: u64,
}

/// A declared bus-on open can reach the device before it publishes any endpoint or acknowledges a safe plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BusOpenIntent {
    pub address: DeviceKey,
    pub unit: Option<u32>,
    pub device: Name,
    pub bench: Name,
    pub driver: TypeName,
    pub pack_digest: Digest,
    pub type_pack_digest: Digest,
    pub open_digest: Digest,
    pub owner: Owner,
    pub expected: Vec<(Name, String)>,
    pub open_target: Vec<(Name, String)>,
    pub roles: Vec<(Name, Option<Name>)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Survivor {
    pub channel: ChannelKey,
    pub owner: Owner,
    pub intent: IntentKind,
    /// Required for energize, absent for an image change.
    pub recovery: Option<RecoveryPlan>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    Confirmed,
    Commanded,
}
