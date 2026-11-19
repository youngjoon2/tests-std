#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Public memory peer: hand-written MCP response text goes through production decoders.
use futures::{FutureExt, channel::oneshot, future::BoxFuture};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_project::{
    connection::*,
    inspection::{InspectOutcome, Inspection, InspectionMcpError, InspectionMessage},
    knowledge::KnowledgeSupply,
    results::RawJson,
    run::{backend::*, *},
    run_control::*,
    service::{OpenDocument, Project},
    settings::{SettingKey, SettingValue, SettingsCommand, SettingsLocations, SettingsService},
    workspace::Workspace,
};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

#[path = "connection.rs"]
pub mod connection;

// HC-215..224 fixtures, not evidence of a real runner's behavior.
pub const START: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"job_id\":\" FAKE-job / exact \",\"status\":\"queued\"}}"}]}}"#;
pub const BUSY: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"busy\",\"message\":\"FAKE busy reason\"}}"}]}}"#;
pub const RUNNING: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"running\",\"progress\":1e2,\"phase\":\"reporting\",\"current_tc\":\"01\",\"current_sequence\":\"002\"}}"}]}}"#;
pub const UNKNOWN: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"FAKE-future-status\"}}"}]}}"#;
pub const CANCELLED: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"cancelled\"}}"}]}}"#;
pub const ACCEPTED: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"FAKE\":\"accepted only\"}}"}]}}"#;
pub const SUMMARY: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"test_cases\":[],\"reporting_complete\":false}}"}]}}"#;
pub const NOT_FOUND: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"not_found\",\"message\":\"FAKE missing\"}}"}]}}"#;
pub const UNKNOWN_JOB: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"unknown_job\",\"message\":\"FAKE unknown\"}}"}]}}"#;
pub const INVALID: &str =
    r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{}"}]}}"#;

struct Reply {
    text: Option<&'static str>,
    gate: Option<oneshot::Receiver<()>>,
}
#[derive(Default)]
pub struct JobState {
    replies: VecDeque<(Feature, Reply)>,
    pub starts: Vec<MockRun>,
    pub gets: Vec<JobId>,
    pub cancels: Vec<JobId>,
    pub summaries: Vec<JobId>,
    pub missing_start: bool,
}
#[derive(Clone, Default)]
pub struct Peer {
    pub connection: connection::Peer,
    pub jobs: Arc<Mutex<JobState>>,
}
impl Peer {
    pub fn reply(&self, feature: Feature, text: &'static str) {
        self.jobs.lock().unwrap().replies.push_back((
            feature,
            Reply {
                text: Some(text),
                gate: None,
            },
        ));
    }
    pub fn hold(&self, feature: Feature, text: Option<&'static str>) -> oneshot::Sender<()> {
        let (send, receive) = oneshot::channel();
        self.jobs.lock().unwrap().replies.push_back((
            feature,
            Reply {
                text,
                gate: Some(receive),
            },
        ));
        send
    }
    fn take(&self, feature: Feature) -> Reply {
        let mut state = self.jobs.lock().unwrap();
        let index = state
            .replies
            .iter()
            .position(|(f, _)| *f == feature)
            .expect("explicit reply for request");
        state.replies.remove(index).unwrap().1
    }
    fn call(&self, feature: Feature) -> JobRecord {
        JobRecord {
            feature,
            workspace: self
                .connection
                .0
                .lock()
                .unwrap()
                .connections
                .last()
                .unwrap()
                .1
                .clone(),
            protocol_version: "FAKE-protocol".into(),
            tool: metadata(),
            arguments: metadata(),
        }
    }
}
fn metadata() -> RawJson {
    let message = InspectionMessage::parse(br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[],\"command_samples\":{\"FAKE\":\"memory-peer\"}}}"}]}}"#).unwrap();
    let InspectOutcome::Inspection(value) = Inspection::decode(&message) else {
        panic!("metadata fixture");
    };
    value.command_samples.unwrap()
}
fn response<R: Send + 'static, O: Send + 'static>(
    request: R,
    feature: Feature,
    reply: Reply,
    decode: impl FnOnce(Option<&InspectionMessage>) -> O + Send + 'static,
) -> JobPending<R, O> {
    Box::pin(async move {
        if let Some(gate) = reply.gate {
            let _ = gate.await;
        }
        let response = reply
            .text
            .map(|text| InspectionMessage::parse(text.as_bytes()).unwrap());
        JobResponse {
            request,
            outcome: decode(response.as_ref()),
            response,
            contracts: feature.contracts(),
        }
    })
}
fn lost() -> JobFailure {
    JobFailure::Mcp(InspectionMcpError::NoResponse(EndReason::StdoutClosed))
}

