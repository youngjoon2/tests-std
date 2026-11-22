use std::{ffi::OsString, path::PathBuf, time::Duration};

use hbs_engine::{CheckedCall, ConnectionFailure, Input, SafetyEffect};
use hbs_rpc::Message;
use hbs_schema::{Detail, Name, TypeName};
use hbs_wire::device;

use crate::LinkError;

pub const ENDPOINTS_MAX: usize = 16;
pub const STREAM_BUDGET: usize = 8;
pub const STREAM_CREDIT: u64 = 1;
pub const RECEIVE_RESERVE: usize = 8;

const _: () = assert!(ENDPOINTS_MAX == hbs_engine::MAX_CONNECTIONS);
const _: () = assert!(STREAM_BUDGET <= hbs_rpc::FLOW_SEND_SLOTS);
const _: () = assert!(RECEIVE_RESERVE as u64 >= STREAM_BUDGET as u64 * STREAM_CREDIT);
const _: () = assert!(RECEIVE_RESERVE < hbs_rpc::EVENT_CAPACITY);

/// A host decision for the current pack digest, never a claim from the subprocess.
/// The caller retains the original pack state and evidence in its registry/record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdapterAdmission {
    ProductVerified,
    PackEnabled,
    ProductUnverified,
    NotAllowed(Detail),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndpointRole {
    Simulator,
    Driver {
        pack: TypeName,
        driver: TypeName,
        admission: AdapterAdmission,
    },
}

/// Resolved argv and pack directory. No shell, PATH lookup, environment inheritance or
/// termination-policy choice is exposed: every endpoint uses SafeOnEof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointLaunch {
    pub name: Name,
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub pack_dir: PathBuf,
    pub environment: Vec<(OsString, OsString)>,
    pub role: EndpointRole,
}

/// A request correlation value, not device-call authority. Only the host creates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket(u64);

/// Protocol control contains no invoke or raw method/body escape hatch.
#[derive(Debug)]
pub enum ControlRequest {
    Initialize(device::Initialize),
    Open(device::DeviceOpen),
    SafePlan(device::SafePlan),
    Safe(device::Safe),
    Subscribe(device::Subscribe),
    Mark(device::Mark),
    Credit(device::Credit),
    Cancel(device::Cancel),
    Kick(device::Kick),
    Health(device::Health),
    Advance(device::SimAdvance),
    Close(device::Close),
    Shutdown,
}

#[derive(Debug)]
pub enum LinkEvent {
    Reply {
        endpoint: Name,
        ticket: Ticket,
        message: Message,
    },
    Device {
        endpoint: Name,
        input: Input,
    },
    Lost {
        endpoint: Name,
        failure: ConnectionFailure,
        detail: Detail,
    },
    /// Journal/lock work belongs to the CLI host. The link never writes machine storage.
    Host(SafetyEffect),
}

/// Owns the bounded endpoint set, each with its own worker and call queue (S3-N4l).
#[derive(Debug, Default)]
pub struct EndpointHost {
    _private: (),
}

impl EndpointHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn launch(&mut self, _launch: EndpointLaunch) -> Result<(), LinkError> {
        Err(LinkError::pending("S3-N4l endpoint launch"))
    }

    pub fn invoke(
        &mut self,
        _endpoint: &Name,
        _call: CheckedCall,
        _deadline_ms: u64,
    ) -> Result<Ticket, LinkError> {
        Err(LinkError::pending("S3-N4l checked invocation"))
    }

    pub fn control(
        &mut self,
        _endpoint: &Name,
        _request: ControlRequest,
    ) -> Result<Option<Ticket>, LinkError> {
        Err(LinkError::pending("S3-N4l protocol control"))
    }

    /// The only process termination/restart route is the engine's safety ladder.
    pub fn safety(&mut self, _effect: SafetyEffect) -> Result<(), LinkError> {
        Err(LinkError::pending("S3-N4l safety ladder"))
    }

    pub fn next(&mut self, _limit: Duration) -> Result<Option<LinkEvent>, LinkError> {
        Err(LinkError::pending("S3-N4l endpoint receive"))
    }
}
