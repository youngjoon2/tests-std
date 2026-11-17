//! Background orchestration of the proposal-only mock live debugger.
use super::debug_bridge as bridge;
use super::*;
use crate::knowledge::LoadedKnowledge;
use hbs_debug as live;
use hbs_hilbench as io;
use hbs_plan::{Plan, SlotKey};

pub use bridge::TranslationError;

#[derive(Clone, Debug, Default)]
pub enum DebugSupport {
    #[default]
    KnowledgeAbsent,
    ExecutableMismatch {
        knowledge: PathBuf,
        connected: Option<PathBuf>,
    },
    NotConnected,
    Client(io::DebugAvailability),
}
impl DebugSupport {
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Client(value) if value.result.is_ok())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakpointInput {
    Row(hbs_doc::RowId),
    Slot(SlotKey),
}

#[derive(Clone, Debug)]
pub struct DebugStart {
    pub pause_on_entry: bool,
    pub breakpoints: Vec<BreakpointInput>,
}

/// Studio checkpoint metadata, not a hilbench wire object. Always the initial sent set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugStartMetadata {
    pub pause_on_entry: bool,
    pub breakpoints: live::SlotBreakpoints,
}

/// A current CSV snapshot, or the generated CSV and original authoring bytes.
/// IDs are only interpreted within this document, never against the execution copy.
#[derive(Clone, Debug)]
pub struct DebugDocument {
    pub document: Arc<Document>,
    pub authoring_bytes: Option<Arc<[u8]>>,
}
impl DebugDocument {
    pub fn csv(document: Arc<Document>) -> Self {
        Self {
            document,
            authoring_bytes: None,
        }
    }
    pub fn authoring(source: &crate::authoring::AuthoringSnapshot) -> Result<Self, RunError> {
        let plan = source
            .plan
            .as_ref()
            .map_err(|e| RunError::Authoring(Box::new(AuthoringRunError::NoPlan(e.clone()))))?;
        Ok(Self {
            document: plan.document.clone(),
            authoring_bytes: Some(Arc::from(source.source.as_bytes())),
        })
    }
}

#[derive(Clone, Debug)]
pub enum DebugError {
    Support(DebugSupport),
    Client(io::DebugUnavailable),
    NoSession,
    InitialBreakpointsAbsent,
    ControlEvidenceAbsent,
    RowAbsent(hbs_doc::RowId),
    RowUnplaced {
        row: hbs_doc::RowId,
        gaps: Vec<hbs_plan::OrderGap>,
    },
    /// Owned rendering of the complete hbs_debug::Unavailable reason, including tokens.
    OperationUnavailable(String),
    Translation(TranslationError),
    Session(live::LiveError),
    Source(String),
    StartSnapshot(io::ErrorKind),
    EventsRejected(io::JobRejection),
    EventsFailed(io::JobFailure),
}
impl From<DebugError> for RunError {
    fn from(value: DebugError) -> Self {
        Self::Debug(Box::new(value))
    }
}

#[derive(Clone, Debug)]
pub enum PositionEvidence {
    AwaitingSnapshot,
    Snapshot(live::LiveSnapshot),
    SlotStarted {
        snapshot: live::LiveSnapshot,
        event: live::LiveEvent,
    },
    SlotFinished {
        snapshot: live::LiveSnapshot,
        started: live::LiveEvent,
        finished: live::LiveEvent,
    },
    UnlocatedEvent {
        snapshot: live::LiveSnapshot,
        event: live::LiveEvent,
    },
    Terminal(live::TerminalObservation),
}
#[derive(Clone, Debug)]
pub struct DebugPosition {
    pub source: live::Source,
    pub job_id: String,
    pub location: live::Location,
    pub evidence: PositionEvidence,
    pub contract_notice: &'static str,
}
impl From<live::LivePosition<'_>> for DebugPosition {
    fn from(p: live::LivePosition<'_>) -> Self {
        use live::LiveEvidence as E;
        Self {
            source: p.source,
            job_id: p.job_id.into(),
            location: p.location,
            contract_notice: p.contract_notice,
            evidence: match p.evidence {
                E::AwaitingSnapshot => PositionEvidence::AwaitingSnapshot,
                E::Snapshot(s) => PositionEvidence::Snapshot(s.clone()),
                E::SlotStarted { snapshot, event } => PositionEvidence::SlotStarted {
                    snapshot: snapshot.clone(),
                    event: event.clone(),
                },
                E::SlotFinished {
                    snapshot,
                    started,
                    finished,
                } => PositionEvidence::SlotFinished {
                    snapshot: snapshot.clone(),
                    started: started.clone(),
                    finished: finished.clone(),
                },
                E::UnlocatedEvent { snapshot, event } => PositionEvidence::UnlocatedEvent {
                    snapshot: snapshot.clone(),
                    event: event.clone(),
                },
                E::Terminal(t) => PositionEvidence::Terminal(t.clone()),
            },
        }
    }
}

