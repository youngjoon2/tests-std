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
/// Bounded diagnostic lines per connection.
pub const LOG_LINES_MAX: usize = 100;

pub mod conformance;
#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use declarations::{FieldDeclaration, ReadingDeclaration, TypeDeclaration};
pub use error::{LinkError, LinkErrorKind};
pub use host::DeviceBinding;
pub use hosting::{
    AdapterAdmission, ControlRequest, ENDPOINTS_MAX, EndpointHost, EndpointLaunch, EndpointRole,
    LinkEvent, RECEIVE_RESERVE, STREAM_BUDGET, STREAM_CREDIT, Ticket,
};
pub use restart::{RestartDevice, RestartPlan};
