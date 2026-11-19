//! Executor-neutral MCP mock run state. Poll the returned EventDriver on a
//! background executor continuously, including while idle and closing.
//! All hilbench contracts remain unverified; no aggregate verdict is produced.

mod authoring;
pub mod backend;
mod changes;
mod codec;
mod debug;
mod debug_bridge;
pub use debug::*;
mod events;
mod inspection;
mod results;
pub use results::{PendingResult, ResultReply, ResultRequestError};
mod store;
pub(crate) use authoring::authoring_inputs;
pub use authoring::{
    AuthoringRunError, RecordedAuthoringLocation, RecordedAuthoringMap, RecordedAuthoringState,
    RunAuthoringSource,
};
#[cfg(test)]
mod tests;

pub use crate::revision::Freshness;
use crate::revision::RevisionStamp;
use crate::{Detection, DiskSnapshot, DiskState, detect_change};
use backend::{Backend, Client};
pub use changes::RunChanges;
pub use events::{ConnectionSnapshot, ConnectionState, DisconnectReason, EventDriver};
use hbs_doc::{Document, Revision};
pub use hbs_hilbench::{
    CancelOutcome, Feature, GetJobOutcome, JobFailure, JobId, JobPending, JobRecord, JobResponse,
    JobSnapshot, JobState, JobStatus, MockRun, ResultSummary, StartOutcome, StartRecord,
    SummaryOutcome, SummaryRecord, Unavailable,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use store::Store;
pub use store::StoreError;

/// Studio decision T053/6, not a hilbench timing guarantee (Q-58).
pub const QUERY_INTERVAL: Duration = Duration::from_secs(1);
pub const INTEGRATION_NOTICE: &str = "연동 미검증";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunId(pub u64);

#[derive(Clone, Debug)]
pub struct RunSource {
    pub path: PathBuf,
    pub bytes: Arc<[u8]>,
    /// Revision has no serialization API. This is its opaque historical display,
    /// never parsed or equated to a newly opened Editor's revision.
    pub revision_label: String,
    pub revision: Option<Revision>,
    /// Restored records have no live document/editor identity and stay stale.
    pub stamp: Option<RevisionStamp>,
    pub authoring: Option<RunAuthoringSource>,
}

impl RunSource {
    pub fn freshness(&self, current: &RevisionStamp) -> Freshness {
        match &self.stamp {
            Some(stamp) => stamp.freshness(current),
            None => Freshness::Stale,
        }
    }
}

#[derive(Clone, Debug)]
pub enum StartState {
    Requesting,
    Unknown,
    Started,
    NotStarted(hbs_hilbench::JobRejection),
    Unavailable(Unavailable),
    DebugUnavailable(hbs_hilbench::DebugUnavailable),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Observation {
    Stopped,
    Watching,
    NotFound(hbs_hilbench::JobRejection),
    Terminal,
}

#[derive(Clone, Debug, Default)]
pub struct Evidence {
    /// Actual client-produced arguments, available only after its future returns.
    pub arguments: Option<String>,
    pub response: Option<String>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug)]
pub enum ResultState {
    BeforeSummary,
    Requested,
    /// A previous process attempted once; no automatic or explicit resend.
    PreviousAttempt,
    Unavailable(Unavailable),
    Received(Box<SummaryOutcome>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryDisagreement {
    pub job_status: JobStatus,
    pub reported_passed: bool,
}

#[derive(Clone, Debug)]
pub struct RunRecord {
    pub id: RunId,
    pub source: RunSource,
    pub input: MockRun,
    pub start: StartState,
    pub start_evidence: Evidence,
    pub job: Option<JobId>,
    pub status: Option<JobStatus>,
    pub observation: Observation,
    pub last_query: Option<GetJobOutcome>,
    pub query_evidence: Evidence,
    pub snapshot: Option<JobSnapshot>,
    pub snapshot_evidence: Evidence,
    pub cancel_attempted: bool,
    pub cancel_outcome: Option<CancelOutcome>,
    pub cancel_evidence: Evidence,
    pub summary_attempted: bool,
    pub result: ResultState,
    pub summary_evidence: Evidence,
    pub disagreement: Option<SummaryDisagreement>,
    /// Retained until a successful summary or explicit user forget. Terminal
    /// records with failed summaries survive subsequent starts in this vector.
    pub retained: bool,
    pub debug_start: Option<DebugStartMetadata>,
    pub debug: Option<Arc<LiveRunSnapshot>>,
    /// Debug setup failures must not erase an accepted job or its ordinary observation.
    pub debug_error: Option<DebugError>,
}

impl RunRecord {
    pub fn contracts(&self) -> &'static [hbs_hilbench::Contract] {
        Feature::Summary.contracts()
    }
    pub fn terminal_observed(&self) -> bool {
        self.snapshot
            .as_ref()
            .is_some_and(|job| job.status.is_terminal())
    }
    pub fn blocks_start(&self) -> bool {
        self.retained && !self.terminal_observed()
    }
}

#[derive(Clone, Debug)]
pub enum RunError {
    Storage(StoreError),
    UnsavedChanges,
    ExternalChange(Box<Detection>),
    ScriptMismatch,
    NonUnicodePath(PathBuf),
    Blocked(RunId),
    NotConnected,
    DriverStopped,
    MissingRun(RunId),
    NoJob(RunId),
    AlreadyRequested,
    Unavailable(Box<Unavailable>),
    Close(hbs_rpc::Error),
    IdentifierExhausted,
    WrongModel,
    Authoring(Box<AuthoringRunError>),
    Debug(Box<DebugError>),
}
impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RunError {}
impl From<Unavailable> for RunError {
    fn from(value: Unavailable) -> Self {
        Self::Unavailable(Box::new(value))
    }
}

#[derive(Clone, Debug, Default)]
pub struct RunSnapshot {
    /// Executable of the most recent explicit session connection attempt.
    pub executable: Option<PathBuf>,
    pub records: Vec<RunRecord>,
    /// Prepared in the background on record/selection changes. Order matches records.
    pub results: Vec<Arc<crate::results::RunResult>>,
    pub storage_error: Option<StoreError>,
    pub debug_support: DebugSupport,
}

impl RunSnapshot {
    pub fn result(&self, id: RunId) -> Option<&Arc<crate::results::RunResult>> {
        self.results.iter().find(|result| result.run.id == id)
    }
}

/// Read while a model operation is awaiting a response. Event consumption never
/// takes this lock or waits for the UI to inspect a snapshot.
#[derive(Clone)]
pub struct RunObserver {
    state: Arc<Mutex<RunSnapshot>>,
    hub: events::EventHub,
}
impl RunObserver {
    pub fn snapshot(&self) -> RunSnapshot {
        let mut snapshot = match self.state.lock() {
            Ok(state) => state.clone(),
            Err(error) => error.into_inner().clone(),
        };
        if !matches!(self.connection().state, ConnectionState::Connected)
            && matches!(snapshot.debug_support, DebugSupport::Client(_))
        {
            snapshot.debug_support = DebugSupport::NotConnected;
        }
        snapshot
    }
    pub fn connection(&self) -> ConnectionSnapshot {
        self.hub.snapshot()
    }
    /// Event-driven, coalesced changes to either snapshot. Reading snapshots is
    /// background work; listeners must publish prepared values on the foreground.
    pub fn changes(&self) -> RunChanges {
        self.hub.changes()
    }
    fn publish(&self, snapshot: RunSnapshot) {
        match self.state.lock() {
            Ok(mut state) => *state = snapshot,
            Err(error) => *error.into_inner() = snapshot,
        }
        self.hub.notify();
    }
}

struct StartWait<'a> {
    state: &'a mut StartState,
    observer: RunObserver,
    id: RunId,
    complete: bool,
}

pub struct PendingCancel {
    id: RunId,
    owner: Arc<()>,
    pending: JobPending<JobRecord, CancelOutcome>,
}
pub struct CancelReply {
    id: RunId,
    owner: Arc<()>,
    response: JobResponse<JobRecord, CancelOutcome>,
}
impl std::future::Future for PendingCancel {
    type Output = CancelReply;
    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let id = self.id;
        let owner = Arc::clone(&self.owner);
        self.pending.as_mut().poll(cx).map(|response| CancelReply {
            id,
            owner,
            response,
        })
    }
}
impl Drop for StartWait<'_> {
    fn drop(&mut self) {
        if !self.complete {
            *self.state = StartState::Unknown;
            let mut snapshot = self.observer.snapshot();
            if let Some(record) = snapshot.records.iter_mut().find(|r| r.id == self.id) {
                record.start = StartState::Unknown;
                if let Some(result) = snapshot.results.iter_mut().find(|r| r.run.id == self.id) {
                    *result = Arc::new(crate::results::RunResult::assemble(
                        Arc::new(record.clone()),
                        result.selected.clone(),
                    ));
                }
            }
            self.observer.publish(snapshot);
        }
    }
}

