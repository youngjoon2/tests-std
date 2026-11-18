//! State-machine acceptance tests: in-memory typed peer, no process or clock waits.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::revision::{DocumentId, EditorId, RevisionStamp};
use ::windows::Win32::System::Com::CoCreateGuid;
use backend::Connected;
use futures::{
    FutureExt,
    channel::{mpsc, oneshot},
    executor::LocalPool,
    future::BoxFuture,
    task::LocalSpawnExt,
};
use hbs_doc::{Edit, Editor, Span};
use hbs_hilbench::{JobRejection, RawJson, StartedJob};
use hbs_rpc::{EndReason, Event, Message, mcp::McpEvent};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    fs, io,
    sync::{Mutex, MutexGuard},
};
mod debug_tests;
mod double_contract;
mod inspection_tests;
mod results_tests;

const SOURCE: &[u8] = b"\xef\xbb\xbfTC#,Sequence,Command,Params,WindowTime,Description\r\n1,1,FAKE_ONLY,,,fake original\n";

fn raw(value: Value) -> RawJson {
    // RawJson has no public constructor. Its process-free decoder is the fixture
    // entry; no client internals, actual installation, or external executable.
    let output = hbs_rpc::Output {
        stdout: json!({"schema_version":1,"ok":true,"data":value})
            .to_string()
            .into_bytes(),
        stderr: Vec::new(),
        exit: hbs_rpc::Exit { code: Some(0) },
    };
    match hbs_hilbench::Query::KbStatus.decode(&output).unwrap() {
        hbs_hilbench::Reply::KbStatus(reply) => reply.data,
        other => panic!("unexpected fixture decode: {other:?}"),
    }
}

fn message(envelope: Value) -> Message {
    Message::parse(
        json!({
            "jsonrpc":"2.0", "id":1,
            "result":{"content":[{"type":"text","text":envelope.to_string()}]}
        })
        .to_string()
        .as_bytes(),
    )
    .unwrap()
}

fn data_message(data: Value) -> Message {
    message(json!({"schema_version":1,"ok":true,"data":data}))
}

fn rejected_message(reason: &JobRejection) -> Message {
    message(json!({"schema_version":1,"ok":false,
        "error":{"code":reason.code,"message":reason.message}}))
}

fn unknown() -> JobFailure {
    JobFailure::Invalid(hbs_hilbench::ErrorKind::InvalidJson {
        detail: "fake lost response".into(),
    })
}

fn job_id() -> JobId {
    JobId::from_saved(" fake-job / exact ".into())
}

fn status(raw: &str, state: JobState) -> JobStatus {
    JobStatus {
        raw: raw.into(),
        state,
    }
}

fn started() -> StartOutcome {
    StartOutcome::Started(StartedJob {
        id: job_id(),
        status: status("running", JobState::Running),
        data: raw(json!({"job_id":job_id().as_str(),"status":"running"})),
    })
}

fn snapshot(name: &str) -> JobSnapshot {
    let reply = data_message(json!({"status":name,"exit_code":0,
        "progress":0.25,"phase":"fake phase","current_tc":"1","current_sequence":"1"}));
    match GetJobOutcome::decode(&reply, &job_id()) {
        GetJobOutcome::Snapshot(snapshot) => snapshot,
        other => panic!("unexpected fixture snapshot: {other:?}"),
    }
}

fn summary(passed: Option<bool>) -> Value {
    let mut value = json!({"test_cases":[{"fake_case":"1"}],
        "reporting_complete":false,"warnings":["fake warning"],"files":{}});
    if let Some(passed) = passed {
        value["run"] = json!({"passed":passed});
    }
    value
}

#[derive(Default)]
struct FakeState {
    inspections: inspection_tests::InspectionPeer,
    debug: debug_tests::DebugPeer,
    starts: VecDeque<StartOutcome>,
    gets: VecDeque<GetJobOutcome>,
    cancels: VecDeque<CancelOutcome>,
    summaries: VecDeque<Result<Value, JobFailure>>,
    connections: Vec<(Option<PathBuf>, PathBuf)>,
    start_inputs: Vec<MockRun>,
    get_ids: Vec<JobId>,
    cancel_ids: Vec<JobId>,
    summary_jobs: Vec<JobSnapshot>,
    closes: usize,
    workspace: PathBuf,
    events: Option<mpsc::UnboundedSender<McpEvent>>,
    start_release: Option<oneshot::Receiver<()>>,
    cancel_release: Option<oneshot::Receiver<()>>,
    end: Option<EndReason>,
    termination: Option<oneshot::Sender<EndReason>>,
}

struct FakeBackend(Arc<Mutex<FakeState>>);

fn call(feature: Feature, workspace: &Path, arguments: Value) -> JobRecord {
    JobRecord {
        feature,
        workspace: workspace.to_owned(),
        protocol_version: "fake-protocol".into(),
        tool: raw(json!({"fake_tool":"typed-peer"})),
        arguments: raw(arguments),
    }
}

fn response<R: Send + 'static, O: Send + 'static>(
    request: R,
    outcome: O,
    original: Option<Message>,
    feature: Feature,
) -> JobPending<R, O> {
    Box::pin(async move {
        JobResponse {
            request,
            outcome,
            response: original,
            contracts: feature.contracts(),
        }
    })
}

