use crate::{Contract, ErrorKind, RawJson, inspect_path, wire};
use hbs_rpc::{
    Exit, LaunchSpec, Message,
    mcp::{McpClient, McpError, McpEvents, ServerInfo, ToolList},
};
use std::{future::Future, path::PathBuf, pin::Pin, sync::Arc};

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
pub enum InspectUnavailableReason {
    MissingExecutable,
    Workspace(InspectPathProblem),
    File(InspectPathProblem),
    Execution(hbs_rpc::Error),
    Mcp(McpError),
    Shape(ErrorKind),
    ToolAbsent,
    AmbiguousTool,
    PathArgumentAbsent,
    UnsupportedRequired(Vec<String>),
    NotPrepared,
    PreparationAlreadyStarted,
}

/// Unavailable never selects another transport, tool, cached or Studio result.
#[derive(Clone, Debug)]
pub struct InspectUnavailable {
    pub reason: Box<InspectUnavailableReason>,
    pub workspace: PathBuf,
    pub requested_path: Option<PathBuf>,
    /// Entire list, including pages and unknown fields, when it was supplied.
    pub tool_list: Option<Arc<ToolList>>,
    pub contracts: &'static [Contract],
}

impl std::fmt::Display for InspectUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "inspection unavailable: {:?}", self.reason)
    }
}
impl std::error::Error for InspectUnavailable {}

/// No IO until connect. The caller chooses the executable and open workspace.
#[derive(Debug)]
pub struct InspectRequest {
    launch: LaunchSpec,
}

impl InspectRequest {
    pub fn new(
        executable: Option<PathBuf>,
        workspace: PathBuf,
    ) -> Result<Self, InspectUnavailable> {
        let unavailable = |reason| InspectUnavailable {
            reason: Box::new(reason),
            workspace: workspace.clone(),
            requested_path: None,
            tool_list: None,
            contracts: wire::inspect_contracts(),
        };
        inspect_path::absolute(&workspace)
            .map_err(|e| unavailable(InspectUnavailableReason::Workspace(e)))?;
        let executable = executable
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| unavailable(InspectUnavailableReason::MissingExecutable))?;
        Ok(Self {
            launch: wire::inspect_launch(executable, workspace),
        })
    }

    pub fn launch_spec(&self) -> &LaunchSpec {
        &self.launch
    }

    pub fn contracts(&self) -> &'static [Contract] {
        wire::inspect_contracts()
    }

    /// Returns the sole process owner and its event stream, before initialize.
    /// Drive events concurrently with prepare/inspect/close and while idle.
    pub async fn connect(self) -> Result<(InspectSession, McpEvents), InspectUnavailable> {
        let workspace = self.launch.cwd.clone();
        let (connection, events) =
            hbs_rpc::connect(self.launch)
                .await
                .map_err(|e| InspectUnavailable {
                    reason: Box::new(InspectUnavailableReason::Execution(e)),
                    workspace: workspace.clone(),
                    requested_path: None,
                    tool_list: None,
                    contracts: wire::inspect_contracts(),
                })?;
        let (client, events) = McpClient::new(connection, events);
        Ok((InspectSession::new(client, workspace), events))
    }
}

/// Caller-owned lifetime. No executor, timeout, reconnect or implicit retry.
pub struct InspectSession {
    client: McpClient,
    workspace: PathBuf,
    preparation_started: bool,
    ready: Option<InspectReady>,
    tool_list: Option<Arc<ToolList>>,
}

#[derive(Clone, Debug)]
pub struct InspectReady {
    pub workspace: PathBuf,
    pub server: ServerInfo,
    pub tool: RawJson,
    pub tool_list: Arc<ToolList>,
    pub contracts: &'static [Contract],
}

impl InspectSession {
    pub(crate) fn new(client: McpClient, workspace: PathBuf) -> Self {
        Self {
            client,
            workspace,
            preparation_started: false,
            ready: None,
            tool_list: None,
        }
    }

    fn unavailable(
        &self,
        reason: InspectUnavailableReason,
        path: Option<PathBuf>,
    ) -> InspectUnavailable {
        InspectUnavailable {
            reason: Box::new(reason),
            workspace: self.workspace.clone(),
            requested_path: path,
            tool_list: self.tool_list.clone(),
            contracts: wire::inspect_contracts(),
        }
    }