impl Backend for Peer {
    fn connect(
        &mut self,
        exe: Option<PathBuf>,
        workspace: PathBuf,
    ) -> BoxFuture<'_, Result<Connected, Unavailable>> {
        self.connection.connect(exe, workspace)
    }
    fn prepare(&mut self) -> BoxFuture<'_, Result<(), Unavailable>> {
        self.connection.prepare()
    }
    fn close(&mut self) -> BoxFuture<'_, Result<(), TransportError>> {
        self.connection.close()
    }
    fn end_reason(&self) -> Option<EndReason> {
        self.connection.end_reason()
    }
    fn feature(&self, feature: Feature) -> Result<(), Unavailable> {
        if feature == Feature::Start && self.jobs.lock().unwrap().missing_start {
            let mut error = connection::Peer::failure(self.call(feature).workspace);
            error.reason = Box::new(UnavailableReason::ToolAbsent);
            Err(error)
        } else {
            Ok(())
        }
    }
    fn start(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable> {
        self.jobs.lock().unwrap().starts.push(input.clone());
        let request = StartRecord {
            call: self.call(Feature::Start),
            sent_script: input.script.to_str().unwrap().into(),
            input,
        };
        Ok(response(
            request,
            Feature::Start,
            self.take(Feature::Start),
            |m| {
                m.map(StartOutcome::decode)
                    .unwrap_or_else(|| StartOutcome::Unknown(lost()))
            },
        ))
    }
    fn get(&mut self, id: JobId) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable> {
        self.jobs.lock().unwrap().gets.push(id.clone());
        Ok(response(
            self.call(Feature::Get),
            Feature::Get,
            self.take(Feature::Get),
            move |m| {
                m.map(|m| GetJobOutcome::decode(m, &id))
                    .unwrap_or_else(|| GetJobOutcome::Failed(lost()))
            },
        ))
    }
    fn cancel(&mut self, id: JobId) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable> {
        self.jobs.lock().unwrap().cancels.push(id);
        Ok(response(
            self.call(Feature::Cancel),
            Feature::Cancel,
            self.take(Feature::Cancel),
            |m| {
                m.map(CancelOutcome::decode)
                    .unwrap_or_else(|| CancelOutcome::Unknown(lost()))
            },
        ))
    }
    fn summary(
        &mut self,
        job: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable> {
        assert!(job.status.is_terminal());
        self.jobs.lock().unwrap().summaries.push(job.id.clone());
        let request = SummaryRecord {
            call: self.call(Feature::Summary),
            observed_job: job.clone(),
        };
        let job = job.clone();
        Ok(response(
            request,
            Feature::Summary,
            self.take(Feature::Summary),
            move |m| {
                m.map(|m| SummaryOutcome::decode(m, &job))
                    .unwrap_or_else(|| SummaryOutcome::Failed(lost()))
            },
        ))
    }
    fn debug_availability(&self, c: &Capabilities) -> DebugAvailability {
        self.connection.debug_availability(c)
    }
    fn inspect_availability(&self, p: &Path) -> Result<(), Unavailable> {
        self.connection.inspect_availability(p)
    }
    fn inspect(&mut self, p: PathBuf) -> Result<InspectPending, Unavailable> {
        self.connection.inspect(p)
    }
    fn start_debug(
        &mut self,
        c: &Capabilities,
        i: MockRun,
        o: DebugOptions,
    ) -> Result<JobPending<DebugStartRecord, StartOutcome>, DebugUnavailable> {
        self.connection.start_debug(c, i, o)
    }
    fn debug_control(
        &mut self,
        c: &Capabilities,
        id: JobId,
        a: DebugControl,
    ) -> Result<JobPending<DebugRecord, DebugControlOutcome>, DebugUnavailable> {
        self.connection.debug_control(c, id, a)
    }
    fn debug_events(
        &mut self,
        c: &Capabilities,
        id: JobId,
        r: DebugEventsRequest,
    ) -> Result<JobPending<DebugRecord, DebugEventsOutcome>, DebugUnavailable> {
        self.connection.debug_events(c, id, r)
    }
}

pub struct Harness {
    pub cx: TestAppContext,
    pub workspace: Entity<Workspace>,
    pub connection: Entity<ConnectionService>,
    pub control: Entity<RunControlService>,
    pub peer: Peer,
    pub tree: connection::Sandbox,
}
impl Default for Harness {
    fn default() -> Self {
        let tree = connection::Sandbox::default();
        let cx = TestAppContext::single();
        let peer = Peer::default();
        let (workspace, connection, control, settings) = cx.update(|cx| {
            let locations = SettingsLocations {
                settings_directory: Ok(tree.0.join("settings")),
                local_app_data: Ok(tree.0.join("FAKE-local")),
            };
            let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
            let workspace = cx.new(|_| Workspace::default());
            let knowledge = cx.new(|cx| {
                KnowledgeSupply::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    Arc::new(connection::knowledge::Queries::default()),
                    cx,
                )
            });
            let injected = peer.clone();
            let connection = cx.new(|cx| {
                ConnectionService::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    knowledge,
                    &locations,
                    Arc::new(move || Box::new(injected.clone())),
                    cx,
                )
            });
            let control =
                cx.new(|cx| RunControlService::new(workspace.clone(), connection.clone(), cx));
            (workspace, connection, control, settings)
        });
        for command in [
            SettingsCommand::Reload,
            SettingsCommand::Set(
                SettingKey::Hilbench,
                Some(SettingValue::Path(
                    tree.0.join("FAKE-a.exe").to_str().unwrap().into(),
                )),
            ),
        ] {
            let receipt = cx.read(|cx| settings.read(cx).submit(command));
            cx.run_until_parked();
            receipt.now_or_never().unwrap().unwrap();
        }
        Self {
            cx,
            workspace,
            connection,
            control,
            peer,
            tree,
        }
    }
}
impl Drop for Harness {
    fn drop(&mut self) {
        self.cx
            .update(|cx| self.workspace.update(cx, |w, cx| w.set_project(None, cx)));
        self.cx.run_until_parked();
    }
}
impl Harness {
    pub fn project(&self, name: &str) {
        self.cx.update(|cx| {
            let p = cx.new(|cx| Project::new(self.tree.0.join(name), cx));
            self.workspace
                .update(cx, |w, cx| w.set_project(Some(p), cx));
        });
        self.cx.run_until_parked();
    }
    pub fn open(&self, name: &str, bytes: &[u8]) -> Entity<OpenDocument> {
        let path = self.tree.0.join("workspace").join(name);
        std::fs::write(&path, bytes).unwrap();
        let receipt = self
            .cx
            .update(|cx| self.workspace.update(cx, |w, cx| w.open_path(path, cx)));
        self.cx.run_until_parked();
        receipt.now_or_never().unwrap().unwrap()
    }
    pub fn connect(&self) {
        self.cx
            .update(|cx| self.connection.update(cx, |c, cx| c.connect(cx)))
            .unwrap();
        self.cx.run_until_parked();
    }
    pub fn ready(&self) -> Entity<OpenDocument> {
        self.project("workspace");
        let document = self.open("FAKE.csv", hbs_project::fixtures::PLAIN_TC);
        self.connect();
        document
    }
    pub fn snapshot(&self) -> Arc<ControlSnapshot> {
        self.cx.read(|cx| self.control.read(cx).snapshot().clone())
    }
    pub fn start(&self, inputs: ConfirmedInputs) -> Availability {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.start(inputs, cx)))
    }
    pub fn cancel(&self, id: RunId) -> Availability {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.cancel(id, cx)))
    }
    pub fn stop(&self) -> Availability {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.stop_observing(cx)))
    }
    pub fn forget(&self, id: RunId) -> Availability {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.forget(id, cx)))
    }
    pub fn resume(&self, id: RunId) -> Availability {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.resume_observing(id, cx)))
    }
    pub fn advance(&self, seconds: u64) {
        self.cx
            .executor()
            .advance_clock(Duration::from_secs(seconds));
        self.cx.run_until_parked();
    }
    pub fn refresh(&self) {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.refresh_availability(cx)));
        self.cx.run_until_parked();
    }
    pub fn running(&self) -> RunId {
        self.peer.reply(Feature::Start, START);
        self.peer.reply(Feature::Get, RUNNING);
        self.start(ConfirmedInputs::default()).unwrap();
        self.cx.run_until_parked();
        self.snapshot().records[0].id
    }
}