impl Backend for FakeBackend {
    fn inspect_availability(&self, path: &Path) -> Result<(), Unavailable> {
        self.0.lock().unwrap().inspections.available(path)
    }
    fn inspect(&mut self, path: PathBuf) -> Result<hbs_hilbench::InspectPending, Unavailable> {
        self.0.lock().unwrap().inspections.request(path)
    }
    fn debug_availability(
        &self,
        capabilities: &hbs_hilbench::Capabilities,
    ) -> hbs_hilbench::DebugAvailability {
        self.0.lock().unwrap().debug.availability(capabilities)
    }
    fn start_debug(
        &mut self,
        capabilities: &hbs_hilbench::Capabilities,
        input: MockRun,
        options: hbs_hilbench::DebugOptions,
    ) -> Result<
        JobPending<hbs_hilbench::DebugStartRecord, StartOutcome>,
        hbs_hilbench::DebugUnavailable,
    > {
        let availability = self.debug_availability(capabilities);
        self.0.lock().unwrap().debug.starts.push(options.clone());
        let pending = self.start(input).unwrap();
        Ok(Box::pin(async move {
            let response = pending.await;
            let request = response.request;
            JobResponse {
                request: hbs_hilbench::DebugStartRecord {
                    call: debug_tests::debug_record(
                        request.call,
                        hbs_hilbench::DebugFeature::Start,
                        availability,
                    ),
                    input: request.input,
                    options,
                    sent_script: request.sent_script,
                },
                outcome: response.outcome,
                response: response.response,
                contracts: hbs_hilbench::DebugFeature::Start.contracts(),
            }
        }))
    }
    fn debug_control(
        &mut self,
        capabilities: &hbs_hilbench::Capabilities,
        id: JobId,
        control: hbs_hilbench::DebugControl,
    ) -> Result<
        JobPending<hbs_hilbench::DebugRecord, hbs_hilbench::DebugControlOutcome>,
        hbs_hilbench::DebugUnavailable,
    > {
        let mut state = self.0.lock().unwrap();
        let availability = state.debug.availability(capabilities);
        let request = debug_tests::debug_record(
            call(
                Feature::Get,
                &state.workspace,
                json!({"fake_control":format!("{control:?}")}),
            ),
            control.feature(),
            availability,
        );
        state.debug.controls.push((id, control));
        let (outcome, message) = state
            .debug
            .control_replies
            .pop_front()
            .expect("explicit control reply");
        Ok(response(request, outcome, message, Feature::Get))
    }
    fn debug_events(
        &mut self,
        capabilities: &hbs_hilbench::Capabilities,
        id: JobId,
        input: hbs_hilbench::DebugEventsRequest,
    ) -> Result<
        JobPending<hbs_hilbench::DebugRecord, hbs_hilbench::DebugEventsOutcome>,
        hbs_hilbench::DebugUnavailable,
    > {
        let mut state = self.0.lock().unwrap();
        let availability = state.debug.availability(capabilities);
        let request = debug_tests::debug_record(
            call(
                Feature::Get,
                &state.workspace,
                json!({"fake_cursor":input.after_seq.as_str()}),
            ),
            hbs_hilbench::DebugFeature::Events,
            availability,
        );
        state.debug.event_requests.push((id, input));
        let outcome = state
            .debug
            .event_replies
            .pop_front()
            .expect("explicit event reply");
        Ok(response(request, outcome, None, Feature::Get))
    }
    fn connect(
        &mut self,
        executable: Option<PathBuf>,
        workspace: PathBuf,
    ) -> BoxFuture<'_, Result<Connected, Unavailable>> {
        let mut state = self.0.lock().unwrap();
        assert!(
            state.events.is_none(),
            "old session must be closed before a new one"
        );
        state.connections.push((executable, workspace.clone()));
        state.workspace = workspace;
        let (sender, receiver) = mpsc::unbounded();
        state.events = Some(sender);
        let (send_end, receive_end) = oneshot::channel();
        state.end = None;
        state.termination = Some(send_end);
        Box::pin(async move {
            Ok(Connected {
                events: Box::pin(receiver),
                termination: Box::pin(async move {
                    match receive_end.await {
                        Ok(reason) => reason,
                        Err(_) => futures::future::pending().await,
                    }
                }),
            })
        })
    }

    fn prepare(&mut self) -> BoxFuture<'_, Result<(), Unavailable>> {
        Box::pin(async { Ok(()) })
    }
    fn feature(&self, _feature: Feature) -> Result<(), Unavailable> {
        Ok(())
    }

    fn start(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable> {
        let mut state = self.0.lock().unwrap();
        state.start_inputs.push(input.clone());
        let outcome = state
            .starts
            .pop_front()
            .expect("explicit fake start response");
        let original = match &outcome {
            StartOutcome::Started(job) => Some(data_message(
                serde_json::from_str(job.data.as_str()).unwrap(),
            )),
            StartOutcome::NotStarted(reason) => Some(rejected_message(reason)),
            StartOutcome::Unknown(_) => None,
        };
        let record = StartRecord {
            call: call(
                Feature::Start,
                &state.workspace,
                json!({"fake_input":input.script}),
            ),
            sent_script: input.script.to_str().unwrap().into(),
            input,
        };
        let pending = response(record, outcome, original, Feature::Start);
        Ok(match state.start_release.take() {
            Some(release) => Box::pin(async move {
                let _ = release.await;
                pending.await
            }),
            None => pending,
        })
    }

    fn get(&mut self, id: JobId) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable> {
        let mut state = self.0.lock().unwrap();
        state.get_ids.push(id.clone());
        let outcome = state.gets.pop_front().expect("explicit fake get response");
        let original = match &outcome {
            GetJobOutcome::Snapshot(job) => Some(data_message(
                serde_json::from_str(job.data.as_str()).unwrap(),
            )),
            GetJobOutcome::NotFound(reason) | GetJobOutcome::Envelope(reason) => {
                Some(rejected_message(reason))
            }
            GetJobOutcome::Failed(_) => None,
        };
        Ok(response(
            call(
                Feature::Get,
                &state.workspace,
                json!({"fake_job":id.as_str()}),
            ),
            outcome,
            original,
            Feature::Get,
        ))
    }

    fn cancel(&mut self, id: JobId) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable> {
        let mut state = self.0.lock().unwrap();
        state.cancel_ids.push(id.clone());
        let outcome = state
            .cancels
            .pop_front()
            .expect("explicit fake cancel response");
        let original = match &outcome {
            CancelOutcome::Accepted { data } => {
                Some(data_message(serde_json::from_str(data.as_str()).unwrap()))
            }
            CancelOutcome::Rejected(reason) => Some(rejected_message(reason)),
            CancelOutcome::Unknown(_) => None,
        };
        let pending = response(
            call(
                Feature::Cancel,
                &state.workspace,
                json!({"fake_job":id.as_str()}),
            ),
            outcome,
            original,
            Feature::Cancel,
        );
        Ok(match state.cancel_release.take() {
            Some(release) => Box::pin(async move {
                let _ = release.await;
                pending.await
            }),
            None => pending,
        })
    }

    fn summary(
        &mut self,
        job: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable> {
        let mut state = self.0.lock().unwrap();
        assert!(
            job.status.is_terminal(),
            "SUMMARY requires a terminal snapshot"
        );
        state.summary_jobs.push(job.clone());
        let (outcome, original) = match state
            .summaries
            .pop_front()
            .expect("explicit fake summary response")
        {
            Ok(data) => {
                let original = data_message(data);
                (SummaryOutcome::decode(&original, job), Some(original))
            }
            Err(error) => (SummaryOutcome::Failed(error), None),
        };
        let record = SummaryRecord {
            call: call(
                Feature::Summary,
                &state.workspace,
                json!({"fake_job":job.id.as_str()}),
            ),
            observed_job: job.clone(),
        };
        Ok(response(record, outcome, original, Feature::Summary))
    }

    fn close(&mut self) -> BoxFuture<'_, Result<(), hbs_rpc::Error>> {
        let mut state = self.0.lock().unwrap();
        state.inspections.close();
        state.closes += 1;
        if let Some(sender) = state.events.take() {
            let _ =
                sender.unbounded_send(McpEvent::Transport(Event::Ended(EndReason::StdoutClosed)));
        }
        Box::pin(async { Ok(()) })
    }
    fn end_reason(&self) -> Option<EndReason> {
        self.0.lock().unwrap().end.clone()
    }
    fn monitor(&self) -> Option<backend::EndMonitor> {
        let state = Arc::downgrade(&self.0);
        Some(Arc::new(move || {
            state.upgrade()?.lock().unwrap().end.clone()
        }))
    }
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let target =
            fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
        let root = loop {
            // SAFETY: GUID output is owned; CoCreateGuid needs no COM apartment.
            let id = unsafe { CoCreateGuid() }.unwrap();
            let root = target.join(format!("t053-model-{id:?}"));
            match fs::create_dir(&root) {
                Ok(()) => break root,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("reserve model fixture: {error}"),
            }
        };
        for workspace in ["workspace", "other-workspace"] {
            fs::create_dir(root.join(workspace)).unwrap();
            fs::write(root.join(workspace).join("fake.csv"), SOURCE).unwrap();
        }
        Self { root }
    }
    fn workspace(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
    fn directory(&self) -> PathBuf {
        self.root.join("state")
    }
    fn input(&self, name: &str) -> (DiskSnapshot, Editor, MockRun) {
        let file = crate::open_file(&self.workspace(name).join("fake.csv")).unwrap();
        let input = MockRun {
            script: file.disk.path().to_owned(),
            bench_config: None,
            elf_path: None,
            report: None,
        };
        (file.disk, Editor::new(file.document), input)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let result = fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"))
            .and_then(|target| {
                if self.root == target || !self.root.starts_with(target) {
                    return Err(io::Error::other("fixture outside target"));
                }
                fs::remove_dir_all(&self.root)
            });
        if let Err(error) = result {
            if std::thread::panicking() {
                let _ = std::io::Write::write_fmt(
                    &mut io::stderr().lock(),
                    format_args!("run fixture cleanup: {error}\n"),
                );
            } else {
                panic!("run fixture cleanup: {error}");
            }
        }
    }
}

