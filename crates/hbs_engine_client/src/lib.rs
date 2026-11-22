//! The model layer's only way to the engine (design 11; contract 33d).
//! The caller provides the executable and drives futures and heartbeats. This crate owns
//! no runtime, thread or timer, and exposes no way to kill an engine or retry a start.
//! Implementation of the contract surfaces belongs to S3-N4c.

mod types;

use futures::future::BoxFuture;
use std::path::Path;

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
    _private: (),
}

/// The single consumer of engine events. Taking Progress returns its one credit. A single
/// Ended is followed by None; an error is never disguised as an empty event stream.
pub struct ControlEvents {
    _private: (),
}

/// Launches exactly the supplied executable with argv ["engine"], using its parent as cwd
/// and Cooperative termination. Does not search PATH, inspect windows or synthesize input.
pub fn launch(_executable: &Path) -> Reply<(EngineControl, ControlEvents)> {
    unavailable()
}

impl EngineControl {
    /// Checks the independent control protocol before allowing run requests.
    pub fn handshake(&mut self, _client: PeerInfo) -> Reply<Initialized> {
        unavailable()
    }

    /// A request that was accepted for transmission but lost its reply yields
    /// OutcomeUnknown. The caller must not submit it again.
    pub fn start(&mut self, _request: StartRequest) -> Reply<StartOutcome> {
        unavailable()
    }

    /// Acknowledges only that stop was requested. Completion is a Finished event.
    pub fn stop(&mut self, _run: &str) -> Reply<StopRequested> {
        unavailable()
    }

    /// Sends one notification when called. There is no internally scheduled heartbeat.
    pub fn heartbeat(&self) -> Reply<()> {
        unavailable()
    }

    /// Asks an idle engine to exit normally. It never kills a running engine.
    pub fn shutdown(&mut self) -> Reply<()> {
        unavailable()
    }

    /// Idempotent EOF of the sending side. Does not wait synchronously for process exit.
    pub fn close(&self) {}
}

impl ControlEvents {
    /// Driven by the caller's executor; no event pump runs in a private task or thread.
    pub fn next_event(&mut self) -> BoxFuture<'_, Result<Option<ClientEvent>, ClientError>> {
        unavailable()
    }
}

fn unavailable<T: Send + 'static>() -> Reply<T> {
    Box::pin(async { Err(ClientError::NotInThisStage) })
}

#[cfg(test)]
mod tests;
