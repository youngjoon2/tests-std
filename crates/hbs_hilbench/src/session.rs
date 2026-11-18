use crate::*;
use hbs_rpc::{
    Exit, LaunchSpec,
    mcp::{McpClient, McpError, McpEvents, ServerInfo, ToolList},
};
use std::{
    future::Future,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectPathProblem {
    Empty,
    Relative,
    NonUnicode,
    DevicePath,
    AmbiguousComponent,
    EscapesRoot,
    OutsideWorkspace,
    WorkspaceItself,
}

#[derive(Clone, Debug)]
pub enum UnavailableReason {
    MissingExecutable,
    Workspace(InspectPathProblem),
    File(InspectPathProblem),
    Execution(hbs_rpc::Error),
    Mcp(McpError),
    Shape(ErrorKind),
    ToolAbsent,
    AmbiguousTool,
    ArgumentAbsent(String),
    MissingRequired(Vec<String>),
    InputPath {
        argument: String,
        problem: InspectPathProblem,
    },
    UnsupportedRequired(Vec<String>),
    NotPrepared,
    PreparationAlreadyStarted,
    JobNotTerminal(JobStatus),
}

/// Unavailable never selects another transport, tool, cached or Studio result.
#[derive(Clone, Debug)]
pub struct Unavailable {
    pub reason: Box<UnavailableReason>,
    pub workspace: PathBuf,
    pub requested_path: Option<PathBuf>,
    /// Entire list, including pages and unknown fields, when it was supplied.
    pub tool_list: Option<Arc<ToolList>>,
    pub contracts: &'static [Contract],
}

impl std::fmt::Display for Unavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "hilbench feature unavailable: {:?}", self.reason)
    }
}
impl std::error::Error for Unavailable {}

/// No IO until connect. The caller chooses the executable and open workspace.
#[derive(Debug)]
pub struct SessionRequest {
    launch: LaunchSpec,
}

impl SessionRequest {
    pub fn new(executable: Option<PathBuf>, workspace: PathBuf) -> Result<Self, Unavailable> {
        let unavailable = |reason| Unavailable {
            reason: Box::new(reason),
            workspace: workspace.clone(),
            requested_path: None,
            tool_list: None,
            contracts: wire::session_contracts(),
        };
        inspect_path::absolute(&workspace)
            .map_err(|e| unavailable(UnavailableReason::Workspace(e)))?;
        let executable = executable
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| unavailable(UnavailableReason::MissingExecutable))?;
        Ok(Self {
            launch: wire::inspect_launch(executable, workspace),
        })
    }

    pub fn launch_spec(&self) -> &LaunchSpec {
        &self.launch
    }

    pub fn contracts(&self) -> &'static [Contract] {
        wire::session_contracts()
    }

    /// Returns the sole process owner and its event stream, before initialize.
    /// Drive events concurrently with prepare/inspect/job/close and while idle.
    pub async fn connect(self) -> Result<(Session, McpEvents), Unavailable> {
        let workspace = self.launch.cwd.clone();
        let (connection, events) =
            hbs_rpc::connect(self.launch)
                .await
                .map_err(|e| Unavailable {
                    reason: Box::new(UnavailableReason::Execution(e)),
                    workspace: workspace.clone(),
                    requested_path: None,
                    tool_list: None,
                    contracts: wire::session_contracts(),
                })?;
        let (client, events) = McpClient::new(connection, events);
        Ok((Session::new(client, workspace), events))
    }
}

/// Caller-owned lifetime. No executor, timeout, reconnect or implicit retry.
pub struct Session {
    client: McpClient,
    workspace: PathBuf,
    preparation_started: bool,
    ready: Option<SessionReady>,
    tool_list: Option<Arc<ToolList>>,
}

#[derive(Clone, Debug)]
pub struct SessionReady {
    pub workspace: PathBuf,
    pub server: ServerInfo,
    pub inspect: Result<RawJson, UnavailableReason>,
    pub start: Result<RawJson, UnavailableReason>,
    pub get: Result<RawJson, UnavailableReason>,
    pub cancel: Result<RawJson, UnavailableReason>,
    pub summary: Result<RawJson, UnavailableReason>,
    /// Basis for summary availability, also when no summary call can be made.
    pub summary_contracts: &'static [Contract],
    pub tool_list: Arc<ToolList>,
    pub contracts: &'static [Contract],
}

impl Session {
    pub(crate) fn new(client: McpClient, workspace: PathBuf) -> Self {
        Self {
            client,
            workspace,
            preparation_started: false,
            ready: None,
            tool_list: None,
        }
    }

    pub(crate) fn unavailable(
        &self,
        reason: UnavailableReason,
        path: Option<PathBuf>,
    ) -> Unavailable {
        Unavailable {
            reason: Box::new(reason),
            workspace: self.workspace.clone(),
            requested_path: path,
            tool_list: self.tool_list.clone(),
            contracts: wire::session_contracts(),
        }
    }