struct Harness {
    model: RunModel,
    pool: LocalPool,
    peer: Arc<Mutex<FakeState>>,
}

#[test]
fn authoring_start_checks_all_source_states_and_persists_both_files_before_reopening() {
    use crate::authoring::{ArtifactState, AuthoringCommand, AuthoringResult, PlanError};
    use crate::service::{DocumentCommand, Project};
    use gpui::{AppContext, TestAppContext};
    let fixture = Fixture::new();
    let workspace = fixture.workspace("workspace");
    let initial_source = "tc 1\r\n  slot 1 window 30\r\n    FakeRun\r\n";
    let initial_csv = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeRun,,30,\n";
    fs::write(workspace.join("fake.hbtc"), initial_source).unwrap();
    fs::write(workspace.join("fake.csv"), initial_csv).unwrap();
    let cx = TestAppContext::single();
    let project = cx.update(|cx| cx.new(|cx| Project::new(workspace, cx)));
    let task = cx.update(|cx| project.update(cx, |p, cx| p.open_authoring("fake.hbtc".into(), cx)));
    cx.run_until_parked();
    let document = task.now_or_never().unwrap().unwrap();
    let snapshot = cx.read(|cx| document.read(cx).snapshot().clone());
    let line = snapshot.source.line_id(3).unwrap();
    let operation = cx.read(|cx| {
        document.read(cx).submit(AuthoringCommand::Edit {
            base: Some(snapshot.stamp),
            edits: vec![hbs_script::Edit::SetField {
                line,
                field: hbs_script::Field::Description,
                value: "saved".into(),
            }],
        })
    });
    cx.run_until_parked();
    operation.now_or_never().unwrap().unwrap();
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    let dirty = cx.read(|cx| document.read(cx).snapshot().clone());
    assert!(
        matches!(h.model.authoring_start_availability(&dirty), Err(RunError::Authoring(ref e)) if matches!(e.as_ref(), AuthoringRunError::UnsavedSource))
    );
    let operation = cx.read(|cx| document.read(cx).submit(DocumentCommand::Save));
    cx.run_until_parked();
    assert!(matches!(
        operation.now_or_never().unwrap().unwrap().result,
        AuthoringResult::Saved(_)
    ));
    let saved = cx.read(|cx| document.read(cx).snapshot().clone());
    assert_eq!(saved.stamp.revision().to_string(), "r1");
    assert!(h.model.authoring_start_availability(&saved).is_ok());
    let mut bad = saved.clone();
    bad.plan = Err(Arc::new(PlanError::Diagnostics(
        hbs_script::Document::from_text("tc\n")
            .generate()
            .unwrap_err(),
    )));
    assert!(
        matches!(h.model.authoring_start_availability(&bad), Err(RunError::Authoring(ref e)) if matches!(e.as_ref(), AuthoringRunError::NoPlan(_)))
    );
    let mut bad = saved.clone();
    let mut artifact = (*bad.artifact).clone();
    artifact.state = ArtifactState::Missing;
    bad.artifact = Arc::new(artifact);
    assert!(
        matches!(h.model.authoring_start_availability(&bad), Err(RunError::Authoring(ref e)) if matches!(e.as_ref(), AuthoringRunError::Artifact(_)))
    );
    assert!(h.plan().start_inputs.is_empty());
    h.plan().starts.push_back(started());
    let input = MockRun {
        script: saved.artifact.path.clone(),
        bench_config: None,
        elf_path: None,
        report: None,
    };
    let id = h
        .pool
        .run_until(h.model.start_authoring(&saved, input, Duration::ZERO))
        .unwrap();
    let expected_source = "tc 1\r\n  slot 1 window 30\r\n    FakeRun | saved\r\n";
    let expected_csv =
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeRun,,30,saved\n";
    let record = h.model.record(id).unwrap();
    assert_eq!(record.source.bytes.as_ref(), expected_csv.as_bytes());
    assert_eq!(
        record.source.authoring.as_ref().unwrap().bytes.as_ref(),
        expected_source.as_bytes()
    );
    assert_eq!(
        record.source.authoring.as_ref().unwrap().path,
        saved.disk.path()
    );
    assert_eq!(record.source.revision_label, "r1");
    assert!(record.source.revision.is_none());
    assert_eq!(h.plan().start_inputs.len(), 1);
    drop(h);
    let restored = Harness::new(&fixture, "workspace");
    let record = restored.model.record(id).unwrap();
    assert_eq!(record.source.bytes.as_ref(), expected_csv.as_bytes());
    assert_eq!(
        record.source.authoring.as_ref().unwrap().bytes.as_ref(),
        expected_source.as_bytes()
    );
    assert_eq!(record.source.revision_label, "r1");
    assert!(record.source.stamp.is_none());
    let RecordedAuthoringState::Ready(map) = record
        .source
        .authoring_map(Some(expected_source.as_bytes()))
    else {
        panic!()
    };
    assert_eq!(
        map.locate_row(map.document.rows()[0].id)
            .unwrap()
            .current_line,
        Some(3)
    );
    assert!(restored.plan().start_inputs.is_empty());
}

impl Harness {
    fn new(fixture: &Fixture, name: &str) -> Self {
        Self::at(fixture.workspace(name), Some(&fixture.directory()))
    }
    fn at(workspace: PathBuf, directory: Option<&Path>) -> Self {
        let peer = Arc::new(Mutex::new(FakeState::default()));
        let (model, driver) =
            RunModel::with_backend(workspace, directory, Box::new(FakeBackend(peer.clone())));
        let pool = LocalPool::new();
        pool.spawner().spawn_local(driver).unwrap();
        Self { model, pool, peer }
    }
    fn plan(&self) -> MutexGuard<'_, FakeState> {
        self.peer.lock().unwrap()
    }
    fn connect(&mut self) {
        self.pool
            .run_until(
                self.model
                    .connect(Some(r"C:\FAKE-ONLY\fake-hilbench.exe".into())),
            )
            .unwrap();
    }
    fn start(&mut self, disk: &DiskSnapshot, editor: &Editor, input: MockRun) -> RunId {
        self.pool
            .run_until(self.model.start(
                disk,
                editor.document(),
                stamp(editor),
                input,
                Duration::ZERO,
            ))
            .unwrap()
    }
    fn poll(&mut self, milliseconds: u64) -> bool {
        self.pool
            .run_until(self.model.poll_job(Duration::from_millis(milliseconds)))
            .unwrap()
    }
    fn persisted_path(&self) -> PathBuf {
        self.model.store.as_ref().unwrap().path().to_owned()
    }
}

fn stamp(editor: &Editor) -> RevisionStamp {
    RevisionStamp::new(DocumentId::new(), EditorId::new(), editor.revision())
}

