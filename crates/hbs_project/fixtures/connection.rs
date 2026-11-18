#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! C2 process-free peer and harness. Include with #[path]; no IO-crate dependency.
use futures::{
    FutureExt,
    channel::{mpsc, oneshot},
    future::BoxFuture,
};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_project::{
    connection::*,
    knowledge::{KnowledgeBackend, KnowledgeQuery, KnowledgeSource, KnowledgeSupply, QueryFuture},
    run::{backend::*, *},
    run_service::RunService,
    service::Project,
    settings::{
        SettingKey, SettingValue, SettingsCommand, SettingsLocations, SettingsProblem,
        SettingsService,
    },
    workspace::Workspace,
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[path = "knowledge.rs"]
pub mod knowledge;

#[derive(Default)]
pub struct PeerState {
    pub starts: usize,
    pub connections: Vec<(Option<PathBuf>, PathBuf)>,
    pub closes: usize,
    pub prepare_count: usize,
    pub connect_error: Option<Unavailable>,
    pub prepare_error: Option<Unavailable>,
    pub prepare_gate: Option<oneshot::Receiver<()>>,
    pub close_gate: Option<oneshot::Receiver<()>>,
    pub close_error: Option<TransportError>,
    pub events: Option<mpsc::UnboundedSender<McpEvent>>,
    pub termination: Option<oneshot::Sender<EndReason>>,
}

#[derive(Clone, Default)]
pub struct Peer(pub Arc<Mutex<PeerState>>);
impl Peer {
    pub fn hold_prepare(&self) -> oneshot::Sender<()> {
        let (send, receive) = oneshot::channel();
        self.0.lock().unwrap().prepare_gate = Some(receive);
        send
    }
    pub fn hold_close(&self) -> oneshot::Sender<()> {
        let (send, receive) = oneshot::channel();
        self.0.lock().unwrap().close_gate = Some(receive);
        send
    }
    pub fn end(&self, reason: EndReason) {
        self.0
            .lock()
            .unwrap()
            .termination
            .take()
            .unwrap()
            .send(reason)
            .unwrap();
    }
    pub fn event(&self, event: McpEvent) {
        self.0
            .lock()
            .unwrap()
            .events
            .as_ref()
            .unwrap()
            .unbounded_send(event)
            .unwrap();
    }
    pub fn stream_end(&self) {
        self.0.lock().unwrap().events = None;
    }
    pub fn connections(&self) -> usize {
        self.0.lock().unwrap().connections.len()
    }
    pub fn failure(workspace: PathBuf) -> Unavailable {
        Unavailable {
            reason: Box::new(UnavailableReason::NotPrepared),
            workspace,
            requested_path: Some("C:/FAKE-rejected/request.csv".into()),
            tool_list: None,
            contracts: Feature::Start.contracts(),
        }
    }
}

impl Backend for Peer {
    fn connect(
        &mut self,
        executable: Option<PathBuf>,
        workspace: PathBuf,
    ) -> BoxFuture<'_, Result<Connected, Unavailable>> {
        let mut state = self.0.lock().unwrap();
        state.connections.push((executable, workspace));
        let error = state.connect_error.take();
        let (send, receive) = mpsc::unbounded();
        let (end, ended) = oneshot::channel();
        if error.is_none() {
            state.events = Some(send);
            state.termination = Some(end);
        }
        Box::pin(async move {
            if let Some(error) = error {
                return Err(error);
            }
            Ok(Connected {
                events: Box::pin(receive),
                termination: Box::pin(async move {
                    match ended.await {
                        Ok(end) => end,
                        Err(_) => futures::future::pending().await,
                    }
                }),
            })
        })
    }
    fn prepare(&mut self) -> BoxFuture<'_, Result<(), Unavailable>> {
        let mut state = self.0.lock().unwrap();
        state.prepare_count += 1;
        let gate = state.prepare_gate.take();
        let error = state.prepare_error.take();
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.await.unwrap();
            }
            error.map_or(Ok(()), Err)
        })
    }
    fn close(&mut self) -> BoxFuture<'_, Result<(), TransportError>> {
        let mut state = self.0.lock().unwrap();
        state.closes += 1;
        let gate = state.close_gate.take();
        let error = state.close_error.take();
        let shared = self.0.clone();
        Box::pin(async move {
            if let Some(gate) = gate {
                gate.await.unwrap();
            }
            if let Some(error) = error {
                return Err(error);
            }
            let mut state = shared.lock().unwrap();
            if let Some(events) = state.events.take() {
                let _ = events.unbounded_send(McpEvent::Transport(TransportEvent::Ended(
                    EndReason::StdoutClosed,
                )));
            }
            state.termination = None;
            Ok(())
        })
    }
    fn end_reason(&self) -> Option<EndReason> {
        None
    }
    fn feature(&self, _: Feature) -> Result<(), Unavailable> {
        Ok(())
    }
    fn debug_availability(&self, capabilities: &Capabilities) -> DebugAvailability {
        DebugAvailability::assess(
            capabilities,
            &ToolList {
                tools: vec![],
                pages: vec![],
            },
        )
    }
    fn inspect_availability(&self, _: &Path) -> Result<(), Unavailable> {
        Ok(())
    }
    fn inspect(&mut self, _: PathBuf) -> Result<InspectPending, Unavailable> {
        panic!("unexpected inspect")
    }
    fn start(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable> {
        use hbs_project::inspection::{InspectOutcome, Inspection, InspectionMessage};
        let mut state = self.0.lock().unwrap();
        state.starts += 1;
        let metadata = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[],\"command_samples\":{\"fake\":\"start\"}}}"}]}}"#;
        let InspectOutcome::Inspection(value) =
            Inspection::decode(&InspectionMessage::parse(metadata).unwrap())
        else {
            panic!()
        };
        let raw = value.command_samples.unwrap();
        let message = InspectionMessage::parse(br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"job_id\":\"FAKE-job-kept\",\"status\":\"running\"}}"}]}}"#).unwrap();
        let request = StartRecord {
            call: JobRecord {
                feature: Feature::Start,
                workspace: state.connections.last().unwrap().1.clone(),
                protocol_version: "FAKE-protocol".into(),
                tool: raw.clone(),
                arguments: raw,
            },
            sent_script: input.script.to_str().unwrap().into(),
            input,
        };
        Ok(Box::pin(async move {
            JobResponse {
                request,
                outcome: StartOutcome::decode(&message),
                response: Some(message),
                contracts: Feature::Start.contracts(),
            }
        }))
    }
    fn get(&mut self, _: JobId) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable> {
        panic!("unexpected get")
    }
    fn cancel(&mut self, _: JobId) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable> {
        panic!("unexpected cancel")
    }
    fn summary(
        &mut self,
        _: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable> {
        panic!("unexpected summary")
    }
    fn start_debug(
        &mut self,
        _: &Capabilities,
        _: MockRun,
        _: DebugOptions,
    ) -> Result<JobPending<DebugStartRecord, StartOutcome>, DebugUnavailable> {
        panic!("unexpected debug start")
    }
    fn debug_control(
        &mut self,
        _: &Capabilities,
        _: JobId,
        _: DebugControl,
    ) -> Result<JobPending<DebugRecord, DebugControlOutcome>, DebugUnavailable> {
        panic!("unexpected debug control")
    }
    fn debug_events(
        &mut self,
        _: &Capabilities,
        _: JobId,
        _: DebugEventsRequest,
    ) -> Result<JobPending<DebugRecord, DebugEventsOutcome>, DebugUnavailable> {
        panic!("unexpected debug events")
    }
}

