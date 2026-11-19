//! Domain-independent child processes and bounded JSON-RPC 2.0 line transport.
//! See `docs/interfaces/hbs_rpc.md` for lifetime and backpressure contracts.
//! The device side (contract 20: lanes, intake, served side, deadline wait,
//! bounded reaping) is described in the same document.

mod deadline;
mod device;
mod error;
mod framing;
mod json;
pub mod mcp;
mod platform;
mod process;
mod protocol;
mod queue;
mod rpc;
mod server;
mod task;
mod termination;

pub use deadline::{Elapsed, wait_until};
pub use device::{DevicePolicy, DropCount, Intake, Lane, Reaped, connect_device};
pub use error::{Error, ErrorKind};
pub use json::{ObjectError, object_fields};
pub use process::{
    Environment, Exit, LaunchSpec, ObservedOutput, Output, RunError, Termination, run,
};
pub use protocol::{Id, Message, MessageKind, Outcome};
pub use rpc::{
    Connection, EndReason, Event, Events, PendingResponse, Receipt, RequestError, StderrLoss,
    connect,
};
pub use serde_json::value::RawValue;
pub use server::{Server, serve_stdio};
pub use termination::TerminationSignal;

// ST-3: 256 KiB permits substantial structured replies while bounding an
// untrusted stream. This is not a claim about remote protocol implementations.
pub const MAX_LINE_BYTES: usize = 256 * 1024;
// Sixteen unread frames: about 4 MiB of payload, plus parsed metadata.
pub const EVENT_CAPACITY: usize = 16;
// Bound requests without replies AND replies not yet consumed by the caller.
pub const MAX_PENDING_REQUESTS: usize = 32;
// Overflow is an error, never truncation presented as a complete CLI output.
// Readers continue draining until EOF. There is no runtime limit setting.
pub const MAX_CAPTURE_BYTES: usize = 8 * 1024 * 1024;
