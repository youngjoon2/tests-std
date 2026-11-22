use std::future::Future;

use crate::Device;
pub use crate::clock::{Stamp, stamp};
pub use crate::plans::SavedPlans;
use hbs_rpc::EndReason;
use hbs_wire::device::PeerInfo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdapterLimits {
    pub eof_deadline_ms: u64,
    pub latency_bound_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterIdentity {
    pub peer: PeerInfo,
    /// Same exact registry/type digest the host supplied; not a claim of physical identity.
    pub manifest_digest: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdapterExit {
    Done,
    NoSafePlan,
    SafetyIncomplete,
    Deadline,
    Protocol,
    Io,
}

impl AdapterExit {
    pub fn code(self) -> i32 {
        match self {
            Self::Done => 0,
            Self::NoSafePlan => 70,
            Self::SafetyIncomplete => 71,
            Self::Deadline => 72,
            Self::Protocol => 73,
            Self::Io => 74,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdapterError {
    Clock { code: Option<i32>, detail: String },
    InvalidLimits,
    Protocol { detail: String },
    Io { detail: String },
    Device(crate::DeviceError),
}

/// S3-N5b invokes this wait on a dedicated watcher, using Server::termination(). It never
/// drains a device queue or locks the IO worker. The generic input also permits an injected
/// completion event in tests without opening this process's stdio.
pub fn watch_eof(signal: impl Future<Output = EndReason>) -> Result<EndReason, AdapterError> {
    Ok(futures::executor::block_on(signal))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeScope {
    AllOpened,
    Device(String),
}

/// Serve the product protocol with independent EOF, control and device IO workers.
pub fn serve(
    device: impl Device,
    identity: AdapterIdentity,
    limits: AdapterLimits,
) -> Result<AdapterExit, AdapterError> {
    crate::service::serve(device, identity, limits)
}