/// One owner per workspace/state-directory pair. No methods silently connect,
/// retry, start timers, save the TC, or cancel a remote job.
pub struct RunModel {
    workspace: PathBuf,
    store: Option<Store>,
    storage_error: Option<StoreError>,
    records: Vec<RunRecord>,
    next_id: u64,
    observing: Option<RunId>,
    next_query: Option<Duration>,
    backend: Box<dyn Backend>,
    hub: events::EventHub,
    connected: bool,
    observer: RunObserver,
    owner: Arc<()>,
    executable: Option<PathBuf>,
    debug_knowledge: Option<Arc<crate::knowledge::LoadedKnowledge>>,
    debug_assessment: Option<hbs_hilbench::DebugAvailability>,
    live_runs: Vec<(RunId, debug::LiveRun)>,
    selected_results: std::collections::HashMap<u64, results::SelectionEntry>,
}

impl RunModel {
    pub fn open(workspace: PathBuf, state_directory: Option<&Path>) -> (Self, EventDriver) {
        let backend = Box::new(Client::new(workspace.clone()));
        Self::with_backend(workspace, state_directory, backend)
    }

    /// Process-free injection boundary. Like `open`, this performs storage IO and
    /// must run on a background executor. Drive the returned EventDriver throughout.
    pub fn with_backend(
        workspace: PathBuf,
        directory: Option<&Path>,
        backend: Box<dyn Backend>,
    ) -> (Self, EventDriver) {
        let (hub, driver) = events::channel();
        hub.set_monitor(backend.monitor());
        let observer = RunObserver {
            state: Arc::new(Mutex::new(RunSnapshot::default())),
            hub: hub.clone(),
        };
        let mut model = Self {
            workspace,
            store: None,
            storage_error: None,
            records: Vec::new(),
            next_id: 1,
            observing: None,
            next_query: None,
            backend,
            hub,
            connected: false,
            observer,
            owner: Arc::new(()),
            executable: None,
            debug_knowledge: None,
            debug_assessment: None,
            live_runs: Vec::new(),
            selected_results: std::collections::HashMap::new(),
        };
        match Store::open(directory, &model.workspace) {
            Ok((store, saved)) => {
                model.store = Some(store);
                if let Some(saved) = saved {
                    match codec::decode(&saved, &model.workspace) {
                        Ok((records, next)) => {
                            model.records = records;
                            model.next_id = next;
                        }
                        Err(reason) => {
                            model.storage_error = Some(StoreError {
                                path: model.store.as_ref().map(|s| s.path().to_path_buf()),
                                reason,
                                raw: model
                                    .store
                                    .as_ref()
                                    .and_then(Store::original_bytes)
                                    .map(<[u8]>::to_vec),
                            })
                        }
                    }
                }
            }
            Err(error) => model.storage_error = Some(error),
        }
        model.publish();
        (model, driver)
    }

