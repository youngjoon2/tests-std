//! Adapter hosting (32b) and tunnel-only conformance (34c).
//! S3-C2b b1 fixes the surface; S3-N4l and S3-N6c supply the bodies.
//!
//! A device invocation consumes the guard's authority. There is no raw invocation API.
//! ```compile_fail
//! fn bypass(host: &mut hbs_link::EndpointHost, endpoint: &hbs_schema::Name,
//!           raw: hbs_wire::device::Invoke) {
//!     host.invoke(endpoint, raw, 5000);
//! }
//! ```

mod declarations;
mod error;
mod host;
mod hosting;
mod restart;
pub mod text;
mod worker;

pub mod command;
pub mod intake;
pub mod reply;
pub mod session;
pub mod why;
pub mod words;

/// Protocol deadline used by the simulation session.
pub const CALL_DEADLINE_MS: u64 = 5000;
/// The bound on starting a code command pack's process and its `initialize` exchange, at the
/// start of a run (contract change P3-C2, ADR 0061 decision 13, judgment J199): from the spawn to
/// the understood `initialize` result. A command's call deadline ([`CALL_DEADLINE_MS`]) counts
/// from its `command.run` only. Package P3-N4 starts the packs with it.
pub const PACK_START_DEADLINE_MS: u64 = 30_000;
/// Bounded diagnostic lines per connection.
pub const LOG_LINES_MAX: usize = 100;

pub mod conformance;
#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use declarations::{FieldDeclaration, ReadingDeclaration, SessionDeclaration, TypeDeclaration};
pub use error::{LinkError, LinkErrorKind};
pub use host::DeviceBinding;
pub use hosting::{
    AdapterAdmission, ControlRequest, ENDPOINTS_MAX, EndpointHost, EndpointLaunch, EndpointRole,
    LinkEvent, RECEIVE_RESERVE, SESSION_EVENT_BUDGET, STREAM_BUDGET, STREAM_CREDIT, Ticket,
};
pub use restart::{RestartDevice, RestartPlan};