pub struct Sandbox(pub PathBuf);
impl Default for Sandbox {
    fn default() -> Self {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t107-tests");
        std::fs::create_dir_all(&target).unwrap();
        let target = std::fs::canonicalize(target).unwrap();
        loop {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = target.join(format!("{}-{stamp}", std::process::id()));
            match std::fs::create_dir(&root) {
                Ok(()) => {
                    for name in ["workspace", "other-workspace"] {
                        std::fs::create_dir(root.join(name)).unwrap();
                    }
                    for name in ["FAKE-a.exe", "FAKE-b.exe"] {
                        std::fs::write(root.join(name), b"FAKE NONEXECUTABLE").unwrap();
                    }
                    return Self(root);
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("{error}"),
            }
        }
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let target = std::fs::canonicalize(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t107-tests"),
            )
            .unwrap();
            assert!(self.0.starts_with(&target) && self.0 != target);
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

/// Public-API harness for C2: create, choose a project/path, connect, release the
/// peer's prepare/close gates, send an event/end, then run_until_parked. No clock.
pub struct Harness {
    pub cx: TestAppContext,
    pub settings: Entity<SettingsService>,
    pub workspace: Entity<Workspace>,
    pub supply: Entity<KnowledgeSupply>,
    pub connection: Entity<ConnectionService>,
    pub peer: Peer,
    pub queries: knowledge::Queries,
    pub opens: Arc<AtomicUsize>,
    pub locations: SettingsLocations,
    pub tree: Sandbox,
}
impl Drop for Harness {
    fn drop(&mut self) {
        // Release the project/run lease while the test executor is still alive.
        // Task cancellation is scheduled by GPUI; dropping TestAppContext first
        // can leave the model's file handle alive until after Sandbox cleanup.
        self.cx
            .update(|cx| self.workspace.update(cx, |w, cx| w.set_project(None, cx)));
        self.cx.run_until_parked();
    }
}
impl Default for Harness {
    fn default() -> Self {
        Self::new(|tree| Ok(tree.join("FAKE-local")))
    }
}
impl Harness {
    pub fn new(location: impl FnOnce(&Path) -> Result<PathBuf, SettingsProblem>) -> Self {
        let tree = Sandbox::default();
        let locations = SettingsLocations {
            settings_directory: Ok(tree.0.join("settings")),
            local_app_data: location(&tree.0),
        };
        let cx = TestAppContext::single();
        let peer = Peer::default();
        let queries = knowledge::Queries::default();
        let opens = Arc::new(AtomicUsize::new(0));
        let (settings, workspace, supply, connection) = cx.update(|cx| {
            let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
            let workspace = cx.new(|_| Workspace::default());
            let supply = cx.new(|cx| {
                KnowledgeSupply::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    Arc::new(queries.clone()),
                    cx,
                )
            });
            let peer = peer.clone();
            let opens = opens.clone();
            let connection = cx.new(|cx| {
                ConnectionService::with_backend(
                    settings.clone(),
                    workspace.clone(),
                    supply.clone(),
                    &locations,
                    Arc::new(move || {
                        opens.fetch_add(1, Ordering::SeqCst);
                        Box::new(peer.clone())
                    }),
                    cx,
                )
            });
            (settings, workspace, supply, connection)
        });
        Self {
            cx,
            settings,
            workspace,
            supply,
            connection,
            peer,
            queries,
            opens,
            locations,
            tree,
        }
    }
    pub fn snapshot(&self) -> ConnectionViewSnapshot {
        self.cx
            .read(|cx| self.connection.read(cx).snapshot().clone())
    }
    pub fn setting(&self, command: SettingsCommand) {
        let receipt = self.cx.read(|cx| self.settings.read(cx).submit(command));
        self.cx.run_until_parked();
        receipt.now_or_never().unwrap().unwrap();
    }
    pub fn path(&self, name: &str) {
        self.setting(SettingsCommand::Set(
            SettingKey::Hilbench,
            Some(SettingValue::Path(
                self.tree.0.join(name).to_str().unwrap().into(),
            )),
        ));
    }
    pub fn project(&self, name: &str) -> Entity<Project> {
        let project = self
            .cx
            .update(|cx| cx.new(|cx| Project::new(self.tree.0.join(name), cx)));
        self.cx.update(|cx| {
            self.workspace
                .update(cx, |w, cx| w.set_project(Some(project.clone()), cx))
        });
        self.cx.run_until_parked();
        project
    }
    pub fn ready(&self) -> Entity<Project> {
        self.setting(SettingsCommand::Reload);
        self.path("FAKE-a.exe");
        self.project("workspace")
    }
    pub fn run(&self) -> Entity<RunService> {
        self.cx
            .read(|cx| self.connection.read(cx).run().unwrap().clone())
    }
    pub fn connect(&self) -> Result<(), ConnectionUnavailable> {
        self.cx
            .update(|cx| self.connection.update(cx, |c, cx| c.connect(cx)))
    }
    pub fn disconnect(&self) -> Result<(), ConnectionUnavailable> {
        self.cx
            .update(|cx| self.connection.update(cx, |c, cx| c.disconnect(cx)))
    }
    pub fn knowledge(&self, surrogate: bool) {
        for _ in 0..3 {
            self.queries.succeed(surrogate);
            self.cx.run_until_parked();
        }
    }
    pub fn reload_knowledge(&self) {
        self.cx
            .update(|cx| self.supply.update(cx, |s, cx| s.reload(cx)))
            .unwrap();
        self.cx.run_until_parked();
    }
}