    pub fn workspace(&self) -> &Path {
        &self.workspace
    }
    pub fn records(&self) -> &[RunRecord] {
        &self.records
    }
    pub fn record(&self, id: RunId) -> Option<&RunRecord> {
        self.records.iter().find(|r| r.id == id)
    }
    pub fn storage_error(&self) -> Option<&StoreError> {
        self.storage_error.as_ref()
    }
    pub fn observer(&self) -> RunObserver {
        self.observer.clone()
    }
    fn publish(&mut self) {
        for record in &mut self.records {
            record.debug = self
                .live_runs
                .iter()
                .find(|(id, _)| *id == record.id)
                .map(|(_, run)| Arc::new(run.snapshot()));
        }
        self.observer.publish(RunSnapshot {
            executable: self.executable.clone(),
            records: self.records.clone(),
            results: self.result_snapshots(),
            storage_error: self.storage_error.clone(),
            debug_support: self.debug_support(),
        });
    }
    pub fn connection(&self) -> ConnectionSnapshot {
        let mut snapshot = self.hub.snapshot();
        if let Some(reason) = self.backend.end_reason() {
            snapshot.state = ConnectionState::Disconnected(DisconnectReason::Transport(reason));
        }
        snapshot
    }
    fn index(&self, id: RunId) -> Result<usize, RunError> {
        self.records
            .iter()
            .position(|r| r.id == id)
            .ok_or(RunError::MissingRun(id))
    }
    fn storage_ready(&self) -> Result<(), RunError> {
        match &self.storage_error {
            Some(error) => Err(RunError::Storage(error.clone())),
            None => Ok(()),
        }
    }
    fn session_ready(&self) -> Result<(), RunError> {
        if !self.hub.is_alive() {
            return Err(RunError::DriverStopped);
        }
        if !self.connected || !matches!(self.connection().state, ConnectionState::Connected) {
            return Err(RunError::NotConnected);
        }
        Ok(())
    }
    fn persist(&mut self) -> Result<(), RunError> {
        self.publish();
        self.storage_ready()?;
        let value = match codec::encode(&self.workspace, &self.records, self.next_id) {
            Ok(value) => value,
            Err(error) => {
                if let RunError::Storage(cause) = &error {
                    self.storage_error = Some(cause.clone());
                }
                self.publish();
                return Err(error);
            }
        };
        let Some(store) = &mut self.store else {
            return Err(RunError::NotConnected);
        };
        let result = if self.records.iter().any(|r| r.retained) {
            store.write(&value)
        } else {
            store.clear()
        };
        if let Err(error) = result {
            self.storage_error = Some(error.clone());
            self.publish();
            return Err(RunError::Storage(error));
        }
        Ok(())
    }

