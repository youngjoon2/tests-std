use std::{ffi::OsString, path::PathBuf};

use hbs_engine::{CallParts, ConnectionFailure, Input, SafetyEffect};
use hbs_rpc::Message;
use hbs_schema::{Detail, Name, TypeName};
use hbs_wire::device;

use crate::session::Answer;

pub const ENDPOINTS_MAX: usize = 16;
pub const STREAM_BUDGET: usize = 8;
pub const STREAM_CREDIT: u64 = 1;
pub const RECEIVE_RESERVE: usize = 8;
/// The sessions of one connection that may still send their one event (SE5, `hbs_link.md`): each
/// has a place of its own in the receive queue.
pub const SESSION_EVENT_BUDGET: usize = 64;

const _: () = assert!(ENDPOINTS_MAX == hbs_engine::MAX_CONNECTIONS);
const _: () = assert!(STREAM_BUDGET <= hbs_rpc::FLOW_SEND_SLOTS);
const _: () = assert!(RECEIVE_RESERVE as u64 >= STREAM_BUDGET as u64 * STREAM_CREDIT);
const _: () = assert!(RECEIVE_RESERVE < hbs_rpc::EVENT_CAPACITY);
const _: () = assert!(SESSION_EVENT_BUDGET <= hbs_rpc::BUDGET_MAX);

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
pub struct Ticket(pub(crate) u64);

/// Protocol control contains no invoke or raw method/body escape hatch.
#[derive(Debug)]
pub enum ControlRequest {
    Initialize(device::Initialize),
    Discover(device::DiscoveryQuery),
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
    Engine(Input),
    Device {
        endpoint: Name,
        input: Input,
    },
    Lost {
        endpoint: Name,
        failure: ConnectionFailure,
        detail: Detail,
    },
    Answer {
        endpoint: Name,
        ticket: Ticket,
        answer: Answer,
        call: Option<CallParts>,
    },
    Stream {
        endpoint: Name,
        message: Message,
    },
    Diagnostic {
        endpoint: Name,
        bytes: Vec<u8>,
    },
    /// Journal/lock work belongs to the CLI host. The link never writes machine storage.
    Host(SafetyEffect),
}

pub use crate::host::EndpointHost;