fn edit(editor: &mut Editor) {
    let end = editor.document().as_bytes().len();
    editor
        .apply(&[Edit::Replace {
            span: Span { start: end, end },
            text: "# fake edit\n".into(),
        }])
        .unwrap();
}

#[test]
fn gpui_service_drains_idle_events_notifies_disconnect_and_releases_all_owners() {
    // T061 decision 11 / acceptance 16. No view, process, response request,
    // clock, or sleep drives event consumption. Parked tasks must be ready now.
    use crate::run_service::RunService;
    use gpui::TestAppContext;
    use std::{cell::RefCell, rc::Rc};

    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let peer = Arc::new(Mutex::new(FakeState::default()));
    peer.lock().unwrap().starts.push_back(started());
    let (model, driver) = RunModel::with_backend(
        fixture.workspace("workspace"),
        Some(&fixture.directory()),
        Box::new(FakeBackend(Arc::clone(&peer))),
    );
    let owner = Arc::downgrade(&model.owner);
    let observer = model.observer();
    let cx = TestAppContext::single();
    let opening = cx.update(|cx| RunService::from_model(model, driver, cx));
    cx.run_until_parked();
    let service = opening
        .now_or_never()
        .expect("open should finish without waits");
    let connected = cx.update(|cx| {
        service
            .read(cx)
            .execute(|model| Box::pin(model.connect(None)), cx)
    });
    cx.run_until_parked();
    connected
        .now_or_never()
        .expect("fake connect completed")
        .unwrap()
        .unwrap();
    let run = cx.update(|cx| {
        service.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    model
                        .start(
                            &disk,
                            editor.document(),
                            stamp(&editor),
                            input,
                            Duration::ZERO,
                        )
                        .await
                })
            },
            cx,
        )
    });
    cx.run_until_parked();
    let id = run
        .now_or_never()
        .expect("fake start completed")
        .unwrap()
        .unwrap();
    for index in 0..20 {
        peer.lock()
            .unwrap()
            .events
            .as_ref()
            .unwrap()
            .unbounded_send(McpEvent::Transport(Event::Stderr(
                format!("fake {index}").into_bytes(),
            )))
            .unwrap();
    }
    cx.run_until_parked();
    cx.read(|cx| {
        let service = service.read(cx);
        assert_eq!(service.connection().events.len(), 16);
        assert_eq!(service.connection().discarded_events, 4);
        assert_eq!(service.connection().state, ConnectionState::Connected);
        assert_eq!(service.snapshot().records[0].id, id);
        assert_eq!(
            service.snapshot().records[0].status.as_ref().unwrap().state,
            JobState::Running
        );
    });
    let notifications = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&notifications);
    let subscription = cx.update(|cx| {
        cx.observe(&service, move |entity, cx| {
            captured
                .borrow_mut()
                .push(entity.read(cx).connection().state.clone());
        })
    });
    let sender = peer.lock().unwrap().events.take().unwrap();
    sender
        .unbounded_send(McpEvent::Transport(Event::Ended(EndReason::StdoutClosed)))
        .unwrap();
    drop(sender);
    cx.run_until_parked();
    let disconnected =
        ConnectionState::Disconnected(DisconnectReason::Transport(EndReason::StdoutClosed));
    assert!(notifications.borrow().contains(&disconnected));
    cx.read(|cx| {
        let service = service.read(cx);
        assert_eq!(service.connection().state, disconnected);
        let record = &service.snapshot().records[0];
        assert_eq!(record.job, Some(job_id()));
        assert_eq!(record.status.as_ref().unwrap().state, JobState::Running);
    });
    drop(subscription);
    cx.update(|_| drop(service));
    cx.run_until_parked();
    assert!(owner.upgrade().is_none(), "background model owner released");
    assert!(
        !observer.hub.is_alive(),
        "driver task released despite retained observer"
    );
}

#[test]
fn gpui_service_publishes_idle_termination_without_events_or_requests() {
    // T063 decisions 1/6/8, acceptance 8/9; T053 decision 7 / HC-108.
    // Only the transport end signal changes. No event, request, clock advance,
    // window, or manual model notification may drive foreground publication.
    use crate::run_service::RunService;
    use gpui::TestAppContext;
    use std::{cell::RefCell, rc::Rc};

    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let peer = Arc::new(Mutex::new(FakeState::default()));
    peer.lock().unwrap().starts.push_back(started());
    let (model, driver) = RunModel::with_backend(
        fixture.workspace("workspace"),
        Some(&fixture.directory()),
        Box::new(FakeBackend(Arc::clone(&peer))),
    );
    let persisted_path = model.store.as_ref().unwrap().path().to_owned();
    let observer = model.observer();
    let cx = TestAppContext::single();
    let opening = cx.update(|cx| RunService::from_model(model, driver, cx));
    cx.run_until_parked();
    let service = opening.now_or_never().expect("open completed");
    let started = cx.update(|cx| {
        service.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    model.connect(None).await?;
                    model
                        .start(
                            &disk,
                            editor.document(),
                            stamp(&editor),
                            input,
                            Duration::ZERO,
                        )
                        .await
                })
            },
            cx,
        )
    });
    cx.run_until_parked();
    started
        .now_or_never()
        .expect("all requests completed")
        .unwrap()
        .unwrap();
    let before = cx.read(|cx| {
        let service = service.read(cx);
        assert_eq!(service.connection().state, ConnectionState::Connected);
        assert!(service.connection().events.is_empty());
        assert_eq!(
            service.snapshot().records[0].status.as_ref().unwrap().state,
            JobState::Running
        );
        format!("{:?}", service.snapshot())
    });
    let persisted = fs::read(&persisted_path).unwrap();
    let notifications = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&notifications);
    let subscription = cx.update(|cx| {
        cx.observe(&service, move |entity, cx| {
            captured
                .borrow_mut()
                .push(entity.read(cx).connection().state.clone());
        })
    });
    let signal = {
        let mut peer = peer.lock().unwrap();
        peer.end = Some(EndReason::StdoutClosed);
        peer.termination.take().unwrap()
    };
    signal.send(EndReason::StdoutClosed).unwrap();
    cx.run_until_parked();
    let disconnected =
        ConnectionState::Disconnected(DisconnectReason::Transport(EndReason::StdoutClosed));
    assert_eq!(observer.connection().state, disconnected);
    cx.read(|cx| {
        let service = service.read(cx);
        assert_eq!(
            service.connection().state,
            disconnected,
            "idle termination must publish to the foreground"
        );
        assert_eq!(
            format!("{:?}", service.snapshot()),
            before,
            "job records are unchanged"
        );
        assert!(service.connection().events.is_empty());
        assert_eq!(service.connection().discarded_events, 0);
    });
    assert!(
        notifications.borrow().contains(&disconnected),
        "entity notification follows publication"
    );
    assert_eq!(fs::read(&persisted_path).unwrap(), persisted);
    let state = peer.lock().unwrap();
    assert!(state.events.is_some(), "event stream remains open");
    assert_eq!(state.start_inputs.len(), 1);
    assert!(state.get_ids.is_empty());
    assert!(state.cancel_ids.is_empty());
    assert!(state.summary_jobs.is_empty());
    drop(state);
    drop(subscription);
    cx.update(|_| drop(service));
    cx.run_until_parked();
    assert!(!observer.hub.is_alive());
}

