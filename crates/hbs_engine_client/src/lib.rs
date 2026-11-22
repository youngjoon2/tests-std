//! The model layer's only way to the engine (design 11; contract 33d).
//! The caller provides the executable and drives futures and heartbeats. This crate owns
//! no runtime, thread or timer, and exposes no way to kill an engine or retry a start.
//! Contract 33d; actual engine integration is exercised by S3-N4e.

mod codec;
mod events;
mod requests;
mod state;
mod types;

use futures::future::BoxFuture;
use state::Session;
use std::path::Path;
use std::sync::Arc;

pub use hbs_wire::Known;
pub use hbs_wire::control::{
    Finished, Frame, FrameKind, Initialized, InputFile, NotStarted, Progress, RefusalData,
    Selection, Start as StartRequest, Started, StopRequested, Target,
};
pub use hbs_wire::device::PeerInfo;
pub use types::{ClientError, ClientEvent, EngineEnd, ProtocolFault, StartOutcome};

/// The model's foreground executor calls heartbeat at this interval. It is shorter than
/// the engine's 3,000 ms limit; neither value claims a real-time scheduling guarantee.
pub const HEARTBEAT_INTERVAL_MS: u64 = 500;

/// An owned response future. It does not borrow EngineControl while waiting, so the caller
/// can send a heartbeat or stop without waiting for an earlier response.
pub type Reply<T> = BoxFuture<'static, Result<T, ClientError>>;

/// The sending side of one Cooperative engine connection. Not Clone and not a launcher
/// registry. Drop/close delivers EOF, never process termination or automatic replacement.
pub struct EngineControl {
    session: Arc<Session>,
}

/// The single consumer of engine events. Taking Progress returns its one credit. A single
/// Ended is followed by None; an error is never disguised as an empty event stream.
pub struct ControlEvents {
    session: Arc<Session>,
    events: hbs_rpc::Events,
    ended: bool,
}

/// Launches exactly the supplied executable with argv ["engine"], using its parent as cwd
/// and Cooperative termination. Does not search PATH, inspect windows or synthesize input.
pub fn launch(executable: &Path) -> Reply<(EngineControl, ControlEvents)> {
    let executable = executable.to_owned();
    Box::pin(async move {
        let cwd = executable
            .parent()
            .ok_or_else(|| {
                ClientError::Launch(hbs_rpc::Error {
                    kind: hbs_rpc::ErrorKind::RelativeExecutable,
                    operation: "engine launch".into(),
                    detail: "absolute executable path with a parent required".into(),
                    path: Some(executable.clone()),
                    excerpt: Vec::new(),
                })
            })?
            .to_owned();
        let (connection, events) = hbs_rpc::connect(hbs_rpc::LaunchSpec {
            executable,
            args: vec!["engine".into()],
            cwd,
            environment: hbs_rpc::Environment::InheritAndOverride(Vec::new()),
            termination: hbs_rpc::Termination::Cooperative,
        })
        .await
        .map_err(ClientError::Launch)?;
        let session = Session::new(connection);
        Ok((
            EngineControl {
                session: session.clone(),
            },
            ControlEvents {
                session,
                events,
                ended: false,
            },
        ))
    })
}

impl EngineControl {
    /// Idempotent EOF after accepted writes; no synchronous wait or termination.
    pub fn close(&self) {
        self.session.close();
    }
}

impl Drop for EngineControl {
    fn drop(&mut self) {
        self.close();
        // A partly polled shared reply can retain Session while awaiting RPC. Remove
        // Session's copy when its owner goes away; external reply futures stay valid.
        self.session.lock().transition = None;
    }
}
