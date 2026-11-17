//! Opt-in, query-only shape report. No installation discovery or remote values.
//! All hilbench/MCP field spellings remain in `wire`; report keys are local.
mod shape;
#[cfg(test)]
mod tests;

use crate::{ErrorKind, KbId, Query, SessionRequest, wire};
use futures::{Future, StreamExt, future::poll_fn};
use hbs_rpc::{
    Event, Output,
    mcp::{McpClient, McpError, McpEvent, McpEvents},
};
use serde_json::{Value, json, value::RawValue};
use shape::{Privacy, Shape};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs::{self, File},
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    task::Poll,
};

pub const MAX_SHAPE_DEPTH: usize = shape::MAX_DEPTH;
pub const MAX_ARRAY_SHAPES: usize = shape::MAX_VARIANTS;
// ST-3: one small file for manual review; each detail leaves room for other
// stages, status/error information and the inventory of disclosed names.
pub const MAX_REPORT_BYTES: usize = 512 * 1024;
const MAX_DETAIL_BYTES: usize = 32 * 1024;
const MAX_EVENTS: usize = 64;
pub const USAGE: &str = "Usage: hbs_hilbench_probe <absolute-hilbench.exe> <absolute-empty-workspace> <absolute-new-report.json>";

#[derive(Debug)]
pub struct ProbeError {
    pub operation: &'static str,
    pub kind: String,
}
impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.operation, self.kind)
    }
}
impl std::error::Error for ProbeError {}
fn invalid(operation: &'static str, kind: &str) -> ProbeError {
    ProbeError {
        operation,
        kind: kind.into(),
    }
}
fn io(operation: &'static str, error: std::io::Error) -> ProbeError {
    invalid(operation, &format!("{:?}", error.kind()))
}