#[test]
fn gpui_service_runs_operations_in_order_and_drop_cancels_pending_local_work() {
    // T061 decision 11: queued service requests run once in order, and dropping
    // the entity drops the local model/tasks without a remote cancel request.
    use crate::run_service::{RunService, RunServiceError};
    use gpui::TestAppContext;

    let fixture = Fixture::new();
    let peer = Arc::new(Mutex::new(FakeState::default()));
    let (model, driver) = RunModel::with_backend(
        fixture.workspace("workspace"),
        Some(&fixture.directory()),
        Box::new(FakeBackend(Arc::clone(&peer))),
    );
    let owner = Arc::downgrade(&model.owner);
    let observer = model.observer();
    let cx = TestAppContext::single();
    let opening = cx.update(|cx| RunService::from_model(model, driver, cx));
    cx.run_until_parked();
    let service = opening.now_or_never().expect("open completed");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&seen);
    let (release, wait) = oneshot::channel::<()>();
    let first = cx.update(|cx| {
        service.read(cx).execute(
            move |_| {
                Box::pin(async move {
                    captured.lock().unwrap().push(1);
                    let _ = wait.await;
                    captured.lock().unwrap().push(2);
                })
            },
            cx,
        )
    });
    let captured = Arc::clone(&seen);
    let second = cx.update(|cx| {
        service.read(cx).execute(
            move |_| {
                Box::pin(async move {
                    captured.lock().unwrap().push(3);
                })
            },
            cx,
        )
    });
    cx.run_until_parked();
    assert_eq!(*seen.lock().unwrap(), [1]);
    release.send(()).unwrap();
    cx.run_until_parked();
    first.now_or_never().expect("first completed").unwrap();
    second.now_or_never().expect("second completed").unwrap();
    assert_eq!(*seen.lock().unwrap(), [1, 2, 3]);

    let (release, wait) = oneshot::channel::<()>();
    let pending = cx.update(|cx| {
        service.read(cx).execute(
            move |_| {
                Box::pin(async move {
                    let _ = wait.await;
                })
            },
            cx,
        )
    });
    cx.run_until_parked();
    cx.update(|_| drop(service));
    cx.run_until_parked();
    assert_eq!(
        pending
            .now_or_never()
            .expect("drop completed pending waiter"),
        Err(RunServiceError::Closed)
    );
    assert!(release.send(()).is_err(), "operation future was dropped");
    assert!(owner.upgrade().is_none());
    assert!(!observer.hub.is_alive());
    assert!(peer.lock().unwrap().cancel_ids.is_empty());
}

#[test]
fn unsaved_external_and_script_mismatch_send_no_start() {
    // AC 1 / I9: execution uses saved bytes, and file detection is authoritative.
    let fixture = Fixture::new();
    let (disk, mut editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    edit(&mut editor);
    assert!(matches!(
        h.pool.run_until(h.model.start(
            &disk,
            editor.document(),
            stamp(&editor),
            input.clone(),
            Duration::ZERO
        )),
        Err(RunError::UnsavedChanges)
    ));
    editor.undo().unwrap();
    fs::write(disk.path(), b"fake external bytes").unwrap();
    assert!(matches!(
        h.pool.run_until(h.model.start(
            &disk,
            editor.document(),
            stamp(&editor),
            input.clone(),
            Duration::ZERO
        )),
        Err(RunError::ExternalChange(_))
    ));
    fs::write(disk.path(), SOURCE).unwrap();
    let wrong = MockRun {
        script: fixture.workspace("other-workspace").join("fake.csv"),
        ..input
    };
    assert!(matches!(
        h.pool.run_until(h.model.start(
            &disk,
            editor.document(),
            stamp(&editor),
            wrong,
            Duration::ZERO
        )),
        Err(RunError::ScriptMismatch)
    ));
    assert_eq!(h.plan().start_inputs.len(), 0);
    assert!(h.model.records().is_empty());
}

#[test]
fn start_once_keeps_opaque_job_and_only_explicit_optional_inputs() {
    // AC 1/2/3, RUN-5, HC-219: exact ID and caller-selected options, no retries.
    let fixture = Fixture::new();
    let (disk, editor, mut input) = fixture.input("workspace");
    input.bench_config = Some(r"C:\FAKE-ONLY\explicit.yaml".into());
    input.elf_path = Some(r"C:\FAKE-ONLY\explicit.elf".into());
    input.report = Some(" fake explicit report ".into());
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let id = h.start(&disk, &editor, input.clone());
    let record = h.model.record(id).unwrap();
    assert_eq!(record.job, Some(job_id()));
    assert!(matches!(record.start, StartState::Started));
    assert!(record.retained && record.blocks_start());
    assert_eq!(record.input, input);
    assert!(record.start_evidence.response.is_some());
    assert!(
        matches!(h.pool.run_until(h.model.start(&disk, editor.document(), stamp(&editor), input.clone(), Duration::ZERO)), Err(RunError::Blocked(blocker)) if blocker == id)
    );
    assert_eq!(h.plan().start_inputs, vec![input]);
}

#[test]
fn busy_is_original_evidence_without_retention_or_automatic_retry() {
    // AC 2 / HC-103/219: busy is not a started or unknown run.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    let rejection = JobRejection {
        code: "busy".into(),
        message: "fake busy original".into(),
    };
    h.plan()
        .starts
        .push_back(StartOutcome::NotStarted(rejection.clone()));
    h.connect();
    let id = h.start(&disk, &editor, input.clone());
    let record = h.model.record(id).unwrap();
    assert!(matches!(&record.start, StartState::NotStarted(reason) if *reason == rejection));
    assert!(!record.retained);
    assert!(!h.persisted_path().exists());
    assert!(!h.poll(99_000));
    assert_eq!(h.plan().start_inputs, vec![input]);
    assert!(h.model.start_availability(&disk, editor.document()).is_ok());
}

#[test]
fn unknown_start_survives_reopen_and_time_without_reconnection() {
    // AC 2/4/6, I7, HC-099/219: lost start response can only be explicitly resolved.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(StartOutcome::Unknown(unknown()));
    h.connect();
    let id = h.start(&disk, &editor, input);
    let path = h.persisted_path();
    let bytes = fs::read(&path).unwrap();
    assert!(matches!(
        h.model.record(id).unwrap().start,
        StartState::Unknown
    ));
    assert!(!h.poll(u64::MAX));
    drop(h);
    let reopened = Harness::new(&fixture, "workspace");
    assert!(reopened.model.storage_error().is_none());
    assert!(
        matches!(reopened.model.start_availability(&disk, editor.document()), Err(RunError::Blocked(blocker)) if blocker == id)
    );
    assert!(matches!(
        reopened.model.record(id).unwrap().start,
        StartState::Unknown
    ));
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert!(reopened.plan().connections.is_empty());
    assert!(reopened.plan().start_inputs.is_empty());
}

#[test]
fn retained_job_reopens_stopped_and_blocks_only_its_workspace() {
    // AC 3/4, decisions 4/5: restart does not observe or retry a retained job.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let id = h.start(&disk, &editor, input);
    drop(h);
    let h = Harness::new(&fixture, "workspace");
    let record = h.model.record(id).unwrap();
    assert_eq!(record.job, Some(job_id()));
    assert_eq!(record.observation, Observation::Stopped);
    assert!(!h.model.query_due(Duration::from_secs(999)));
    assert!(matches!(
        h.model.start_availability(&disk, editor.document()),
        Err(RunError::Blocked(_))
    ));
    let (disk, editor, input) = fixture.input("other-workspace");
    let mut other = Harness::new(&fixture, "other-workspace");
    other.plan().starts.push_back(started());
    other.connect();
    other.start(&disk, &editor, input);
    assert_eq!(other.plan().start_inputs.len(), 1);
    assert!(h.plan().connections.is_empty());
}