    /// Explicit user connection. Reuses no stale session and opens at most one
    /// process. Drive EventDriver concurrently, including during close/prepare.
    pub async fn connect(&mut self, executable: Option<PathBuf>) -> Result<(), RunError> {
        self.storage_ready()?;
        if !self.hub.is_alive() {
            return Err(RunError::DriverStopped);
        }
        self.stop_observing();
        self.connected = false;
        self.debug_assessment = None;
        self.executable = executable.clone();
        self.publish();
        self.backend.close().await.map_err(RunError::Close)?;
        self.hub
            .wait_detached()
            .await
            .map_err(|_| RunError::DriverStopped)?;
        let connected = self
            .backend
            .connect(executable, self.workspace.clone())
            .await?;
        self.hub
            .attach(connected.events, connected.termination)
            .map_err(|_| RunError::DriverStopped)?;
        self.backend.prepare().await?;
        self.connected = true;
        self.assess_debug();
        self.publish();
        self.session_ready()
    }

    /// A restored job is stopped. Only this explicit user operation reconnects
    /// and sends one get for that exact identifier, never another start.
    pub async fn reconnect(
        &mut self,
        executable: Option<PathBuf>,
        id: RunId,
        now: Duration,
    ) -> Result<(), RunError> {
        let index = self.index(id)?;
        if self.records[index].job.is_none() {
            return Err(RunError::NoJob(id));
        }
        self.connect(executable).await?;
        self.observing = Some(id);
        self.records[index].observation = Observation::Watching;
        self.publish();
        self.query(id, now).await
    }

    /// Explicitly observe a saved identifier on the current prepared session.
    /// Does not connect, restart, cancel, or change the session executable.
    pub async fn resume_observing(&mut self, id: RunId, now: Duration) -> Result<(), RunError> {
        self.session_ready()?;
        let index = self.index(id)?;
        if self.records[index].job.is_none() {
            return Err(RunError::NoJob(id));
        }
        self.stop_observing();
        self.observing = Some(id);
        self.records[index].observation = Observation::Watching;
        self.publish();
        self.query(id, now).await
    }

    pub fn start_availability(
        &self,
        disk: &DiskSnapshot,
        document: &Document,
    ) -> Result<(), RunError> {
        self.storage_ready()?;
        if let Some(record) = self.records.iter().find(|r| r.blocks_start()) {
            return Err(RunError::Blocked(record.id));
        }
        saved_document_bytes(disk, document)?;
        self.session_ready()?;
        self.backend.feature(Feature::Start)?;
        Ok(())
    }