/// Exactly three explicit paths. The report is exclusively created before any
/// process starts, outside the workspace (also resolving junctions/symlinks).
pub struct ProbeRequest {
    executable: PathBuf,
    workspace: PathBuf,
    report: PathBuf,
}
impl ProbeRequest {
    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> Result<Self, ProbeError> {
        let mut args = args.into_iter();
        let paths: Vec<_> = args.by_ref().take(4).map(PathBuf::from).collect();
        if paths.len() != 3 {
            return Err(invalid("arguments", "ExpectedThreePaths"));
        }
        for path in &paths {
            if !path.is_absolute() {
                return Err(invalid("arguments", "AbsolutePathsRequired"));
            }
        }
        let executable = paths[0].clone();
        if !executable
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        {
            return Err(invalid("executable", "NotExecutable"));
        }
        if !executable.is_file() {
            return Err(invalid("executable", "MissingExecutable"));
        }
        let workspace = paths[1].clone();
        if !workspace.is_dir() {
            return Err(invalid("workspace", "InvalidWorkingDirectory"));
        }
        SessionRequest::new(Some(executable.clone()), workspace.clone())
            .map_err(|_| invalid("workspace", "InvalidWorkingDirectory"))?;
        let report = paths[2].clone();
        crate::inspect_path::absolute(&report)
            .map_err(|problem| invalid("report path", &format!("{problem:?}")))?;
        let parent = report
            .parent()
            .ok_or_else(|| invalid("report", "MissingParent"))?;
        let actual_parent = fs::canonicalize(parent).map_err(|e| io("report parent", e))?;
        let actual_workspace = fs::canonicalize(&workspace).map_err(|e| io("workspace", e))?;
        if within(&actual_parent, &actual_workspace) {
            return Err(invalid("report", "InsideWorkspace"));
        }
        // create_new in run is the authoritative race-free check; this gives
        // argument errors before even constructing the async work.
        match fs::symlink_metadata(&report) {
            Ok(_) => return Err(invalid("report", "AlreadyExists")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(io("report", error)),
        }
        Ok(Self {
            executable,
            workspace,
            report,
        })
    }

    pub async fn run(self) -> Result<(), ProbeError> {
        let mut file = File::create_new(&self.report).map_err(|e| io("create report", e))?;
        let mut report = Report::new();
        let mut first = None;
        for (name, query) in [
            ("Capabilities", Query::Capabilities),
            ("Catalog", Query::Catalog),
            ("KbStatus", Query::KbStatus),
        ] {
            report.save(&mut file, name)?;
            let output = hbs_rpc::run(wire::launch(
                self.executable.clone(),
                self.workspace.clone(),
                &query,
            ))
            .await;
            if name == "Catalog" {
                let bytes = match &output {
                    Ok(o) => Some(o.stdout.as_slice()),
                    Err(e) => e.observed.stdout.as_deref(),
                };
                first = bytes
                    .and_then(|b| serde_json::from_slice::<&RawValue>(b).ok())
                    .and_then(wire::probe_first_command);
            }
            report.cli(name, &query, output);
        }
        for (name, query) in [
            (
                "KbGet",
                first.as_ref().map(|n| Query::KbGet {
                    id: KbId::for_command(n),
                }),
            ),
            ("KbSearch", first.map(wire::probe_search)),
        ] {
            report.save(&mut file, name)?;
            if let Some(query) = query {
                let output = hbs_rpc::run(wire::launch(
                    self.executable.clone(),
                    self.workspace.clone(),
                    &query,
                ))
                .await;
                report.cli(name, &query, output);
            } else {
                report.stages.push(Stage::new(
                    json!({"stage":name,"status":"Skipped","reason":"NoCommandName"}),
                ));
            }
        }
        report.save(&mut file, "McpConnect")?;
        self.mcp(&mut report, &mut file).await?;
        report.complete = true;
        report.save(&mut file, "Finished")
    }

    async fn mcp(&self, report: &mut Report, file: &mut File) -> Result<(), ProbeError> {
        let launch = wire::inspect_launch(self.executable.clone(), self.workspace.clone());
        let (connection, events) = match hbs_rpc::connect(launch).await {
            Ok(pair) => pair,
            Err(error) => {
                report.stages.push(Stage::new(
                    json!({"stage":"McpConnect","failure":rpc_kind(&error),"exit_observed":false}),
                ));
                return Ok(());
            }
        };
        let (mut client, mut events) = McpClient::new(connection, events);
        report.save(file, "McpInitialize")?;
        let initialized = match client.initialize() {
            Ok(future) => drive(&mut events, future, report).await,
            Err(error) => Err(error),
        };
        match initialized {
            Ok(server) => {
                report.message("McpInitialize", server.response.raw(), true);
                report.save(file, "McpListTools")?;
                let listed = match client.list_tools() {
                    Ok(future) => drive(&mut events, future, report).await,
                    Err(error) => Err(error),
                };
                match listed {
                    Ok(list) => {
                        for page in list.pages {
                            report.message("McpListTools", page.raw(), false);
                        }
                    }
                    Err(error) => report.mcp_failure("McpListTools", &error),
                }
            }
            Err(error) => report.mcp_failure("McpInitialize", &error),
        }
        // Persist responses BEFORE cooperative close: EOF does not guarantee the
        // remote process will exit, and close has intentionally no timer/kill.
        report.save(file, "McpClose")?;
        let closed = drive(&mut events, client.close(), report).await;
        while let Some(event) = events.next().await {
            report.event(event);
        }
        report.stages.push(Stage::new(match closed {
            Ok(exit) => json!({"stage":"McpClose", "exit_observed":true,"exit_code":exit.code}),
            Err(error) => {
                json!({"stage":"McpClose", "exit_observed":false,"failure":rpc_kind(&error)})
            }
        }));
        Ok(())
    }
}

fn within(path: &Path, root: &Path) -> bool {
    let path: Vec<_> = path
        .components()
        .map(|s| s.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    let root: Vec<_> = root
        .components()
        .map(|s| s.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    path.starts_with(&root)
}

async fn drive<T>(
    events: &mut McpEvents,
    future: impl Future<Output = T>,
    report: &mut Report,
) -> T {
    let mut future = std::pin::pin!(future);
    poll_fn(|cx| {
        // Bound work per poll so unsolicited traffic cannot starve the response.
        for index in 0..hbs_rpc::EVENT_CAPACITY {
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(event)) => report.event(event),
                Poll::Ready(None) | Poll::Pending => break,
            }
            if index + 1 == hbs_rpc::EVENT_CAPACITY {
                cx.waker().wake_by_ref();
            }
        }
        future.as_mut().poll(cx)
    })
    .await
}

struct Stage {
    stats: Value,
    shape: Option<Shape>,
    metadata: Value,
}
impl Stage {
    fn new(stats: Value) -> Self {
        Self {
            stats,
            shape: None,
            metadata: Value::Null,
        }
    }
    fn render(&self, privacy: &Privacy) -> Value {
        let mut value = self.stats.clone();
        if let Some(shape) = &self.shape {
            value["shape"] = shape.render(privacy);
        }
        if !self.metadata.is_null() {
            value["metadata"] = render_metadata(&self.metadata, privacy);
        }
        value
    }
}
fn render_metadata(value: &Value, privacy: &Privacy) -> Value {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(name)) = map.get("remote_name") {
                return privacy.name(name, false);
            }
            Value::Object(
                map.iter()
                    .map(|(key, value)| (key.clone(), render_metadata(value, privacy)))
                    .collect(),
            )
        }
        Value::Array(items) => {
            Value::Array(items.iter().map(|v| render_metadata(v, privacy)).collect())
        }
        other => other.clone(),
    }
}
struct Report {
    stages: Vec<Stage>,
    privacy: Privacy,
    events: Vec<Value>,
    omitted_events: usize,
    complete: bool,
}
impl Report {
    fn new() -> Self {
        Self {
            stages: Vec::new(),
            privacy: Privacy::default(),
            events: Vec::new(),
            omitted_events: 0,
            complete: false,
        }
    }
    fn cli(&mut self, name: &str, query: &Query, result: Result<Output, hbs_rpc::RunError>) {
        let (stdout, stderr, exit, failure, complete) = match &result {
            Ok(output) => (
                Some(output.stdout.as_slice()),
                Some(output.stderr.as_slice()),
                Some(output.exit),
                query.decode(output).err().map(|e| query_kind(&e.kind)),
                true,
            ),
            Err(error) => (
                error.observed.stdout.as_deref(),
                error.observed.stderr.as_deref(),
                error.observed.exit,
                Some(json!({"kind":"Execution","source":rpc_kind(&error.error)})),
                false,
            ),
        };
        let mut stage = Stage::new(
            json!({"stage":name,"exit_observed":exit.is_some(),"exit_code":exit.and_then(|e|e.code),"stdout_bytes":stdout.map(<[u8]>::len),"stdout_complete":complete,"stdout_utf8":stdout.map(|s|std::str::from_utf8(s).is_ok()),"stdout_one_json":stdout.map(|s|serde_json::from_slice::<&RawValue>(s).is_ok()),"stderr_empty":stderr.map(<[u8]>::is_empty),"failure":failure}),
        );
        if let Some(bytes) = stdout {
            if let Ok(raw) = serde_json::from_slice::<&RawValue>(bytes) {
                self.privacy.observe(raw.get(), &[]);
                stage.shape = Some(Shape::read(raw, &self.privacy));
            } else {
                self.privacy.suppress();
            }
        }
        if !complete {
            self.privacy.suppress();
        }
        self.stages.push(stage);
    }
    fn message(&mut self, name: &str, text: &str, initialize: bool) {
        let mut stage = Stage::new(json!({"stage":name}));
        if let Ok(raw) = serde_json::from_str::<&RawValue>(text) {
            let (metadata, tokens) = wire::probe_metadata(raw, initialize);
            self.privacy.observe(raw.get(), &tokens);
            stage.shape = Some(Shape::read(raw, &self.privacy));
            stage.metadata = metadata;
        }
        self.stages.push(stage);
    }
    fn mcp_failure(&mut self, name: &str, error: &McpError) {
        // Error responses may contain undisclosed values; no excerpts or prose.
        self.privacy.suppress();
        self.stages
            .push(Stage::new(json!({"stage":name,"failure":mcp_kind(error)})));
    }
    fn event(&mut self, event: McpEvent) {
        let error = match event {
            McpEvent::Transport(Event::Message(message)) => {
                self.privacy.observe(message.raw(), &[]);
                None
            }
            McpEvent::ServerRequest { request, reply } => {
                self.privacy.observe(request.raw(), &[]);
                reply.err().map(|e| rpc_kind(&e))
            }
            McpEvent::RequestAfterClose(message) => {
                self.privacy.observe(message.raw(), &[]);
                Some(json!({"kind":"RequestAfterClose"}))
            }
            McpEvent::InvalidServerMessage { message, .. } => {
                self.privacy.observe(message.raw(), &[]);
                Some(json!({"kind":"InvalidServerMessage"}))
            }
            McpEvent::Transport(Event::Fault(error)) => {
                self.privacy.suppress();
                Some(rpc_kind(&error))
            }
            McpEvent::Transport(Event::Ended(hbs_rpc::EndReason::Fault(error))) => {
                Some(rpc_kind(&error))
            }
            _ => None,
        };
        if let Some(error) = error {
            if self.events.len() < MAX_EVENTS {
                self.events.push(error);
            } else {
                self.omitted_events += 1;
            }
        }
    }
    fn bytes(&self, active: &str) -> Result<Vec<u8>, ProbeError> {
        let mut stages = Vec::new();
        // Reserve half the file for escaped name inventory, statistics and JSON
        // punctuation. Actual serialized size is checked as well below.
        let mut remaining = (MAX_REPORT_BYTES - 128 * 1024) / 2;
        let mut limited = false;
        for stage in &self.stages {
            let mut value = stage.render(&self.privacy);
            let size = encode(&value)?.len();
            if size > MAX_DETAIL_BYTES || size > remaining {
                value = stage.stats.clone();
                value["details_omitted"] = json!("ReportBytes");
                limited = true;
            } else {
                remaining -= size;
            }
            stages.push(value);
        }
        let mut inventory = BTreeSet::new();
        shape::names(&json!(stages), &mut inventory);
        let value = json!({"probe_report":1,"integration":"Unverified","complete":self.complete,"active":active,"mcp_observation":"This probe does not observe the entire MCP stream.","report_size_limited":limited,"privacy_limited":self.privacy.saturated(),"stages":stages,"mcp_errors":self.events,"omitted_mcp_errors":self.omitted_events,"disclosed_names":inventory});
        let bytes = encode(&value)?;
        if bytes.len() > MAX_REPORT_BYTES {
            return Err(invalid("serialize report", "ReportBytes"));
        }
        Ok(bytes)
    }
    fn save(&self, file: &mut File, active: &str) -> Result<(), ProbeError> {
        let bytes = self.bytes(active)?;
        file.seek(SeekFrom::Start(0))
            .map_err(|e| io("seek report", e))?;
        file.write_all(&bytes).map_err(|e| io("write report", e))?;
        file.set_len(bytes.len() as u64)
            .map_err(|e| io("truncate report", e))?;
        file.sync_data().map_err(|e| io("flush report", e))
    }
}
fn encode(value: &Value) -> Result<Vec<u8>, ProbeError> {
    serde_json::to_vec_pretty(value).map_err(|_| invalid("serialize report", "InvalidJson"))
}
fn rpc_kind(error: &hbs_rpc::Error) -> Value {
    json!({"kind":format!("{:?}",error.kind)})
}
fn query_kind(error: &ErrorKind) -> Value {
    let kind = match error {
        ErrorKind::MissingExecutable => "MissingExecutable",
        ErrorKind::Execution(_) => "Execution",
        ErrorKind::CaptureLimit => "CaptureLimit",
        ErrorKind::EmptyStdout => "EmptyStdout",
        ErrorKind::InvalidUtf8 { .. } => "InvalidUtf8",
        ErrorKind::InvalidJson { .. } => "InvalidJson",
        ErrorKind::Shape { problem, .. } => {
            return json!({"kind":"Shape","problem":shape_kind(problem)});
        }
        ErrorKind::UnknownSchema { .. } => "UnknownSchema",
        ErrorKind::Envelope { .. } => "Envelope",
        ErrorKind::ExitMismatch => "ExitMismatch",
        ErrorKind::ContractDefinition(_) => "ContractDefinition",
    };
    json!({"kind":kind})
}
fn shape_kind(problem: &crate::ShapeProblem) -> &'static str {
    use crate::ShapeProblem::*;
    match problem {
        Missing => "Missing",
        Null => "Null",
        ExpectedObject => "ExpectedObject",
        ExpectedArray => "ExpectedArray",
        ExpectedString => "ExpectedString",
        ExpectedBoolean => "ExpectedBoolean",
        ExpectedInteger => "ExpectedInteger",
        ExpectedNonnegativeInteger => "ExpectedNonnegativeInteger",
        ExpectedPositiveInteger => "ExpectedPositiveInteger",
        ExpectedSha256 => "ExpectedSha256",
        EventSequenceGap => "EventSequenceGap",
        ExpectedNumber => "ExpectedNumber",
        JobIdMismatch => "JobIdMismatch",
        ExpectedStringOrInteger => "ExpectedStringOrInteger",
        ExpectedStringOrObject => "ExpectedStringOrObject",
        ExpectedSingleText => "ExpectedSingleText",
        ForbiddenField => "ForbiddenField",
        DuplicateKey { .. } => "DuplicateKey",
    }
}
fn mcp_kind(error: &McpError) -> Value {
    let kind = match error {
        McpError::Transport(error) => return json!({"kind":"Transport","source":rpc_kind(error)}),
        McpError::NoResponse(reason) => {
            return json!({"kind":"NoResponse","reason":match reason { hbs_rpc::EndReason::StdoutClosed=>json!("StdoutClosed"),hbs_rpc::EndReason::OwnerDropped=>json!("OwnerDropped"),hbs_rpc::EndReason::Fault(e)=>rpc_kind(e) }});
        }
        McpError::NotReady => "NotReady",
        McpError::InitializationAlreadyStarted => "InitializationAlreadyStarted",
        McpError::ToolsUnavailable { .. } => "ToolsUnavailable",
        McpError::InvalidArguments { .. } => "InvalidArguments",
        McpError::Rejected { .. } => "Rejected",
        McpError::UnsupportedVersion { .. } => "UnsupportedVersion",
        McpError::InvalidResult { kind, .. } => {
            return json!({"kind":"InvalidResult","problem":match kind {
                hbs_rpc::mcp::InvalidKind::MissingField=>"MissingField",
                hbs_rpc::mcp::InvalidKind::WrongType=>"WrongType",
                hbs_rpc::mcp::InvalidKind::InvalidValue=>"InvalidValue",
                hbs_rpc::mcp::InvalidKind::DuplicateKey {..}=>"DuplicateKey",
            }});
        }
        McpError::Pagination { limit, .. } => {
            return json!({"kind":"Pagination","limit":format!("{limit:?}")});
        }
    };
    json!({"kind":kind})
}