#[test]
fn damaged_and_unknown_version_state_block_without_rewrite() {
    // AC 5 / decision 3: malformed and future-version files never become empty state.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(StartOutcome::Unknown(unknown()));
    h.connect();
    h.start(&disk, &editor, input.clone());
    let path = h.persisted_path();
    let mut future: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(future["format"], json!(3));
    future["format"] = json!(999);
    drop(h);
    for bytes in [
        b"fake broken state".to_vec(),
        serde_json::to_vec(&future).unwrap(),
    ] {
        fs::write(&path, &bytes).unwrap();
        let mut reopened = Harness::new(&fixture, "workspace");
        assert!(reopened.model.storage_error().is_some());
        assert!(matches!(
            reopened.pool.run_until(reopened.model.start(
                &disk,
                editor.document(),
                stamp(&editor),
                input.clone(),
                Duration::ZERO
            )),
            Err(RunError::Storage(_))
        ));
        assert!(reopened.plan().connections.is_empty());
        assert!(reopened.plan().start_inputs.is_empty());
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn omitted_or_uncreatable_storage_prevents_any_connection_or_start() {
    // AC 1, decisions 2/3: no fallback state location.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let invalid = fixture.root.join("fake-file-not-directory");
    fs::write(&invalid, b"fake").unwrap();
    for directory in [None, Some(invalid.as_path())] {
        let mut h = Harness::at(fixture.workspace("workspace"), directory);
        assert!(matches!(
            h.pool.run_until(h.model.connect(None)),
            Err(RunError::Storage(_))
        ));
        assert!(matches!(
            h.pool.run_until(h.model.start(
                &disk,
                editor.document(),
                stamp(&editor),
                input.clone(),
                Duration::ZERO
            )),
            Err(RunError::Storage(_))
        ));
        assert!(h.plan().connections.is_empty());
        assert!(h.plan().start_inputs.is_empty());
    }
}

#[test]
fn explicit_forget_resolves_unknown_or_job_without_sending_cancel() {
    // AC 6 / decision 4: forgetting is a local user action, never cancellation.
    for outcome in [started(), StartOutcome::Unknown(unknown())] {
        let fixture = Fixture::new();
        let (disk, editor, input) = fixture.input("workspace");
        let mut h = Harness::new(&fixture, "workspace");
        h.plan().starts.push_back(outcome);
        h.connect();
        let id = h.start(&disk, &editor, input);
        h.model.forget(id).unwrap();
        assert!(h.model.records().is_empty());
        assert!(h.model.start_availability(&disk, editor.document()).is_ok());
        assert!(!h.persisted_path().exists());
        assert_eq!(h.plan().cancel_ids.len(), 0);
        assert_eq!(h.plan().start_inputs.len(), 1);
    }
}

#[test]
fn injected_one_second_schedule_continues_unknown_status_and_stops_when_idle() {
    // AC 7/8 / HC-220, PF-4, decision 6: a Studio constant, not runner timing knowledge.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    assert!(!h.poll(0));
    h.plan().starts.push_back(started());
    h.plan().gets.extend([
        GetJobOutcome::Snapshot(snapshot("fake-future-state")),
        GetJobOutcome::Snapshot(snapshot("running")),
    ]);
    let id = h.start(&disk, &editor, input);
    assert!(h.poll(0));
    let observed = h.model.record(id).unwrap().status.as_ref().unwrap();
    assert_eq!(observed.raw, "fake-future-state");
    assert_eq!(observed.state, JobState::Unknown);
    assert!(!observed.is_active() && !observed.is_terminal());
    assert!(!h.poll(999));
    assert!(h.poll(1000));
    assert!(!h.poll(1999));
    h.model.stop_observing();
    assert!(!h.poll(2000));
    assert_eq!(h.plan().get_ids, vec![job_id(), job_id()]);
    assert!(h.plan().summary_jobs.is_empty());
    assert!(h.plan().cancel_ids.is_empty());
}

#[test]
fn stopped_observation_reconnects_same_workspace_and_job_once_without_start() {
    // AC 9/11 / HC-097/099/168: explicit reconnection is exactly one get, never start.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let id = h.start(&disk, &editor, input);
    h.model.stop_observing();
    assert_eq!(
        h.model.record(id).unwrap().observation,
        Observation::Stopped
    );
    assert!(!h.poll(1000));
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("running")));
    h.pool
        .run_until(h.model.reconnect(
            Some(r"C:\FAKE-ONLY\reconnected.exe".into()),
            id,
            Duration::from_secs(10),
        ))
        .unwrap();
    assert_eq!(h.plan().connections.len(), 2);
    {
        let peer = h.plan();
        assert_eq!(peer.connections[0].1, peer.connections[1].1);
    }
    assert_eq!(h.plan().get_ids, vec![job_id()]);
    assert_eq!(h.plan().start_inputs.len(), 1);
    assert!(h.plan().cancel_ids.is_empty());
    assert!(!h.poll(10_999));
}

#[test]
fn resume_observing_uses_only_current_session_and_saved_identifier() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    h.plan().starts.push_back(started());
    let id = h.start(&disk, &editor, input);
    drop(h);
    let mut h = Harness::new(&fixture, "workspace");
    assert_eq!(
        h.model.record(id).unwrap().observation,
        Observation::Stopped
    );
    assert!(matches!(
        h.pool
            .run_until(h.model.resume_observing(id, Duration::ZERO)),
        Err(RunError::NotConnected)
    ));
    assert!(h.plan().connections.is_empty());
    h.connect();
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("running")));
    h.pool
        .run_until(h.model.resume_observing(id, Duration::from_secs(10)))
        .unwrap();
    assert_eq!(h.plan().connections.len(), 1);
    assert_eq!(h.plan().get_ids, vec![job_id()]);
    assert!(h.plan().start_inputs.is_empty());
    assert!(h.plan().cancel_ids.is_empty());
    assert_eq!(
        h.model.record(id).unwrap().observation,
        Observation::Watching
    );
    assert!(!h.model.query_due(Duration::from_millis(10_999)));
    assert!(h.model.query_due(Duration::from_secs(11)));
}

#[test]
fn resume_observing_keeps_not_found_and_rejects_absent_job_without_connecting() {
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.connect();
    h.plan().starts.push_back(StartOutcome::Unknown(unknown()));
    let unknown_id = h.start(&disk, &editor, input.clone());
    assert!(matches!(
        h.pool
            .run_until(h.model.resume_observing(unknown_id, Duration::ZERO)),
        Err(RunError::NoJob(_))
    ));
    h.model.forget(unknown_id).unwrap();
    h.plan().starts.push_back(started());
    let id = h.start(&disk, &editor, input);
    for code in ["unknown_job", "not_found"] {
        let reason = JobRejection {
            code: code.into(),
            message: "FAKE missing".into(),
        };
        h.plan()
            .gets
            .push_back(GetJobOutcome::NotFound(reason.clone()));
        h.pool
            .run_until(h.model.resume_observing(id, Duration::ZERO))
            .unwrap();
        assert_eq!(
            h.model.record(id).unwrap().observation,
            Observation::NotFound(reason)
        );
        assert!(!h.model.record(id).unwrap().terminal_observed());
        assert!(!h.model.query_due(Duration::MAX));
    }
    assert_eq!(h.plan().connections.len(), 1);
    assert_eq!(h.plan().get_ids.len(), 2);
}