#[derive(Clone, Debug)]
pub struct LiveRunSnapshot {
    pub position: DebugPosition,
    pub operations: Vec<(live::Operation, Result<(), String>)>,
    pub breakpoint_availability: Result<(), String>,
    pub breakpoints: live::SlotBreakpoints,
    pub breakpoint_resolutions: Vec<live::LiveBreakpointResolution>,
    pub received_breakpoints: Option<Vec<live::VerifiedBreakpoint>>,
    pub breakpoint_difference: Option<live::BreakpointDifference>,
    pub events: Vec<live::LiveEvent>,
    pub dropped_events: u64,
    pub after_seq: live::Number,
    pub snapshot: Option<live::LiveSnapshot>,
    pub terminal: Option<live::TerminalObservation>,
    pub last_control: Option<live::ControlRecord>,
    pub control_evidence: Evidence,
    pub events_evidence: Evidence,
    pub error: Option<DebugError>,
    pub events_stopped: Option<DebugError>,
    /// None after reopening until a current document is explicitly supplied.
    pub document_matches: Option<bool>,
}

pub(super) struct LiveRun {
    pub session: live::Session<live::Live>,
    pub(super) error: Option<DebugError>,
    events_stopped: Option<DebugError>,
    control_evidence: Evidence,
    events_evidence: Evidence,
    document_matches: Option<bool>,
}
impl LiveRun {
    pub(super) fn snapshot(&self) -> LiveRunSnapshot {
        let s = &self.session;
        LiveRunSnapshot {
            position: s.position().into(),
            operations: [
                live::Operation::Continue,
                live::Operation::StepOver,
                live::Operation::StepOut,
                live::Operation::StepIn,
                live::Operation::Pause,
                live::Operation::Stop,
            ]
            .into_iter()
            .map(|op| (op, s.availability(op).map_err(|r| format!("{r:?}"))))
            .collect(),
            breakpoint_availability: s.breakpoint_availability().map_err(|r| format!("{r:?}")),
            breakpoints: s.breakpoints().clone(),
            breakpoint_resolutions: s.breakpoint_resolutions().collect(),
            received_breakpoints: s.received_breakpoints().map(<[_]>::to_vec),
            breakpoint_difference: s.breakpoint_difference(),
            events: s.events().cloned().collect(),
            dropped_events: s.dropped_events(),
            after_seq: s.after_seq().clone(),
            snapshot: s.snapshot().cloned(),
            terminal: s.terminal().cloned(),
            last_control: s.last_control().cloned(),
            error: self.error.clone(),
            events_stopped: self.events_stopped.clone(),
            control_evidence: self.control_evidence.clone(),
            events_evidence: self.events_evidence.clone(),
            document_matches: self.document_matches,
        }
    }
    pub(super) fn observe(&mut self, job: &str, value: &io::DebugSnapshot) -> bool {
        match bridge::snapshot(value)
            .map_err(DebugError::Translation)
            .and_then(|s| {
                self.session
                    .observe_snapshot(job, s)
                    .map_err(DebugError::Session)
            }) {
            Ok(()) => true,
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }
}

pub struct PendingDebugControl {
    id: RunId,
    request: live::ControlRequest,
    owner: Arc<()>,
    pending: JobPending<io::DebugRecord, io::DebugControlOutcome>,
}
pub struct DebugControlReply {
    id: RunId,
    request: live::ControlRequest,
    owner: Arc<()>,
    response: JobResponse<io::DebugRecord, io::DebugControlOutcome>,
}
impl std::future::Future for PendingDebugControl {
    type Output = DebugControlReply;
    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let id = self.id;
        let request = self.request.clone();
        let owner = self.owner.clone();
        self.pending
            .as_mut()
            .poll(cx)
            .map(|response| DebugControlReply {
                id,
                request,
                owner,
                response,
            })
    }
}

pub(super) struct DebugLaunch {
    pub metadata: DebugStartMetadata,
    pub plan: Arc<Plan>,
}