    /// One initialization and one complete enumeration. Cancellation cannot
    /// restart this preparation. The separate McpEvents must keep being polled.
    pub async fn prepare(&mut self) -> Result<SessionReady, Unavailable> {
        if self.preparation_started {
            return Err(self.unavailable(UnavailableReason::PreparationAlreadyStarted, None));
        }
        self.preparation_started = true;
        let server = self.prepare_inner().await;
        match server {
            Ok(ready) => {
                self.ready = Some(ready.clone());
                Ok(ready)
            }
            Err(error) => {
                self.client.close_stdin();
                Err(error)
            }
        }
    }

    async fn prepare_inner(&mut self) -> Result<SessionReady, Unavailable> {
        let pending = self
            .client
            .initialize()
            .map_err(|e| self.unavailable(UnavailableReason::Mcp(e), None))?;
        let server = pending
            .await
            .map_err(|e| self.unavailable(UnavailableReason::Mcp(e), None))?;
        let pending = self
            .client
            .list_tools()
            .map_err(|e| self.unavailable(UnavailableReason::Mcp(e), None))?;
        let list = Arc::new(
            pending
                .await
                .map_err(|e| self.unavailable(UnavailableReason::Mcp(e), None))?,
        );
        self.tool_list = Some(list.clone());

        Ok(SessionReady {
            workspace: self.workspace.clone(),
            server,
            inspect: wire::feature_tool(&list, Feature::Inspect),
            start: wire::feature_tool(&list, Feature::Start),
            get: wire::feature_tool(&list, Feature::Get),
            cancel: wire::feature_tool(&list, Feature::Cancel),
            summary: wire::feature_tool(&list, Feature::Summary),
            summary_contracts: Feature::Summary.contracts(),
            tool_list: list,
            contracts: wire::session_contracts(),
        })
    }

    pub fn ready(&self) -> Option<&SessionReady> {
        self.ready.as_ref()
    }

    /// Capabilities must be from this target. No implicit CLI request or cache.
    pub fn debug_availability(&self, capabilities: &Capabilities) -> DebugAvailability {
        wire::debug_availability(
            capabilities,
            self.ready.as_ref().map(|r| r.tool_list.as_ref()),
        )
    }

    fn debug_unavailable(
        &self,
        availability: &DebugAvailability,
        reason: DebugUnavailableReason,
    ) -> DebugUnavailable {
        DebugUnavailable {
            reason: Box::new(reason),
            capability: availability.raw.clone(),
            workspace: self.workspace.clone(),
            tool_list: self.tool_list.clone(),
            contracts: wire::debug_contracts(),
        }
    }

    fn debug_record(
        &self,
        capabilities: &Capabilities,
        feature: DebugFeature,
        arguments: impl FnOnce(&RawJson) -> Result<Box<serde_json::value::RawValue>, UnavailableReason>,
    ) -> Result<DebugRecord, DebugUnavailable> {
        let availability = self.debug_availability(capabilities);
        if let Err(reason) = &availability.result {
            return Err(self.debug_unavailable(&availability, reason.clone()));
        }
        let ready = self.ready.as_ref().ok_or_else(|| {
            self.debug_unavailable(
                &availability,
                DebugUnavailableReason::Request(Box::new(UnavailableReason::NotPrepared)),
            )
        })?;
        let tool = wire::debug_tool(&ready.tool_list, feature).map_err(|reason| {
            self.debug_unavailable(
                &availability,
                DebugUnavailableReason::Tool {
                    feature,
                    reason: Box::new(reason),
                },
            )
        })?;
        let args = arguments(&tool).map_err(|reason| {
            self.debug_unavailable(
                &availability,
                DebugUnavailableReason::Request(Box::new(reason)),
            )
        })?;
        Ok(DebugRecord {
            feature,
            workspace: self.workspace.clone(),
            protocol_version: ready.server.protocol_version().into(),
            tool,
            arguments: RawJson(args.get().into()),
            availability,
        })
    }