#[test]
fn not_found_retains_exact_reason_and_never_infers_terminal() {
    // AC 11 / HC-168/220: unknown_job/not_found need user resolution.
    for code in ["unknown_job", "not_found"] {
        let fixture = Fixture::new();
        let (disk, editor, input) = fixture.input("workspace");
        let mut h = Harness::new(&fixture, "workspace");
        h.plan().starts.push_back(started());
        h.connect();
        let id = h.start(&disk, &editor, input);
        let reason = JobRejection {
            code: code.into(),
            message: "fake not found original".into(),
        };
        h.plan()
            .gets
            .push_back(GetJobOutcome::NotFound(reason.clone()));
        assert!(h.poll(0));
        let record = h.model.record(id).unwrap();
        assert_eq!(record.observation, Observation::NotFound(reason));
        assert!(!record.terminal_observed());
        assert!(record.retained && record.blocks_start());
        assert_eq!(record.job, Some(job_id()));
        assert!(!h.poll(99_000));
        assert!(h.plan().summary_jobs.is_empty());
        assert!(h.persisted_path().exists());
    }
}

#[test]
fn unknown_cancel_is_once_and_terminal_query_releases_start_block() {
    // AC 10 / HC-222: cancel uncertainty does not create a second start blocker.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let id = h.start(&disk, &editor, input.clone());
    h.plan()
        .cancels
        .push_back(CancelOutcome::Unknown(unknown()));
    h.pool.run_until(h.model.cancel(id)).unwrap();
    assert!(matches!(
        h.pool.run_until(h.model.cancel(id)),
        Err(RunError::AlreadyRequested)
    ));
    assert!(matches!(
        h.model.record(id).unwrap().cancel_outcome,
        Some(CancelOutcome::Unknown(_))
    ));
    assert!(!h.model.record(id).unwrap().terminal_observed());
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("cancelled")));
    h.plan().summaries.push_back(Ok(summary(Some(false))));
    assert!(h.poll(0));
    assert!(h.model.start_availability(&disk, editor.document()).is_ok());
    h.plan().starts.push_back(started());
    h.start(&disk, &editor, input);
    assert_eq!(h.plan().cancel_ids, vec![job_id()]);
    assert_eq!(h.plan().start_inputs.len(), 2);
}

#[test]
fn terminal_summary_is_once_and_keeps_facts_limitations_and_disagreement() {
    // AC 14, HC-112/223/224, decision 8: facts are distinct from the job state.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let id = h.start(&disk, &editor, input);
    assert!(matches!(
        h.model.record(id).unwrap().result,
        ResultState::BeforeSummary
    ));
    assert!(h.plan().summary_jobs.is_empty());
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("failed")));
    h.plan().summaries.push_back(Ok(summary(Some(true))));
    assert!(h.poll(0));
    assert!(!h.poll(1_000_000));
    let record = h.model.record(id).unwrap();
    assert_eq!(record.observation, Observation::Terminal);
    assert_eq!(
        record.disagreement,
        Some(SummaryDisagreement {
            job_status: status("failed", JobState::Failed),
            reported_passed: true
        })
    );
    let ResultState::Received(outcome) = &record.result else {
        panic!("expected summary response");
    };
    let SummaryOutcome::Summary(summary) = outcome.as_ref() else {
        panic!("expected summary facts");
    };
    assert_eq!(summary.facts.reported_passed(), Some(true));
    assert_eq!(summary.facts.reporting_complete, Some(false));
    assert!(
        summary
            .limitations
            .contains(&hbs_hilbench::SummaryLimitation::ReportingIncomplete)
    );
    assert!(
        summary
            .limitations
            .contains(&hbs_hilbench::SummaryLimitation::WarningsPresent)
    );
    assert_eq!(
        summary.observed_job.observed_exit_code.as_deref(),
        Some("0")
    );
    assert_eq!(h.plan().summary_jobs.len(), 1);
    assert!(!record.retained);
    assert!(!h.persisted_path().exists());
}

#[test]
fn missing_summary_verdict_stays_missing_even_when_job_passed_and_exit_zero() {
    // AC 14 / HC-112: passed status, ok response and exit 0 cannot invent run.passed.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let id = h.start(&disk, &editor, input);
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("passed")));
    h.plan().summaries.push_back(Ok(summary(None)));
    assert!(h.poll(0));
    let ResultState::Received(outcome) = &h.model.record(id).unwrap().result else {
        panic!();
    };
    let SummaryOutcome::Summary(summary) = outcome.as_ref() else {
        panic!();
    };
    assert_eq!(summary.facts.reported_passed(), None);
    assert!(
        summary
            .limitations
            .contains(&hbs_hilbench::SummaryLimitation::VerdictNotProvided)
    );
    assert_eq!(h.model.record(id).unwrap().disagreement, None);
}

#[test]
fn summary_failure_survives_new_start_and_restart_without_resending_summary() {
    // AC 14 / retention constraint: terminal unblocks, failed summary remains separately.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let old = h.start(&disk, &editor, input.clone());
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("passed")));
    h.plan().summaries.push_back(Err(unknown()));
    assert!(h.poll(0));
    assert!(h.model.record(old).unwrap().retained);
    assert!(h.model.record(old).unwrap().terminal_observed());
    assert!(h.model.start_availability(&disk, editor.document()).is_ok());
    h.plan().starts.push_back(started());
    let new = h.start(&disk, &editor, input);
    assert_ne!(old, new);
    assert_eq!(h.model.records().len(), 2);
    drop(h);
    let mut reopened = Harness::new(&fixture, "workspace");
    assert!(reopened.model.storage_error().is_none());
    assert_eq!(reopened.model.records().len(), 2);
    assert!(reopened.model.record(old).unwrap().summary_attempted);
    assert!(reopened.model.record(old).unwrap().retained);
    assert!(
        matches!(reopened.model.start_availability(&disk, editor.document()), Err(RunError::Blocked(blocker)) if blocker == new)
    );
    reopened
        .plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("passed")));
    reopened
        .pool
        .run_until(reopened.model.reconnect(None, old, Duration::ZERO))
        .unwrap();
    assert!(reopened.plan().summary_jobs.is_empty());
    assert!(reopened.plan().start_inputs.is_empty());
}

