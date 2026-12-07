//! The model layer's only way to the engine (design 11; contract 33d).
//! The caller provides the executable and drives futures and heartbeats. This crate owns
//! no runtime, thread or timer, and exposes no way to kill an engine or retry a start.
//! Contract 33d; actual engine integration is exercised by S3-N4e.

mod bench;
pub use bench::BenchControl;
mod codec;
mod events;
mod places;
pub use places::{Places, engine_words_with_paths};
mod requests;
mod state;
mod types;

use futures::future::BoxFuture;
use state::Session;
use std::path::Path;
use std::sync::Arc;

/// The typed transport reason preserved in EngineEnd::Transport.
pub use hbs_rpc::EndReason;
pub use hbs_wire::Known;
/// FX-START (`hbs_wire.md` 25.1.1): an image override of a start.
pub use hbs_wire::control::ImageInput;
pub use hbs_wire::control::{
    BenchApproval, BenchChannel, BenchConnection, BenchDevice, BenchEvidence, BenchFiles,
    BenchIdleTime, BenchObservation, BenchPermitRequest, BenchPhase, ChannelOutcome,
    DeviceIdentity, DevicePhase, DiscoveryCandidate, DiscoveryHint, DiscoveryIssue,
    DiscoveryIssueKind, DiscoveryQuery, DiscoveryResult, EvidenceAbsence, EvidenceKind,
    EvidenceSource, EvidenceSubject, EvidenceValue, Finished, Frame, FrameKind, Initialized,
    InputFile, Method as ControlMethod, NotStarted, Progress, RefusalData, Selection,
    Start as StartRequest, Started, StopRequested, Target, mask_transcript_line,
};
/// FX-SAFE (`hbs_wire.md` 29.1): the request and the answer of a recovery without a connection.
pub use hbs_wire::control::{
    BenchRecovery, ErrorReason, RecoveredBus, RecoveredChannel, RecoveryFault, RecoveryReport,
};
/// UXR-W3J: the names of a halt's place and what stopped a halt at a failure (`hbs_wire.md`
/// "UXR-C4"), for a debug start that asked for them (`values`).
pub use hbs_wire::control::{
    BindingEntry, BindingKind, BindingState, MissingWhy, StopCause, StoppedBy, StoppedVerdict,
};
pub use hbs_wire::control::{ClockName, Nanos};
pub use hbs_wire::control::{
    ConformanceDetail, ConformanceFailure, ConformanceNote, ConformanceResult, ConformanceVerdict,
    DigestExclusion, DigestMatch, DigestSubject, FileChange, FileChangeKind, ManualCompletion,
    PackAction, PackArgv, PackConflict, PackGrant, PackInspection, PackMember, PackOperation,
    PackPin, PackReport, PackTransport, PackVerification, ReportPlace, ReportState,
    VerificationLevel,
};
pub use hbs_wire::control::{DebugChanged, DebugControl, DebugOperation, DebugStart, DebugState};
/// FX-LIVE: the inspection of a debug halt (`hbs_wire.md`, `run.debug_changed`), and the halt's
/// inspection again at its token (`run.debug_inspection`, fix round 1).
pub use hbs_wire::control::{
    DebugInspection, HeldBy, HeldEntry, HeldKind, INSPECTION_ENTRIES_MAX, Inspection,
    ObserverEntry, ObserverMode, TargetEntry,
};
/// The engine's error reply that `ClientError::Remote` carries, so that a model can name its
/// kind and its words.
pub use hbs_wire::control::{ErrorData, ErrorKind as ControlErrorKind, ErrorObject};
/// UXR-W3I: this PC's unattended permits listed and one revoked (`permit.manage`, `hbs_wire.md`
/// "UXR-C4").
pub use hbs_wire::control::{
    PERMIT_UNKNOWN, PermitAction, PermitDevice, PermitEntry, PermitOperation, PermitReport,
};
/// FX-ASK2: a person line asked of the caller's person, its answer and the asking's end
/// (`hbs_wire.md` 「FX-ASK2 · 사람의 물음과 답」).
pub use hbs_wire::control::{PersonAnswer, PersonAsked, PersonEnded, PersonLine, PersonReply};
/// The kind of a value spelled with `as` (`hbs_wire.md` 4.1): a name's or a stopping verdict's
/// value is a [`ManualArgument`] in the record line's spelling.
pub use hbs_wire::device::ValueKind;
pub use hbs_wire::device::{
    ArgValue as ManualArgument, PeerInfo, value_to_wire as manual_argument,
};
pub use types::{
    BenchLabels, ClientError, ClientEvent, EngineEnd, ProtocolFault, StartOutcome, bench_reason_in,
};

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
    /// Resolves on loss of the control transport even while the child still has open pipes.
    /// This observation does not consume already queued progress or diagnostics.
    pub fn control_end(&self) -> futures::future::BoxFuture<'static, EngineEnd> {
        let end = self.session.lock().connection.termination();
        Box::pin(async move { EngineEnd::Transport(end.await) })
    }

    /// The child process status, independently of control EOF. Waiting never terminates the engine.
    pub fn process_exit(&self) -> Reply<Option<i64>> {
        let exit = self.session.lock().connection.process_exit();
        Box::pin(async move {
            exit.await
                .map(|status| status.code)
                .map_err(ClientError::Transport)
        })
    }

    /// After the event consumer has ended, wait for the pipes to drain and read the total
    /// stderr loss, including bytes discarded after the last deliverable event.
    pub fn final_stderr_loss(&self) -> Reply<hbs_rpc::StderrLoss> {
        let drained = self.session.lock().connection.wait();
        let session = Arc::clone(&self.session);
        Box::pin(async move {
            drained.await.map_err(ClientError::Transport)?;
            Ok(session.lock().connection.stderr_loss())
        })
    }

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

pub use hbs_wire::control::{
    ManualAt, ManualBinding, ManualKind, ManualLimit, ManualRequest, ManualResult, ManualTarget,
    MonitorIssue, MonitorIssueKind, MonitorReading, MonitorSession, MonitorUpdate,
};