    /// The same path and optional-input checks as start_mock; enqueue once.
    pub fn start_debug_mock(
        &mut self,
        capabilities: &Capabilities,
        input: MockRun,
        options: DebugOptions,
    ) -> Result<JobPending<DebugStartRecord, StartOutcome>, DebugUnavailable> {
        let mut sent_script = String::new();
        let call = self.debug_record(capabilities, DebugFeature::Start, |tool| {
            inspect_path::contained(&self.workspace, &input.script)
                .map_err(UnavailableReason::File)?;
            let (sent, args) = wire::debug_start_arguments(&input, tool, Some(&options))?;
            sent_script = sent;
            Ok(args)
        })?;
        let pending = wire::debug_record_call(&mut self.client, &call);
        let record = DebugStartRecord {
            call,
            input,
            options,
            sent_script,
        };
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(e) => Err(e),
            };
            debug::finish(record, result, StartOutcome::decode, StartOutcome::Unknown)
        }))
    }

    /// Four explicitly selected controls, one enqueue per invocation. Recovery
    /// after Unknown is a caller-owned get_job observation, never a retry here.
    pub fn debug_control(
        &mut self,
        capabilities: &Capabilities,
        id: JobId,
        control: DebugControl,
    ) -> Result<JobPending<DebugRecord, DebugControlOutcome>, DebugUnavailable> {
        let record = self.debug_record(capabilities, control.feature(), |tool| {
            wire::debug_control_arguments(&id, &control, tool)
        })?;
        let pending = wire::debug_record_call(&mut self.client, &record);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(e) => Err(e),
            };
            debug::finish(
                record,
                result,
                |m| DebugControlOutcome::decode(m, &id),
                DebugControlOutcome::Unknown,
            )
        }))
    }

    /// Read one page after the supplied sequence. No timer or continuation.
    pub fn debug_events(
        &mut self,
        capabilities: &Capabilities,
        id: JobId,
        input: DebugEventsRequest,
    ) -> Result<JobPending<DebugRecord, DebugEventsOutcome>, DebugUnavailable> {
        let record = self.debug_record(capabilities, DebugFeature::Events, |tool| {
            wire::debug_events_arguments(&id, &input, tool)
        })?;
        let pending = wire::debug_record_call(&mut self.client, &record);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(e) => Err(e),
            };
            debug::finish(
                record,
                result,
                |m| DebugEventsOutcome::decode(m, &input.after_seq),
                DebugEventsOutcome::Failed,
            )
        }))
    }

    fn inspect_unavailable(&self, reason: UnavailableReason, path: Option<PathBuf>) -> Unavailable {
        let mut error = self.unavailable(reason, path);
        error.contracts = Feature::Inspect.contracts();
        error
    }

    fn job_unavailable(&self, reason: UnavailableReason, path: Option<PathBuf>) -> Unavailable {
        let mut error = self.unavailable(reason, path);
        error.contracts = wire::job_contracts();
        error
    }

    fn job_tool(&self, feature: Feature) -> Result<(&SessionReady, &RawJson), Unavailable> {
        let unavailable = |reason| {
            let mut error = self.unavailable(reason, None);
            error.contracts = feature.contracts();
            error
        };
        let ready = self
            .ready
            .as_ref()
            .ok_or_else(|| unavailable(UnavailableReason::NotPrepared))?;
        let tool = match feature {
            Feature::Inspect => &ready.inspect,
            Feature::Start => &ready.start,
            Feature::Get => &ready.get,
            Feature::Cancel => &ready.cancel,
            Feature::Summary => &ready.summary,
        }
        .as_ref()
        .map_err(|e| unavailable(e.clone()))?;
        Ok((ready, tool))
    }

    fn job_record(
        &self,
        feature: Feature,
        ready: &SessionReady,
        tool: &RawJson,
        args: &serde_json::value::RawValue,
    ) -> JobRecord {
        JobRecord {
            feature,
            workspace: self.workspace.clone(),
            protocol_version: ready.server.protocol_version().into(),
            tool: tool.clone(),
            arguments: RawJson(args.get().into()),
        }
    }

    /// Exactly one confirmed mock request. Unknown outcomes must block new runs
    /// in the caller's model; this session never retries or tracks that policy.
    pub fn start_mock(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable> {
        let (ready, tool) = self.job_tool(Feature::Start)?;
        inspect_path::contained(&self.workspace, &input.script).map_err(|p| {
            self.job_unavailable(UnavailableReason::File(p), Some(input.script.clone()))
        })?;
        let (sent_script, args) = wire::start_arguments(&input, tool)
            .map_err(|e| self.job_unavailable(e, Some(input.script.clone())))?;
        let record = StartRecord {
            call: self.job_record(Feature::Start, ready, tool, &args),
            input,
            sent_script,
        };
        let pending = wire::feature_call(&mut self.client, Feature::Start, &args);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(e) => Err(e),
            };
            let mut response =
                job::finish(record, result, StartOutcome::decode, StartOutcome::Unknown);
            response.contracts = response.outcome.contracts();
            response
        }))
    }

    /// One observation; scheduling and reconnection belong to the caller.
    pub fn get_job(
        &mut self,
        id: JobId,
    ) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable> {
        let (ready, tool) = self.job_tool(Feature::Get)?;
        let args = wire::job_arguments(&id)
            .map_err(|e| self.job_unavailable(UnavailableReason::Shape(e), None))?;
        let record = self.job_record(Feature::Get, ready, tool, &args);
        let pending = wire::feature_call(&mut self.client, Feature::Get, &args);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(e) => Err(e),
            };
            let mut response = job::finish(
                record,
                result,
                |m| GetJobOutcome::decode(m, &id),
                GetJobOutcome::Failed,
            );
            response.contracts = response.outcome.contracts();
            response
        }))
    }

    /// One cancellation request, with acceptance distinct from job completion.
    pub fn cancel_job(
        &mut self,
        id: JobId,
    ) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable> {
        let (ready, tool) = self.job_tool(Feature::Cancel)?;
        let args = wire::job_arguments(&id)
            .map_err(|e| self.job_unavailable(UnavailableReason::Shape(e), None))?;
        let record = self.job_record(Feature::Cancel, ready, tool, &args);
        let pending = wire::feature_call(&mut self.client, Feature::Cancel, &args);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(e) => Err(e),
            };
            job::finish(
                record,
                result,
                CancelOutcome::decode,
                CancelOutcome::Unknown,
            )
        }))
    }

    /// Use an already observed terminal job; sends only one summary request.
    /// No implicit get, retry, file read, or interpretation of the exit code.
    pub fn result_summary(
        &mut self,
        observed_job: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable> {
        let (ready, tool) = self.job_tool(Feature::Summary)?;
        let unavailable = |reason| {
            let mut error = self.unavailable(reason, None);
            error.contracts = Feature::Summary.contracts();
            error
        };
        if !observed_job.status.is_terminal() {
            return Err(unavailable(UnavailableReason::JobNotTerminal(
                observed_job.status.clone(),
            )));
        }
        let args = wire::job_arguments(&observed_job.id)
            .map_err(|error| unavailable(UnavailableReason::Shape(error)))?;
        let record = SummaryRecord {
            call: self.job_record(Feature::Summary, ready, tool, &args),
            observed_job: observed_job.clone(),
        };
        let pending = wire::feature_call(&mut self.client, Feature::Summary, &args);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(error) => Err(error),
            };
            record.finish(result)
        }))
    }

    /// Enqueues exactly one call now. The future does not own the session.
    /// Saved bytes and revision are the caller's responsibility, never inferred.
    pub fn inspect(&mut self, path: PathBuf) -> Result<InspectPending, Unavailable> {
        let (record, args) = self.inspection_request(path)?;
        let pending = wire::feature_call(&mut self.client, Feature::Inspect, &args);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(error) => Err(error),
            };
            record.finish(result)
        }))
    }

    /// The exact pre-send checks of inspect, without IO, enqueuing a request,
    /// or changing preparation/connection state. This is not a reservation.
    pub fn inspect_availability(&self, path: &Path) -> Result<(), Unavailable> {
        self.inspection_request(path.to_path_buf()).map(|_| ())
    }

    fn inspection_request(
        &self,
        path: PathBuf,
    ) -> Result<(InspectRecord, Box<serde_json::value::RawValue>), Unavailable> {
        let ready = self.ready.as_ref().ok_or_else(|| {
            self.inspect_unavailable(UnavailableReason::NotPrepared, Some(path.clone()))
        })?;
        let tool = ready
            .inspect
            .as_ref()
            .map_err(|e| self.inspect_unavailable(e.clone(), Some(path.clone())))?;
        inspect_path::contained(&self.workspace, &path).map_err(|e| {
            self.inspect_unavailable(UnavailableReason::File(e), Some(path.clone()))
        })?;
        let spelling = inspect_path::spelling(&path).map_err(|e| {
            self.inspect_unavailable(UnavailableReason::File(e), Some(path.clone()))
        })?;
        let (sent_path, args) = wire::inspect_arguments(spelling).map_err(|e| {
            self.inspect_unavailable(UnavailableReason::Shape(e), Some(path.clone()))
        })?;
        let record = InspectRecord {
            path,
            sent_path,
            workspace: self.workspace.clone(),
            protocol_version: ready.server.protocol_version().into(),
            tool: tool.clone(),
        };
        Ok((record, args))
    }

    pub fn pid(&self) -> u32 {
        self.client.pid()
    }
    pub fn end_reason(&self) -> Option<hbs_rpc::EndReason> {
        self.client.end_reason()
    }
    /// The first transport end reason, independently of events and child exit.
    /// This observer does not retain the session or its process ownership.
    pub fn termination(&self) -> hbs_rpc::TerminationSignal {
        self.client.termination()
    }
    pub fn close_stdin(&mut self) {
        self.ready = None;
        self.client.close_stdin();
    }
    /// Cooperative stdin close + wait only. This future may never finish.
    pub fn close(&mut self) -> impl Future<Output = Result<Exit, hbs_rpc::Error>> + use<> {
        self.close_stdin();
        self.client.wait()
    }
}