// T116: local file actions. No session request is hidden in these helpers.
pub const RESULT_BYTES: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,FAKE,,,fake,Executed=No,Fail,FAKE_REASON\n";
pub const HEADER_BYTES: &[u8] =
    b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n";
impl Harness {
    pub fn result_path(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.tree.0.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
    pub fn select_result(
        &self,
        id: RunId,
        path: PathBuf,
    ) -> Result<gpui::Task<ResultAvailability>, ResultRejection> {
        self.cx.update(|cx| {
            self.control
                .update(cx, |s, cx| s.select_result(id, path, cx))
        })
    }
    pub fn reread_result(
        &self,
        id: RunId,
    ) -> Result<gpui::Task<ResultAvailability>, ResultRejection> {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.reread_result(id, cx)))
    }
    pub fn relink_result(
        &self,
        id: RunId,
    ) -> Result<gpui::Task<ResultAvailability>, ResultRejection> {
        self.cx
            .update(|cx| self.control.update(cx, |s, cx| s.relink_result(id, cx)))
    }
    pub fn result_snapshot(&self) -> Arc<ResultControlSnapshot> {
        self.cx
            .read(|cx| self.control.read(cx).result_snapshot().clone())
    }
    pub fn finish_result(&self, task: gpui::Task<ResultAvailability>) -> ResultAvailability {
        self.cx.run_until_parked();
        task.now_or_never().unwrap()
    }
    pub fn disconnect(&self) {
        self.cx
            .update(|cx| self.connection.update(cx, |c, cx| c.disconnect(cx)))
            .unwrap();
        self.cx.run_until_parked();
    }
    pub fn remote_counts(&self) -> [usize; 5] {
        let jobs = self.peer.jobs.lock().unwrap();
        [
            self.peer.connection.connections(),
            jobs.starts.len(),
            jobs.gets.len(),
            jobs.cancels.len(),
            jobs.summaries.len(),
        ]
    }
    /// Hold only the local run queue, without a clock or a remote request.
    pub fn hold_run_queue(&self) -> oneshot::Sender<()> {
        let (send, receive) = oneshot::channel();
        self.cx.read(|cx| {
            self.connection
                .read(cx)
                .run()
                .unwrap()
                .read(cx)
                .execute(
                    move |_| {
                        Box::pin(async move {
                            let _ = receive.await;
                        })
                    },
                    cx,
                )
                .detach();
        });
        self.cx.run_until_parked();
        send
    }
}
