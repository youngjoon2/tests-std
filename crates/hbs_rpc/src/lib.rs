//! Domain-independent child processes and bounded JSON-RPC 2.0 line transport.
//! See `docs/interfaces/hbs_rpc.md` for lifetime and backpressure contracts.
//! The device side (contract 20: lanes, intake, served side, deadline wait,
//! bounded reaping) is described in the same document, and so is contract 31
//! (`SafeOnEof`, the job check, process stamps, the receive reserve) with
//! unit 33a (the kick lane).

mod containment;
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
mod said;
mod server;
mod stamp;
mod task;
mod termination;

pub use containment::{Containment, containment};
pub use deadline::{Elapsed, wait_until};
pub use device::{
    BUDGET_MAX, DevicePolicy, DropCount, Intake, Lane, Reaped, StderrCapture, connect_device,
    connect_device_capturing_stderr,
};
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
pub use said::Labels;
pub use serde_json::value::RawValue;
pub use server::{Server, serve_stdio};
pub use stamp::{ProcessStamp, Recorded, RecordedLife, end_recorded, own_stamp, recorded_life};
pub use termination::TerminationSignal;

// ST-3: 256 KiB permits substantial structured replies while bounding an
// untrusted stream. This is not a claim about remote protocol implementations.
pub const MAX_LINE_BYTES: usize = 256 * 1024;
// Sixteen unread frames: about 4 MiB of payload, plus parsed metadata.
pub const EVENT_CAPACITY: usize = 16;
// Bound requests without replies AND replies not yet consumed by the caller.
pub const MAX_PENDING_REQUESTS: usize = 32;
// ST-3, contract 29a: the send slots of `Lane::Flow`, outside the 16 of the
// send queue and the urgent slot. A flow-control frame (a stream credit) must
// not wait behind queued normal frames: the peer may hold back its stream
// until the credit arrives. Eight is one waiting credit line for each of up to
// eight streams on one connection; a caller that opens streams keeps their
// number at or below this and checks it at compile time. A full flow lane
// refuses before sending. A code constant, no setting.
pub const FLOW_SEND_SLOTS: usize = 8;
// ST-3, unit 33a of contract 33: the send slots of `Lane::Kick`, outside the
// 16 of the send queue, the urgent slot and the flow slots. A watchdog kick
// must not wait behind queued credit and normal frames: the instrument trips
// when kicks stop. Eight is one waiting kick for each of up to eight devices
// on one connection; a kick for a device whose earlier kick still waits adds
// nothing, the earlier one is written first. A full kick lane refuses before
// sending. A code constant, no setting.
pub const KICK_SEND_SLOTS: usize = 8;
// Overflow is an error, never truncation presented as a complete CLI output.
// Readers continue draining until EOF. There is no runtime limit setting.
pub const MAX_CAPTURE_BYTES: usize = 8 * 1024 * 1024;