    /// One initialization and one complete enumeration. Cancellation cannot
    /// restart this preparation. The separate McpEvents must keep being polled.
    pub async fn prepare(&mut self) -> Result<InspectReady, InspectUnavailable> {
        if self.preparation_started {
            return Err(self.unavailable(InspectUnavailableReason::PreparationAlreadyStarted, None));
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

    async fn prepare_inner(&mut self) -> Result<InspectReady, InspectUnavailable> {
        let pending = self
            .client
            .initialize()
            .map_err(|e| self.unavailable(InspectUnavailableReason::Mcp(e), None))?;
        let server = pending
            .await
            .map_err(|e| self.unavailable(InspectUnavailableReason::Mcp(e), None))?;
        let pending = self
            .client
            .list_tools()
            .map_err(|e| self.unavailable(InspectUnavailableReason::Mcp(e), None))?;
        let list = Arc::new(
            pending
                .await
                .map_err(|e| self.unavailable(InspectUnavailableReason::Mcp(e), None))?,
        );
        self.tool_list = Some(list.clone());
        let tool = wire::inspect_tool(&list).map_err(|e| self.unavailable(e, None))?;
        Ok(InspectReady {
            workspace: self.workspace.clone(),
            server,
            tool,
            tool_list: list,
            contracts: wire::inspect_contracts(),
        })
    }

    pub fn ready(&self) -> Option<&InspectReady> {
        self.ready.as_ref()
    }

    /// Enqueues exactly one call now. The future does not own the session.
    /// Saved bytes and revision are the caller's responsibility, never inferred.
    pub fn inspect(&mut self, path: PathBuf) -> Result<InspectPending, InspectUnavailable> {
        let ready = self.ready.as_ref().ok_or_else(|| {
            self.unavailable(InspectUnavailableReason::NotPrepared, Some(path.clone()))
        })?;
        inspect_path::contained(&self.workspace, &path)
            .map_err(|e| self.unavailable(InspectUnavailableReason::File(e), Some(path.clone())))?;
        let spelling = inspect_path::spelling(&path)
            .map_err(|e| self.unavailable(InspectUnavailableReason::File(e), Some(path.clone())))?;
        let (sent_path, args) = wire::inspect_arguments(spelling).map_err(|e| {
            self.unavailable(InspectUnavailableReason::Shape(e), Some(path.clone()))
        })?;
        let record = InspectRecord {
            path,
            sent_path,
            workspace: self.workspace.clone(),
            protocol_version: ready.server.protocol_version().into(),
            tool: ready.tool.clone(),
        };
        let pending = wire::inspect_call(&mut self.client, &args);
        Ok(Box::pin(async move {
            let result = match pending {
                Ok(future) => future.await,
                Err(error) => Err(error),
            };
            record.finish(result)
        }))
    }

    pub fn pid(&self) -> u32 {
        self.client.pid()
    }
    pub fn end_reason(&self) -> Option<hbs_rpc::EndReason> {
        self.client.end_reason()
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

pub type InspectPending = Pin<Box<dyn Future<Output = InspectResponse> + Send>>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InspectRecord {
    pub path: PathBuf,
    pub sent_path: String,
    pub workspace: PathBuf,
    pub protocol_version: String,
    pub tool: RawJson,
}

impl InspectRecord {
    /// Same adapter used by the live call; preserves original MCP errors.
    pub fn finish(self, result: Result<Message, McpError>) -> InspectResponse {
        let (outcome, response) = match result {
            Ok(message) => (wire::inspect_decode(&message), Some(message)),
            Err(error) => (InspectOutcome::Mcp(error), None),
        };
        InspectResponse {
            request: self,
            outcome,
            response,
            contracts: wire::inspect_contracts(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct InspectResponse {
    pub request: InspectRecord,
    pub outcome: InspectOutcome,
    /// Complete response, preserving unknown fields and the envelope spelling.
    /// MCP failures instead retain their original response inside McpError.
    pub response: Option<Message>,
    pub contracts: &'static [Contract],
}

#[derive(Clone, Debug)]
pub enum InspectOutcome {
    Inspection(Inspection),
    Envelope {
        code: String,
        message: String,
    },
    /// isError takes precedence; an envelope error or parsing problem is kept.
    ToolFailure {
        envelope: Box<Result<Inspection, ErrorKind>>,
    },
    Invalid(ErrorKind),
    /// Rejected / NoResponse / Transport / InvalidResult remain distinct.
    Mcp(McpError),
}

impl InspectOutcome {
    /// Also available on the process-free decoding surface and on failures.
    pub fn contracts(&self) -> &'static [Contract] {
        wire::inspect_contracts()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectTruncation {
    Truncated,
    NotTruncated,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InspectionScope {
    LimitedStatic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildInspection {
    NotProvided,
}

/// No PASS or executable/readiness flag. Empty errors means none reported.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inspection {
    pub errors: Vec<InspectDiagnostic>,
    pub truncation: InspectTruncation,
    pub command_samples: Option<RawJson>,
    pub scope: InspectionScope,
    pub build: BuildInspection,
}

impl Inspection {
    /// Process-free domain decoder for an MCP result message. Live calls first
    /// pass through McpClient validation; InspectRecord::finish keeps all raw data.
    pub fn decode(message: &Message) -> InspectOutcome {
        wire::inspect_decode(message)
    }

    /// Document 04 §3 L44–45 (HC-086). Applies even to an empty error list.
    pub fn limitation(&self) -> &'static str {
        "제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다. Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다."
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InspectDiagnostic {
    Text(String),
    Location(InspectLocation),
}

impl InspectDiagnostic {
    pub fn source(&self) -> &'static str {
        "hilbench 검사(inspect)"
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InspectLocation {
    pub raw: RawJson,
    pub message: Option<String>,
    /// Exact integer token; the line numbering convention is unknown (Q-15).
    pub line: Option<String>,
    pub tc: Option<String>,
    pub sequence: Option<String>,
    pub command: Option<String>,
}

impl InspectLocation {
    /// Pass these strings unchanged to the model's external row lookup. This
    /// layer never resolves a row, coerces integers, or uses the line number.
    pub fn row_reference(&self) -> (Option<&str>, Option<&str>, Option<&str>) {
        (
            self.tc.as_deref(),
            self.sequence.as_deref(),
            self.command.as_deref(),
        )
    }
}