impl RunModel {
    /// Called on knowledge changes through RunService::execute. No CLI query or capability cache.
    pub fn set_debug_knowledge(&mut self, knowledge: Option<Arc<LoadedKnowledge>>) {
        self.debug_knowledge = knowledge;
        self.assess_debug();
        self.publish();
    }
    pub(super) fn assess_debug(&mut self) {
        self.debug_assessment = self
            .debug_knowledge
            .as_ref()
            .filter(|k| {
                self.session_ready().is_ok()
                    && self.executable.as_ref() == Some(&k.source.executable)
            })
            .map(|k| self.backend.debug_availability(k.snapshot.capabilities()));
    }
    pub fn debug_support(&self) -> DebugSupport {
        let Some(knowledge) = &self.debug_knowledge else {
            return DebugSupport::KnowledgeAbsent;
        };
        if self.session_ready().is_err() {
            return DebugSupport::NotConnected;
        }
        if self.executable.as_ref() != Some(&knowledge.source.executable) {
            return DebugSupport::ExecutableMismatch {
                knowledge: knowledge.source.executable.clone(),
                connected: self.executable.clone(),
            };
        }
        self.debug_assessment
            .clone()
            .map(DebugSupport::Client)
            .unwrap_or(DebugSupport::NotConnected)
    }
    pub(super) fn debug_ready(&self) -> Result<Arc<LoadedKnowledge>, RunError> {
        let support = self.debug_support();
        if !support.is_available() {
            return Err(DebugError::Support(support).into());
        }
        self.debug_knowledge
            .clone()
            .ok_or_else(|| DebugError::Support(DebugSupport::KnowledgeAbsent).into())
    }
    pub fn debug_start_availability(
        &self,
        disk: &DiskSnapshot,
        document: &Document,
    ) -> Result<(), RunError> {
        self.start_availability(disk, document)?;
        self.debug_ready()?;
        Ok(())
    }
    pub fn authoring_debug_start_availability(
        &self,
        source: &crate::authoring::AuthoringSnapshot,
    ) -> Result<(), RunError> {
        self.authoring_start_availability(source)?;
        self.debug_ready()?;
        Ok(())
    }
    fn resolve_breakpoints(
        &self,
        document: &Document,
        inputs: &[BreakpointInput],
    ) -> Result<live::SlotBreakpoints, RunError> {
        let plan = hbs_plan::calculate(
            document,
            self.debug_knowledge.as_ref().map(|k| k.catalog.as_ref()),
        );
        let mut keys = Vec::new();
        for input in inputs {
            keys.push(match *input {
                BreakpointInput::Slot(key) => key,
                BreakpointInput::Row(row) => {
                    if !plan.rows.iter().any(|r| r.id == row) {
                        return Err(DebugError::RowAbsent(row).into());
                    }
                    plan.slots
                        .iter()
                        .find(|s| s.rows.contains(&row))
                        .map(|s| s.key)
                        .ok_or_else(|| DebugError::RowUnplaced {
                            row,
                            gaps: plan.order.gaps.clone(),
                        })?
                }
            });
        }
        Ok(live::SlotBreakpoints::new(keys))
    }
    pub(super) fn debug_launch(
        &self,
        source: &RunSource,
        current: &Document,
        options: DebugStart,
    ) -> Result<DebugLaunch, RunError> {
        self.debug_ready()?;
        let metadata = DebugStartMetadata {
            pause_on_entry: options.pause_on_entry,
            breakpoints: self.resolve_breakpoints(current, &options.breakpoints)?,
        };
        Ok(DebugLaunch {
            metadata,
            plan: self.execution_plan(source)?,
        })
    }
    fn execution_plan(&self, source: &RunSource) -> Result<Arc<Plan>, RunError> {
        let doc =
            Document::parse(&source.bytes).map_err(|e| DebugError::Source(format!("{e:?}")))?;
        Ok(Arc::new(hbs_plan::calculate(
            &doc,
            self.debug_knowledge.as_ref().map(|k| k.catalog.as_ref()),
        )))
    }
    pub fn start_debug<'a>(
        &'a mut self,
        disk: &DiskSnapshot,
        document: &Document,
        stamp: RevisionStamp,
        input: MockRun,
        options: DebugStart,
        now: Duration,
    ) -> impl std::future::Future<Output = Result<RunId, RunError>> + use<'a> {
        let disk = disk.clone();
        let document = document.clone();
        async move {
            self.debug_start_availability(&disk, &document)?;
            if input.script != disk.path() {
                return Err(RunError::ScriptMismatch);
            }
            let source = RunSource {
                path: disk.path().to_owned(),
                bytes: Arc::from(document.as_bytes()),
                revision_label: format!("{:?}", stamp.revision()),
                revision: Some(stamp.revision()),
                stamp: Some(stamp),
                authoring: None,
            };
            let launch = self.debug_launch(&source, &document, options)?;
            self.start_owned(source, input, now, Some(launch)).await
        }
    }
    pub(super) fn attach_debug(
        &mut self,
        id: RunId,
        job: &JobId,
        plan: Arc<Plan>,
        sent: &live::SlotBreakpoints,
        matches: Option<bool>,
    ) -> Result<(), RunError> {
        let session = live::Session::start_live(plan, job.as_str().into(), sent)
            .map_err(DebugError::Session)?;
        self.live_runs.push((
            id,
            LiveRun {
                session,
                error: None,
                events_stopped: None,
                control_evidence: Evidence::default(),
                events_evidence: Evidence::default(),
                document_matches: matches,
            },
        ));
        Ok(())
    }
    pub(super) fn live_mut(&mut self, id: RunId) -> Result<&mut LiveRun, RunError> {
        self.live_runs
            .iter_mut()
            .find(|(key, _)| *key == id)
            .map(|(_, s)| s)
            .ok_or_else(|| DebugError::NoSession.into())
    }
    pub fn debug_session(&self, id: RunId) -> Option<&live::Session<live::Live>> {
        self.live_runs
            .iter()
            .find(|(key, _)| *key == id)
            .map(|(_, s)| &s.session)
    }
    /// Explicit document-change input; comparison is byte-based, never RowId/revision inference.
    pub fn observe_debug_document(
        &mut self,
        id: RunId,
        current: Option<&DebugDocument>,
    ) -> Result<(), RunError> {
        let source = &self.records[self.index(id)?].source;
        let matches = current.map(|c| {
            source.bytes.as_ref() == c.document.as_bytes()
                && match (&source.authoring, &c.authoring_bytes) {
                    (None, None) => true,
                    (Some(a), Some(b)) => a.bytes == *b,
                    _ => false,
                }
        });
        self.live_mut(id)?.document_matches = matches;
        self.publish();
        Ok(())
    }
    pub fn request_debug_control(
        &mut self,
        id: RunId,
        operation: live::Operation,
    ) -> Result<PendingDebugControl, RunError> {
        let knowledge = self.debug_ready()?;
        let request = match self.live_mut(id)?.session.execute(operation).outcome {
            live::OperationOutcome::Requested(request) => request,
            live::OperationOutcome::Unavailable(reason) => {
                return Err(DebugError::OperationUnavailable(format!("{reason:?}")).into());
            }
            _ => {
                return Err(
                    DebugError::Source("live operation did not return a request".into()).into(),
                );
            }
        };
        self.send_debug_control(id, request, &knowledge)
    }
    pub fn request_debug_breakpoints(
        &mut self,
        id: RunId,
        current: &DebugDocument,
        inputs: &[BreakpointInput],
    ) -> Result<PendingDebugControl, RunError> {
        let knowledge = self.debug_ready()?;
        self.observe_debug_document(id, Some(current))?;
        let keys = self.resolve_breakpoints(&current.document, inputs)?;
        let request = self
            .live_mut(id)?
            .session
            .replace_breakpoints(&keys)
            .map_err(|reason| DebugError::OperationUnavailable(format!("{reason:?}")))?;
        self.send_debug_control(id, request, &knowledge)
    }
    fn send_debug_control(
        &mut self,
        id: RunId,
        request: live::ControlRequest,
        knowledge: &LoadedKnowledge,
    ) -> Result<PendingDebugControl, RunError> {
        self.publish(); // Issued, even when the caller abandons the future.
        let control = bridge::control(&request.control).map_err(DebugError::Translation)?;
        let pending = match self.backend.debug_control(
            knowledge.snapshot.capabilities(),
            JobId::from_saved(request.job_id.clone()),
            control,
        ) {
            Ok(pending) => pending,
            Err(error) => {
                let failure = DebugError::Client(error);
                let run = self.live_mut(id)?;
                run.session
                    .observe_control(
                        &request.job_id,
                        request.id,
                        live::ControlOutcome::Unknown {
                            raw: format!("{failure:?}"),
                        },
                    )
                    .map_err(DebugError::Session)?;
                run.error = Some(failure.clone());
                self.publish();
                return Err(failure.into());
            }
        };
        Ok(PendingDebugControl {
            id,
            request,
            owner: self.owner.clone(),
            pending,
        })
    }
    pub fn finish_debug_control(&mut self, reply: DebugControlReply) -> Result<(), RunError> {
        if !Arc::ptr_eq(&reply.owner, &self.owner) {
            return Err(RunError::WrongModel);
        }
        self.index(reply.id)?;
        let failure = match &reply.response.outcome {
            io::DebugControlOutcome::Unknown(e) => Some(e),
            _ => None,
        };
        let evidence = codec::evidence(
            reply.response.request.arguments.as_str(),
            reply.response.response.as_ref(),
            failure,
        );
        let Some(raw) = evidence.response.as_deref().or(evidence.detail.as_deref()) else {
            self.live_mut(reply.id)?.error = Some(DebugError::ControlEvidenceAbsent);
            self.publish();
            return Err(DebugError::ControlEvidenceAbsent.into());
        };
        let run = self.live_mut(reply.id)?;
        // Correlation must succeed before the accepted response can update any state.
        run.session
            .observe_control(
                &reply.request.job_id,
                reply.request.id,
                bridge::outcome(&reply.response.outcome, raw),
            )
            .map_err(DebugError::Session)?;
        run.control_evidence = evidence;
        if let io::DebugControlOutcome::Accepted(accepted) = &reply.response.outcome {
            run.observe(&reply.request.job_id, &accepted.debug);
        }
        self.publish();
        Ok(())
    }
    pub async fn debug_control(
        &mut self,
        id: RunId,
        operation: live::Operation,
    ) -> Result<(), RunError> {
        let reply = self.request_debug_control(id, operation)?.await;
        self.finish_debug_control(reply)
    }
    pub(super) async fn observe_debug_job(
        &mut self,
        id: RunId,
        snapshot: &JobSnapshot,
    ) -> Result<(), RunError> {
        if self.debug_session(id).is_none() {
            // Format 1/2 records can first be identified by a received debug object.
            if snapshot.debug.is_none() {
                return Ok(());
            }
            let record = &self.records[self.index(id)?];
            let sent = record
                .debug_start
                .as_ref()
                .ok_or(DebugError::InitialBreakpointsAbsent)?
                .breakpoints
                .clone();
            let plan = self.execution_plan(&record.source)?;
            self.attach_debug(id, &snapshot.id, plan, &sent, None)?;
        }
        let job = snapshot.id.as_str();
        let run = self.live_mut(id)?;
        let valid = snapshot
            .debug
            .as_ref()
            .is_some_and(|debug| run.observe(job, debug));
        let last = valid
            .then(|| {
                run.session
                    .snapshot()
                    .and_then(|s| s.last_event_seq.clone())
            })
            .flatten();
        if snapshot.status.is_terminal() && run.session.terminal().is_none() {
            run.session
                .observe_terminal(
                    job,
                    live::TerminalObservation {
                        status: snapshot.status.raw.clone(),
                        raw: snapshot.data.as_str().into(),
                    },
                )
                .map_err(DebugError::Session)?;
        }
        self.publish();
        let run = self.live_mut(id)?;
        if run.events_stopped.is_some() || !last.is_some_and(|last| last > *run.session.after_seq())
        {
            return Ok(());
        }
        let after_seq =
            bridge::wire_number(run.session.after_seq()).map_err(DebugError::Translation)?;
        let knowledge = match self.debug_ready() {
            Ok(k) => k,
            Err(RunError::Debug(e)) => {
                self.live_mut(id)?.error = Some(*e);
                self.publish();
                return Ok(());
            }
            Err(e) => return Err(e),
        };
        let pending = match self.backend.debug_events(
            knowledge.snapshot.capabilities(),
            snapshot.id.clone(),
            io::DebugEventsRequest {
                after_seq,
                limit: None,
                wait_ms: None,
            },
        ) {
            Ok(p) => p,
            Err(error) => {
                self.live_mut(id)?.events_stopped = Some(DebugError::Client(error));
                self.publish();
                return Ok(());
            }
        };
        let response = pending.await;
        let failure = match &response.outcome {
            io::DebugEventsOutcome::Failed(e) => Some(e),
            _ => None,
        };
        let run = self.live_mut(id)?;
        run.events_evidence = codec::evidence(
            response.request.arguments.as_str(),
            response.response.as_ref(),
            failure,
        );
        let result = match response.outcome {
            io::DebugEventsOutcome::Events(page) => page
                .events
                .iter()
                .map(bridge::event)
                .collect::<Result<Vec<_>, _>>()
                .map_err(DebugError::Translation)
                .and_then(|events| {
                    run.session
                        .observe_events(job, events)
                        .map_err(DebugError::Session)
                }),
            io::DebugEventsOutcome::Rejected(reason) => Err(DebugError::EventsRejected(reason)),
            io::DebugEventsOutcome::Failed(error) => Err(DebugError::EventsFailed(error)),
        };
        if let Err(error) = result {
            run.events_stopped = Some(error);
        }
        self.publish();
        Ok(())
    }
}