#[test]
fn source_bytes_revision_and_freshness_survive_edit_save_and_reopen() {
    // AC 15 / I3/I9, HC-123: start snapshot is immutable, revisions are not global identity.
    let fixture = Fixture::new();
    let (disk, mut editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let revision = editor.revision();
    let id = h.start(&disk, &editor, input);
    let source_stamp = h.model.record(id).unwrap().source.stamp.clone().unwrap();
    assert_eq!(
        h.model.record(id).unwrap().source.freshness(&source_stamp),
        Freshness::Current
    );
    let other_editor = Editor::new(Document::parse(SOURCE).unwrap());
    assert_eq!(
        h.model
            .record(id)
            .unwrap()
            .source
            .freshness(&stamp(&other_editor)),
        Freshness::Stale
    );
    edit(&mut editor);
    crate::save_file(&disk, editor.document()).unwrap();
    let source = &h.model.record(id).unwrap().source;
    assert_eq!(source.bytes.as_ref(), SOURCE);
    assert_eq!(source.revision, Some(revision));
    let current = RevisionStamp::new(
        source_stamp.document_id().clone(),
        source_stamp.editor_id().clone(),
        editor.revision(),
    );
    assert_eq!(source.freshness(&current), Freshness::Stale);
    assert_eq!(source.freshness(&current), source_stamp.freshness(&current));
    assert_eq!(source.revision_label, format!("{revision:?}"));
    // T061 decision 8: undo restores bytes, never an earlier result's freshness.
    editor.undo().unwrap();
    assert_eq!(editor.document().as_bytes(), SOURCE);
    let undone = RevisionStamp::new(
        source_stamp.document_id().clone(),
        source_stamp.editor_id().clone(),
        editor.revision(),
    );
    assert_eq!(source.freshness(&undone), Freshness::Stale);
    drop(h);
    let reopened = Harness::new(&fixture, "workspace");
    let source = &reopened.model.record(id).unwrap().source;
    assert_eq!(source.bytes.as_ref(), SOURCE);
    assert_eq!(source.revision_label, format!("{revision:?}"));
    assert_eq!(source.revision, None);
    assert_eq!(source.stamp, None);
    assert_eq!(source.freshness(&source_stamp), Freshness::Stale);
}

#[test]
fn connection_end_preserves_job_status_identifier_and_disk_record() {
    // AC 12/13, HC-108, decision 7: disconnects are never job terminal/cancel events.
    for ended in [
        None,
        Some(EndReason::StdoutClosed),
        Some(EndReason::Fault(hbs_rpc::Error {
            kind: hbs_rpc::ErrorKind::QueueFull,
            operation: "fake receiver".into(),
            detail: "fake queue full original".into(),
            path: None,
            excerpt: b"fake excerpt".to_vec(),
        })),
    ] {
        let fixture = Fixture::new();
        let (disk, editor, input) = fixture.input("workspace");
        let mut h = Harness::new(&fixture, "workspace");
        h.plan().starts.push_back(started());
        h.connect();
        let id = h.start(&disk, &editor, input);
        let bytes = fs::read(h.persisted_path()).unwrap();
        let sender = h.plan().events.take().unwrap();
        if let Some(reason) = &ended {
            sender
                .unbounded_send(McpEvent::Transport(Event::Ended(reason.clone())))
                .unwrap();
        }
        drop(sender);
        h.pool.run_until_stalled();
        match ended {
            Some(reason) => assert_eq!(
                h.model.connection().state,
                ConnectionState::Disconnected(DisconnectReason::Transport(reason))
            ),
            None => assert_eq!(
                h.model.connection().state,
                ConnectionState::Disconnected(DisconnectReason::StreamEnded { last_fault: None })
            ),
        }
        let record = h.model.record(id).unwrap();
        assert_eq!(record.job, Some(job_id()));
        assert_eq!(record.status, Some(status("running", JobState::Running)));
        assert!(record.retained && record.blocks_start());
        assert!(!record.terminal_observed());
        assert!(!h.poll(5000));
        assert!(h.plan().cancel_ids.is_empty());
        assert!(h.plan().summary_jobs.is_empty());
        assert_eq!(fs::read(h.persisted_path()).unwrap(), bytes);
    }
}

#[test]
fn pending_cancel_allows_queries_and_late_reply_updates_only_its_original_run() {
    // AC 10/14 / HC-222: a silent cancel cannot stall observation or move its
    // eventual evidence onto a newer run. No real time or executor wake race.
    let fixture = Fixture::new();
    let (disk, editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let old = h.start(&disk, &editor, input.clone());
    let (release, receive) = oneshot::channel();
    h.plan().cancel_release = Some(receive);
    h.plan()
        .cancels
        .push_back(CancelOutcome::Unknown(unknown()));
    let mut cancel = Box::pin(h.model.request_cancel(old).unwrap());
    let waker = futures::task::noop_waker();
    assert!(
        std::future::Future::poll(cancel.as_mut(), &mut std::task::Context::from_waker(&waker))
            .is_pending()
    );
    assert!(h.model.observer().snapshot().records[0].cancel_attempted);
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("running")));
    assert!(h.poll(0));
    h.plan()
        .gets
        .push_back(GetJobOutcome::Snapshot(snapshot("cancelled")));
    h.plan().summaries.push_back(Ok(summary(Some(false))));
    assert!(h.poll(1000));
    h.plan().starts.push_back(started());
    let new = h.start(&disk, &editor, input);
    release.send(()).unwrap();
    let reply = h.pool.run_until(cancel);
    h.model.finish_cancel(reply).unwrap();
    assert!(matches!(
        h.model.record(old).unwrap().cancel_outcome,
        Some(CancelOutcome::Unknown(_))
    ));
    assert!(!h.model.record(old).unwrap().blocks_start());
    assert!(h.model.record(new).unwrap().cancel_outcome.is_none());
    assert!(!h.model.record(new).unwrap().cancel_attempted);
    assert!(h.model.record(new).unwrap().blocks_start());
    assert_eq!(h.plan().cancel_ids, vec![job_id()]);
    assert_eq!(h.plan().get_ids, vec![job_id(), job_id()]);
}

#[test]
fn pending_start_is_observable_allows_edit_and_drop_preserves_unknown_intent() {
    // AC 2/4/13/15, I7/I9: a UI can observe Requesting and keep editing while
    // waiting; abandoning that wait leaves the durable unknown start blocker.
    let fixture = Fixture::new();
    let (disk, mut editor, input) = fixture.input("workspace");
    let mut h = Harness::new(&fixture, "workspace");
    h.plan().starts.push_back(started());
    h.connect();
    let observer = h.model.observer();
    let peer = h.peer.clone();
    let (release, receive) = oneshot::channel();
    h.plan().start_release = Some(receive);
    let mut pending = Box::pin(h.model.start(
        &disk,
        editor.document(),
        stamp(&editor),
        input,
        Duration::ZERO,
    ));
    let waker = futures::task::noop_waker();
    assert!(
        std::future::Future::poll(
            pending.as_mut(),
            &mut std::task::Context::from_waker(&waker)
        )
        .is_pending()
    );
    let snapshot = observer.snapshot();
    let id = snapshot.records[0].id;
    assert!(matches!(snapshot.records[0].start, StartState::Requesting));
    assert_eq!(snapshot.records[0].source.bytes.as_ref(), SOURCE);
    edit(&mut editor);
    peer.lock()
        .unwrap()
        .events
        .as_ref()
        .unwrap()
        .unbounded_send(McpEvent::Transport(Event::Stderr(
            b"fake event while pending".to_vec(),
        )))
        .unwrap();
    h.pool.run_until_stalled();
    assert_eq!(observer.connection().events.len(), 1);
    drop(pending);
    assert!(release.send(()).is_err());
    assert!(matches!(
        h.model.record(id).unwrap().start,
        StartState::Unknown
    ));
    assert!(matches!(
        observer.snapshot().records[0].start,
        StartState::Unknown
    ));
    assert!(h.model.record(id).unwrap().blocks_start());
    assert_eq!(h.plan().start_inputs.len(), 1);
    assert!(h.plan().cancel_ids.is_empty());
    drop(observer);
    drop(h);
    let reopened = Harness::new(&fixture, "workspace");
    assert!(matches!(
        reopened.model.record(id).unwrap().start,
        StartState::Unknown
    ));
    assert_eq!(
        reopened.model.record(id).unwrap().source.bytes.as_ref(),
        SOURCE
    );
}
