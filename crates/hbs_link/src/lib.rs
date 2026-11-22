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

mod error;
mod hosting;

pub mod conformance;
#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use error::{LinkError, LinkErrorKind};
pub use hosting::{
    AdapterAdmission, ControlRequest, ENDPOINTS_MAX, EndpointHost, EndpointLaunch, EndpointRole,
    LinkEvent, RECEIVE_RESERVE, STREAM_BUDGET, STREAM_CREDIT, Ticket,
};
