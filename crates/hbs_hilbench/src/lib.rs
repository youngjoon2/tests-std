//! CLI queries and shared MCP inspection/job sessions. All wire knowledge lives in `wire`.
//! See docs/interfaces/hbs_hilbench.md for the unverified contracts.

mod debug;
mod error;
mod inspect;
mod inspect_path;
mod job;
mod locator;
mod model;
pub mod probe;
mod result;
mod session;
mod summary;
mod wire;

#[cfg(all(test, windows))]
mod debug_tests;
#[cfg(all(test, windows))]
mod inspect_availability_tests;
#[cfg(all(test, windows))]
mod inspect_tests;
#[cfg(all(test, windows))]
mod job_tests;
#[cfg(all(test, windows))]
mod summary_tests;
#[cfg(all(test, windows))]
mod termination_tests;

pub use debug::*;
pub use error::{Diagnostics, Error, ErrorKind, Excerpt, ShapeProblem};
pub use inspect::*;
pub use job::*;
pub use locator::*;
pub use model::*;
pub use result::*;
pub use session::*;
pub use summary::*;

use hbs_rpc::{LaunchSpec, Output};
use std::path::PathBuf;

/// One query, consumed by execution. Inspecting a spec does not execute it.
#[derive(Debug)]
pub struct Request {
    query: Query,
    launch: LaunchSpec,
}

impl Request {
    /// No filesystem or environment reads. Further path validation belongs to RPC.
    pub fn new(executable: Option<PathBuf>, cwd: PathBuf, query: Query) -> Result<Self, Error> {
        let Some(executable) = executable.filter(|path| !path.as_os_str().is_empty()) else {
            return Err(Error::without_output(&query, ErrorKind::MissingExecutable));
        };
        let launch = wire::launch(executable, cwd, &query);
        Ok(Self { query, launch })
    }

    pub fn launch_spec(&self) -> &LaunchSpec {
        &self.launch
    }

    pub fn query(&self) -> &Query {
        &self.query
    }

    /// Exactly one RPC run, cooperative termination, no timeout or continuation.
    /// Call and poll off the foreground; parsing runs on the polling executor.
    pub async fn execute(self) -> Result<Reply, Error> {
        self.query.finish(hbs_rpc::run(self.launch).await)
    }
}

impl Query {
    /// Display name supplied by the wire boundary, independent of query inputs.
    pub fn label(&self) -> &'static str {
        wire::query_label(self)
    }

    /// Decode captured bytes without starting a process (also the fixture entry).
    pub fn decode(&self, output: &Output) -> Result<Reply, Error> {
        wire::decode(self, output)
    }

    /// Preserve the original RPC failure and every supplied observation.
    pub fn finish(&self, result: Result<Output, hbs_rpc::RunError>) -> Result<Reply, Error> {
        match result {
            Ok(output) => self.decode(&output),
            Err(failure) => Err(Error::execution(self, failure)),
        }
    }

    pub fn contracts(&self) -> &'static [Contract] {
        wire::contracts(self)
    }
}
