use std::{future::Future, time::Instant};

use crate::Device;
use hbs_rpc::EndReason;
use hbs_schema::{ClockName, Nanos};
use hbs_wire::device::{PeerInfo, SafeDone, SafePlan, SafePlanStored};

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
    NotInThisStage { operation: &'static str },
    Clock { code: Option<i32>, detail: String },
    InvalidLimits,
    Protocol { detail: String },
    Io { detail: String },
}

/// System-wide monotonic nanoseconds, never relative to this process's start. Only stamp
/// constructs this value; it must not be synthesized from a device or engine timestamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp(Nanos);

impl Stamp {
    pub fn nanos(self) -> Nanos {
        self.0
    }
    pub fn clock(self) -> ClockName {
        ClockName::Adapter
    }
}

pub fn stamp() -> Result<Stamp, AdapterError> {
    Err(stage("stamp"))
}

/// S3-N5b invokes this wait on a dedicated watcher, using Server::termination(). It never
/// drains a device queue or locks the IO worker. The generic input also permits an injected
/// completion event in tests without opening this process's stdio.
pub fn watch_eof(_signal: impl Future<Output = EndReason>) -> Result<EndReason, AdapterError> {
    Err(stage("EOF watch"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeScope {
    AllOpened,
    Device(String),
}

#[derive(Default)]
pub struct SavedPlans {
    _private: (),
}

impl SavedPlans {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn store(&mut self, _plan: &SafePlan) -> Result<SafePlanStored, AdapterError> {
        Err(stage("store safety plan"))
    }
    pub fn execute(
        &self,
        _scope: SafeScope,
        _driver: &mut dyn Device,
        _deadline: Instant,
    ) -> Result<Vec<(String, SafeDone)>, AdapterError> {
        Err(stage("execute safety plan"))
    }
}

/// Takes stdio only when N5b fills this entry. Until then no callback, thread or IO is run.
pub fn serve(
    _device: impl Device,
    _identity: AdapterIdentity,
    _limits: AdapterLimits,
) -> Result<AdapterExit, AdapterError> {
    Err(stage("serve"))
}

fn stage(operation: &'static str) -> AdapterError {
    AdapterError::NotInThisStage { operation }
}
