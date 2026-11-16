//! CLI query client. All wire knowledge lives in `wire`; no discovery or retries.
//! See docs/interfaces/hbs_hilbench.md for the unverified query contract.

mod error;
mod model;
mod wire;

pub use error::{Diagnostics, Error, ErrorKind, Excerpt, ShapeProblem};
pub use model::*;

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
    /// Decode captured bytes without starting a process (also the fixture entry).
    pub fn decode(&self, output: &Output) -> Result<Reply, Error> {
        wire::decode(self, output)
    }

    /// Preserve RPC rejection/failure as a typed source. RPC errors do not carry
    /// an exit or both streams; diagnostics explicitly mark those unavailable.
    pub fn finish(&self, result: Result<Output, hbs_rpc::Error>) -> Result<Reply, Error> {
        match result {
            Ok(output) => self.decode(&output),
            Err(source) => Err(Error::without_output(
                self,
                ErrorKind::Execution(Box::new(source)),
            )),
        }
    }

    pub fn contracts(&self) -> &'static [Contract] {
        wire::contracts(self)
    }
}
