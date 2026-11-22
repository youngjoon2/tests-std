//! Address-free development hosting. Not enabled by any product dependency (OD-86).
//! ```compile_fail
//! fn bypass(address: hbs_bench::TransportAddress) {
//!     let _ = hbs_link::fixtures::PracticeEndpoint::from_address(address);
//! }
//! ```

use std::path::PathBuf;

use hbs_schema::Name;

use crate::{EndpointHost, EndpointRole, LinkError};

/// Paths identify test inputs and programs, never a COM/TCP/HID/device address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PracticeEndpoint {
    Simulator {
        executable: PathBuf,
        inputs: Vec<PathBuf>,
    },
    ScriptedPeer {
        executable: PathBuf,
        script: PathBuf,
        journal: PathBuf,
    },
    Memory,
    Tunnel {
        executable: PathBuf,
        descriptor: PathBuf,
    },
}

pub fn practice(
    _endpoints: Vec<(Name, PracticeEndpoint, EndpointRole)>,
) -> Result<EndpointHost, LinkError> {
    Err(LinkError::pending("S3-N4l address-free practice hosting"))
}