    /// All optional inputs must have been explicitly confirmed by the user.
    /// The document and stamp must come from the same published model snapshot;
    /// only the document service can associate its editor/document identities.
    /// First poll writes an Unknown-compatible intent before enqueueing once.
    /// Dropping this future does not undo that intent or send cancellation.
    pub fn start<'a>(
        &'a mut self,
        disk: &DiskSnapshot,
        document: &Document,
        stamp: RevisionStamp,
        input: MockRun,
        now: Duration,
    ) -> impl std::future::Future<Output = Result<RunId, RunError>> + use<'a> {
        let availability = self.start_availability(disk, document);
        let disk = disk.clone();
        let source = RunSource {
            path: disk.path().to_path_buf(),
            bytes: Arc::from(document.as_bytes()),
            revision_label: format!("{:?}", stamp.revision()),
            revision: Some(stamp.revision()),
            stamp: Some(stamp),
            authoring: None,
        };
        async move {
            availability?;
            match detect_change(&disk) {
                Detection::Unchanged(_) => {}
                other => return Err(RunError::ExternalChange(Box::new(other))),
            }
            if input.script != disk.path() {
                return Err(RunError::ScriptMismatch);
            }
            self.start_owned(source, input, now, None).await
        }
    }

    async fn start_owned(
        &mut self,
        source: RunSource,
        input: MockRun,
        now: Duration,
        debug: Option<debug::DebugLaunch>,
    ) -> Result<RunId, RunError> {
        let debug_knowledge = debug.as_ref().map(|_| self.debug_ready()).transpose()?;
        for path in std::iter::once(&input.script)
            .chain(input.bench_config.iter())
            .chain(input.elf_path.iter())
        {
            if path.to_str().is_none() {
                return Err(RunError::NonUnicodePath(path.clone()));
            }
        }
        let id = RunId(self.next_id);
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or(RunError::IdentifierExhausted)?;
        self.stop_observing();
        self.records.push(RunRecord {
            id,
            source,
            input: input.clone(),
            start: StartState::Requesting,
            start_evidence: Evidence::default(),
            job: None,
            status: None,
            observation: Observation::Stopped,
            last_query: None,
            query_evidence: Evidence::default(),
            snapshot: None,
            snapshot_evidence: Evidence::default(),
            cancel_attempted: false,
            cancel_outcome: None,
            cancel_evidence: Evidence::default(),
            summary_attempted: false,
            result: ResultState::BeforeSummary,
            summary_evidence: Evidence::default(),
            disagreement: None,
            retained: true,
            debug_start: debug.as_ref().map(|d| d.metadata.clone()),
            debug: None,
            debug_error: None,
        });
        let index = self.records.len() - 1;
        self.persist()?;
        let pending =
            match if let Some((launch, knowledge)) = debug.as_ref().zip(debug_knowledge.as_ref()) {
                self.backend
                    .start_debug(
                        knowledge.snapshot.capabilities(),
                        input,
                        hbs_hilbench::DebugOptions {
                            pause_on_entry: launch.metadata.pause_on_entry,
                            breakpoints: debug_bridge::breakpoints(&launch.metadata.breakpoints),
                        },
                    )
                    .map(|pending| {
                        Box::pin(async move {
                            let response = pending.await;
                            let call = response.request.call;
                            JobResponse {
                                request: StartRecord {
                                    call: JobRecord {
                                        feature: Feature::Start,
                                        workspace: call.workspace,
                                        protocol_version: call.protocol_version,
                                        tool: call.tool,
                                        arguments: call.arguments,
                                    },
                                    input: response.request.input,
                                    sent_script: response.request.sent_script,
                                },
                                outcome: response.outcome,
                                response: response.response,
                                contracts: response.contracts,
                            }
                        }) as JobPending<StartRecord, StartOutcome>
                    })
                    .map_err(|error| {
                        self.records[index].start = StartState::DebugUnavailable(error.clone());
                        RunError::from(DebugError::Client(error))
                    })
            } else {
                self.backend.start(input).map_err(|error| {
                    self.records[index].start = StartState::Unavailable(error.clone());
                    RunError::from(error)
                })
            } {
                Ok(pending) => pending,
                Err(error) => {
                    self.records[index].retained = false;
                    self.persist()?;
                    return Err(error);
                }
            };
        let mut guard = StartWait {
            state: &mut self.records[index].start,
            observer: self.observer.clone(),
            id,
            complete: false,
        };
        let response = pending.await;
        guard.complete = true;
        drop(guard);
        self.records[index].start_evidence = codec::start_evidence(&response);
        match response.outcome {
            StartOutcome::Started(job) => {
                let record = &mut self.records[index];
                record.start = StartState::Started;
                record.job = Some(job.id.clone());
                record.status = Some(job.status.clone());
                record.observation = Observation::Watching;
                self.observing = Some(id);
                // Even terminal start replies need a get snapshot for SUMMARY.
                self.next_query = Some(now);
                if let Some(launch) = debug {
                    match self.attach_debug(
                        id,
                        &job.id,
                        launch.plan,
                        &launch.metadata.breakpoints,
                        Some(true),
                    ) {
                        Ok(()) => match job.debug() {
                            Ok(Some(value)) => {
                                self.live_mut(id)?.observe(job.id.as_str(), &value);
                            }
                            Ok(None) => {}
                            Err(error) => {
                                self.live_mut(id)?.error = Some(DebugError::StartSnapshot(error))
                            }
                        },
                        Err(RunError::Debug(error)) => {
                            self.records[index].debug_error = Some(*error)
                        }
                        Err(error) => return Err(error),
                    };
                }
            }
            StartOutcome::NotStarted(reason) => {
                self.records[index].start = StartState::NotStarted(reason);
                self.records[index].retained = false;
            }
            StartOutcome::Unknown(_) => self.records[index].start = StartState::Unknown,
        }
        self.persist()?;
        Ok(id)
    }

    pub fn stop_observing(&mut self) {
        if let Some(id) = self.observing.take()
            && let Ok(index) = self.index(id)
        {
            let record = &mut self.records[index];
            if !record.terminal_observed() {
                record.observation = Observation::Stopped;
            }
        }
        self.next_query = None;
        self.publish();
    }

    pub fn query_due(&self, now: Duration) -> bool {
        self.session_ready().is_ok()
            && self
                .observing
                .and_then(|id| self.record(id))
                .is_some_and(|record| {
                    matches!(record.observation, Observation::Watching)
                        && !record.terminal_observed()
                })
            && self.next_query.is_some_and(|due| now >= due)
    }

    /// Caller-injected monotone time; no sleep, timer, or autonomous loop.
    pub async fn poll_job(&mut self, now: Duration) -> Result<bool, RunError> {
        if !self.query_due(now) {
            return Ok(false);
        }
        if let Some(id) = self.observing {
            self.query(id, now).await?;
            return Ok(true);
        }
        Ok(false)
    }

    async fn query(&mut self, id: RunId, now: Duration) -> Result<(), RunError> {
        self.session_ready()?;
        let index = self.index(id)?;
        let job = self.records[index].job.clone().ok_or(RunError::NoJob(id))?;
        self.next_query = now.checked_add(QUERY_INTERVAL);
        let response = self.backend.get(job)?.await;
        let record = &mut self.records[index];
        record.query_evidence = codec::query_evidence(&response);
        match &response.outcome {
            GetJobOutcome::Snapshot(snapshot) => {
                record.status = Some(snapshot.status.clone());
                record.snapshot = Some(snapshot.clone());
                record.snapshot_evidence = record.query_evidence.clone();
                if snapshot.status.is_terminal() {
                    record.observation = Observation::Terminal;
                }
            }
            GetJobOutcome::NotFound(reason) => {
                record.observation = Observation::NotFound(reason.clone());
                self.next_query = None;
            }
            GetJobOutcome::Envelope(_) | GetJobOutcome::Failed(_) => {}
        }
        record.last_query = Some(response.outcome);
        let observed_terminal_now = matches!(&record.last_query,
            Some(GetJobOutcome::Snapshot(job)) if job.status.is_terminal());
        // Save terminal before SUMMARY, and not-found before closing. Active
        // snapshots need no per-second disk write; the start record blocks.
        if record.terminal_observed() || matches!(record.observation, Observation::NotFound(_)) {
            self.persist()?;
        }
        if let Some(GetJobOutcome::Snapshot(snapshot)) = self.records[index].last_query.clone()
            && let Err(error) = self.observe_debug_job(id, &snapshot).await
        {
            match error {
                RunError::Debug(error) => self.records[index].debug_error = Some(*error),
                error => return Err(error),
            }
        }
        self.publish();
        if observed_terminal_now {
            self.next_query = None;
            self.collect_summary(id).await?;
        }
        Ok(())
    }

    /// Enqueue once and release the model borrow immediately. The caller can
    /// continue polling the job while cancellation is still unanswered.
    pub fn request_cancel(&mut self, id: RunId) -> Result<PendingCancel, RunError> {
        self.storage_ready()?;
        self.session_ready()?;
        let index = self.index(id)?;
        let record = &self.records[index];
        let job = record.job.clone().ok_or(RunError::NoJob(id))?;
        if record.cancel_attempted || record.terminal_observed() {
            return Err(RunError::AlreadyRequested);
        }
        self.backend.feature(Feature::Cancel)?;
        self.records[index].cancel_attempted = true;
        self.persist()?;
        let pending = self.backend.cancel(job)?;
        Ok(PendingCancel {
            id,
            owner: Arc::clone(&self.owner),
            pending,
        })
    }

    /// Apply a completed owned request. Forgetting a record before its reply
    /// arrives returns MissingRun; it never recreates a forgotten record.
    pub fn finish_cancel(&mut self, reply: CancelReply) -> Result<(), RunError> {
        let CancelReply {
            id,
            owner,
            response,
        } = reply;
        if !Arc::ptr_eq(&owner, &self.owner) {
            return Err(RunError::WrongModel);
        }
        let index = self.index(id)?;
        self.records[index].cancel_evidence = codec::cancel_evidence(&response);
        self.records[index].cancel_outcome = Some(response.outcome);
        self.persist()
    }

    pub async fn cancel(&mut self, id: RunId) -> Result<(), RunError> {
        let response = self.request_cancel(id)?.await;
        self.finish_cancel(response)
    }

    async fn collect_summary(&mut self, id: RunId) -> Result<(), RunError> {
        let index = self.index(id)?;
        if self.records[index].summary_attempted {
            return Ok(());
        }
        let Some(job) = self.records[index]
            .snapshot
            .clone()
            .filter(|j| j.status.is_terminal())
        else {
            return Ok(());
        };
        self.records[index].summary_attempted = true;
        self.records[index].result = ResultState::Requested;
        self.persist()?;
        let pending = match self.backend.summary(&job) {
            Ok(pending) => pending,
            Err(error) => {
                self.records[index].summary_evidence.detail = Some(format!("{error:?}"));
                self.records[index].result = ResultState::Unavailable(error);
                self.persist()?;
                return Ok(());
            }
        };
        let response = pending.await;
        let record = &mut self.records[index];
        record.summary_evidence = codec::summary_evidence(&response);
        if let SummaryOutcome::Summary(summary) = &response.outcome {
            record.disagreement = summary.facts.reported_passed().and_then(|passed| {
                let disagrees = match job.status.state {
                    JobState::Passed => !passed,
                    JobState::Failed | JobState::Error | JobState::Cancelled => passed,
                    _ => false,
                };
                disagrees.then(|| SummaryDisagreement {
                    job_status: job.status.clone(),
                    reported_passed: passed,
                })
            });
            record.retained = false;
        }
        record.result = ResultState::Received(Box::new(response.outcome));
        self.persist()
    }

    /// Explicit user resolution only. Sends neither cancel nor start.
    pub fn forget(&mut self, id: RunId) -> Result<RunRecord, RunError> {
        self.storage_ready()?;
        let index = self.index(id)?;
        let was_retained = self.records[index].retained;
        self.records[index].retained = false;
        if let Err(error) = self.persist() {
            self.records[index].retained = was_retained;
            return Err(error);
        }
        if self.observing == Some(id) {
            self.stop_observing();
        }
        let record = self.records.remove(index);
        self.selected_results.remove(&id.0);
        self.live_runs.retain(|(key, _)| *key != id);
        self.publish();
        Ok(record)
    }

    pub async fn close(&mut self) -> Result<(), RunError> {
        self.stop_observing();
        self.connected = false;
        self.debug_assessment = None;
        self.publish();
        self.backend.close().await.map_err(RunError::Close)
    }
}

/// Shared saved-input rule for runs and inspections. Return the newly observed
/// disk bytes, never synthesize a saved copy from editor contents.
pub(crate) fn saved_document_bytes(
    disk: &DiskSnapshot,
    document: &Document,
) -> Result<Arc<[u8]>, RunError> {
    match disk.state() {
        DiskState::File { contents, .. } if contents.bytes.as_ref() == document.as_bytes() => {}
        _ => return Err(RunError::UnsavedChanges),
    }
    let observation = detect_change(disk);
    if let Detection::Unchanged(current) = &observation
        && let DiskState::File { contents, .. } = current.state()
    {
        return Ok(contents.bytes.clone());
    }
    Err(RunError::ExternalChange(Box::new(observation)))
}
