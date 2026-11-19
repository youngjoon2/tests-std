//! Handwritten, in-memory protocol peer. Adapted from this repository's T111
//! fixture; no process is created and every reply uses the public decoder.
use futures::{
    channel::{mpsc, oneshot},
    future::BoxFuture,
};
use hbs_project::{
    inspection::{InspectOutcome, Inspection, InspectionMcpError, InspectionMessage},
    knowledge::{KnowledgeBackend, KnowledgeQuery, KnowledgeSource, QueryFuture},
    results::RawJson,
    run::{backend::*, *},
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Disconnected,
    Ready,
    Lifecycle,
    Busy,
    LostStart,
    QueryHold,
    CancelAccepted,
    LostCancel,
    NotFound,
    Stopped,
    Forget,
    Restored,
    Unsaved,
    Authoring,
    ResultMixed,
    ResultReading,
    ResultUnbound,
    ResultOpenQuote,
    ResultReadFailure,
    ResultEdited,
}
impl Scene {
    pub const ALL: [Self; 20] = [
        Self::Disconnected,
        Self::Ready,
        Self::Lifecycle,
        Self::Busy,
        Self::LostStart,
        Self::QueryHold,
        Self::CancelAccepted,
        Self::LostCancel,
        Self::NotFound,
        Self::Stopped,
        Self::Forget,
        Self::Restored,
        Self::Unsaved,
        Self::Authoring,
        Self::ResultMixed,
        Self::ResultReading,
        Self::ResultUnbound,
        Self::ResultOpenQuote,
        Self::ResultReadFailure,
        Self::ResultEdited,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Disconnected => "연결 안 됨",
            Self::Ready => "시작 가능",
            Self::Lifecycle => "시작됨 → active → terminal",
            Self::Busy => "busy",
            Self::LostStart => "시작 결과 불명",
            Self::QueryHold => "조회 응답 대기",
            Self::CancelAccepted => "취소 수락 → terminal cancelled",
            Self::LostCancel => "취소 결과 불명",
            Self::NotFound => "찾지 못함",
            Self::Stopped => "관찰 멈춤",
            Self::Forget => "해소",
            Self::Restored => "보관 기록 복원 뒤 다시 관찰",
            Self::Unsaved => "저장 안 됨",
            Self::Authoring => "형식 문서",
            Self::ResultMixed => "RESULT 고르지 않음 → 네 행 연결·깨진 줄·빈 줄",
            Self::ResultReading => "RESULT 읽는 중 → 1만 줄(일시적 상태)",
            Self::ResultUnbound => "RESULT 머리 없음·형태 오류",
            Self::ResultOpenQuote => "RESULT 닫히지 않은 인용",
            Self::ResultReadFailure => "RESULT 고른 파일 지우기 → 다시 읽기 실패",
            Self::ResultEdited => "RESULT 지금 문서 같음 → 가짜 문서 편집 → 다름",
        }
    }
    pub fn starts(self) -> bool {
        !matches!(
            self,
            Self::Disconnected | Self::Ready | Self::Restored | Self::Unsaved | Self::Authoring
        )
    }
    pub fn result_file(self) -> Option<&'static str> {
        match self {
            Self::ResultMixed | Self::ResultReadFailure | Self::ResultEdited => {
                Some("FAKE 한글 mixed.csv")
            }
            Self::ResultReading => Some("FAKE-large.csv"),
            Self::ResultUnbound => Some("FAKE-unbound.csv"),
            Self::ResultOpenQuote => Some("FAKE-open.csv"),
            _ => None,
        }
    }
}

pub const START: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"job_id\":\" FAKE-job / exact \",\"status\":\"queued\"}}"}]}}"#;
pub const BUSY: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"busy\",\"message\":\"FAKE busy reason\"}}"}]}}"#;
pub const RUNNING: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"running\",\"progress\":1e2,\"phase\":\"reporting\",\"current_tc\":\"01\",\"current_sequence\":\"002\"}}"}]}}"#;
pub const CANCELLED: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"status\":\"cancelled\"}}"}]}}"#;
pub const ACCEPTED: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"FAKE\":\"accepted only\"}}"}]}}"#;
pub const SUMMARY: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"test_cases\":[],\"reporting_complete\":false}}"}]}}"#;
pub const NOT_FOUND: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"not_found\",\"message\":\"FAKE missing\"}}"}]}}"#;

struct State {
    scene: Scene,
    workspace: PathBuf,
    metadata: RawJson,
    gets: usize,
    cancelled: bool,
    events: Option<mpsc::UnboundedSender<McpEvent>>,
    termination: Option<oneshot::Sender<EndReason>>,
    release: Option<oneshot::Sender<()>>,
}
#[derive(Clone)]
pub struct Peer(Arc<Mutex<State>>);
impl Peer {
    pub fn new(scene: Scene) -> Result<Self, String> {
        let message = InspectionMessage::parse(br#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[],\"command_samples\":{\"FAKE\":\"memory-peer\"}}}"}]}}"#).map_err(|e| e.to_string())?;
        let InspectOutcome::Inspection(value) = Inspection::decode(&message) else {
            return Err("가짜 metadata 해석 실패".into());
        };
        let metadata = value.command_samples.ok_or("가짜 metadata 없음")?;
        Ok(Self(Arc::new(Mutex::new(State {
            scene,
            workspace: PathBuf::new(),
            metadata,
            gets: 0,
            cancelled: false,
            events: None,
            termination: None,
            release: None,
        }))))
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn unavailable(&self) -> Unavailable {
        Unavailable {
            reason: Box::new(UnavailableReason::NotPrepared),
            workspace: self.state().workspace.clone(),
            requested_path: None,
            tool_list: None,
            contracts: Feature::Start.contracts(),
        }
    }
    fn debug_unavailable(&self) -> DebugUnavailable {
        DebugUnavailable {
            reason: Box::new(DebugUnavailableReason::Request(Box::new(
                UnavailableReason::NotPrepared,
            ))),
            capability: None,
            workspace: self.state().workspace.clone(),
            tool_list: None,
            contracts: DebugFeature::Start.contracts(),
        }
    }
    fn call(&self, feature: Feature) -> JobRecord {
        let s = self.state();
        JobRecord {
            feature,
            workspace: s.workspace.clone(),
            protocol_version: "FAKE-protocol".into(),
            tool: s.metadata.clone(),
            arguments: s.metadata.clone(),
        }
    }
    pub fn release(&self) {
        if let Some(send) = self.state().release.take() {
            let _ = send.send(());
        }
    }
}
fn response<R: Send + 'static, O: Send + 'static>(
    request: R,
    feature: Feature,
    text: Option<&'static str>,
    gate: Option<oneshot::Receiver<()>>,
    decode: impl FnOnce(Result<&InspectionMessage, JobFailure>) -> O + Send + 'static,
) -> JobPending<R, O> {
    Box::pin(async move {
        if let Some(gate) = gate {
            let _ = gate.await;
        }
        let message = text
            .ok_or(JobFailure::Mcp(InspectionMcpError::NoResponse(
                EndReason::StdoutClosed,
            )))
            .and_then(|text| {
                InspectionMessage::parse(text.as_bytes())
                    .map_err(|e| JobFailure::Mcp(InspectionMcpError::Transport(e)))
            });
        let outcome = match &message {
            Ok(message) => decode(Ok(message)),
            Err(error) => decode(Err(error.clone())),
        };
        JobResponse {
            request,
            outcome,
            response: message.ok(),
            contracts: feature.contracts(),
        }
    })
}
impl Backend for Peer {
    fn connect(
        &mut self,
        _: Option<PathBuf>,
        workspace: PathBuf,
    ) -> BoxFuture<'_, Result<Connected, Unavailable>> {
        let (events, stream) = mpsc::unbounded();
        let (end, ended) = oneshot::channel();
        let mut state = self.state();
        state.workspace = workspace;
        state.events = Some(events);
        state.termination = Some(end);
        Box::pin(async move {
            Ok(Connected {
                events: Box::pin(stream),
                termination: Box::pin(
                    async move { ended.await.unwrap_or(EndReason::StdoutClosed) },
                ),
            })
        })
    }
    fn prepare(&mut self) -> BoxFuture<'_, Result<(), Unavailable>> {
        Box::pin(async { Ok(()) })
    }
    fn close(&mut self) -> BoxFuture<'_, Result<(), TransportError>> {
        self.release();
        let mut state = self.state();
        state.events = None;
        if let Some(end) = state.termination.take() {
            let _ = end.send(EndReason::StdoutClosed);
        }
        Box::pin(async { Ok(()) })
    }
    fn end_reason(&self) -> Option<EndReason> {
        None
    }
    fn feature(&self, _: Feature) -> Result<(), Unavailable> {
        Ok(())
    }
    fn start(
        &mut self,
        input: MockRun,
    ) -> Result<JobPending<StartRecord, StartOutcome>, Unavailable> {
        let text = match self.state().scene {
            Scene::Busy => Some(BUSY),
            Scene::LostStart => None,
            _ => Some(START),
        };
        let request = StartRecord {
            call: self.call(Feature::Start),
            sent_script: input
                .script
                .to_str()
                .ok_or_else(|| self.unavailable())?
                .into(),
            input,
        };
        Ok(response(request, Feature::Start, text, None, |m| match m {
            Ok(m) => StartOutcome::decode(m),
            Err(e) => StartOutcome::Unknown(e),
        }))
    }
    fn get(&mut self, id: JobId) -> Result<JobPending<JobRecord, GetJobOutcome>, Unavailable> {
        let (text, gate) = {
            let mut s = self.state();
            s.gets += 1;
            let text = if s.scene == Scene::NotFound {
                NOT_FOUND
            } else if (s.scene == Scene::Lifecycle && s.gets >= 3)
                || (s.scene == Scene::CancelAccepted && s.cancelled)
            {
                CANCELLED
            } else {
                RUNNING
            };
            let gate = if s.scene == Scene::QueryHold && s.gets == 2 {
                let (send, receive) = oneshot::channel();
                s.release = Some(send);
                Some(receive)
            } else {
                None
            };
            (text, gate)
        };
        Ok(response(
            self.call(Feature::Get),
            Feature::Get,
            Some(text),
            gate,
            move |m| match m {
                Ok(m) => GetJobOutcome::decode(m, &id),
                Err(e) => GetJobOutcome::Failed(e),
            },
        ))
    }
    fn cancel(&mut self, _: JobId) -> Result<JobPending<JobRecord, CancelOutcome>, Unavailable> {
        let text = {
            let mut s = self.state();
            s.cancelled = true;
            (s.scene != Scene::LostCancel).then_some(ACCEPTED)
        };
        Ok(response(
            self.call(Feature::Cancel),
            Feature::Cancel,
            text,
            None,
            |m| match m {
                Ok(m) => CancelOutcome::decode(m),
                Err(e) => CancelOutcome::Unknown(e),
            },
        ))
    }
    fn summary(
        &mut self,
        job: &JobSnapshot,
    ) -> Result<JobPending<SummaryRecord, SummaryOutcome>, Unavailable> {
        let request = SummaryRecord {
            call: self.call(Feature::Summary),
            observed_job: job.clone(),
        };
        let job = job.clone();
        Ok(response(
            request,
            Feature::Summary,
            Some(SUMMARY),
            None,
            move |m| match m {
                Ok(m) => SummaryOutcome::decode(m, &job),
                Err(e) => SummaryOutcome::Failed(e),
            },
        ))
    }
    fn inspect_availability(&self, _: &Path) -> Result<(), Unavailable> {
        Err(self.unavailable())
    }
    fn inspect(&mut self, _: PathBuf) -> Result<InspectPending, Unavailable> {
        Err(self.unavailable())
    }
    fn debug_availability(&self, c: &Capabilities) -> DebugAvailability {
        DebugAvailability::assess(
            c,
            &ToolList {
                tools: vec![],
                pages: vec![],
            },
        )
    }
    fn start_debug(
        &mut self,
        _: &Capabilities,
        _: MockRun,
        _: DebugOptions,
    ) -> Result<JobPending<DebugStartRecord, StartOutcome>, DebugUnavailable> {
        Err(self.debug_unavailable())
    }
    fn debug_control(
        &mut self,
        _: &Capabilities,
        _: JobId,
        _: DebugControl,
    ) -> Result<JobPending<DebugRecord, DebugControlOutcome>, DebugUnavailable> {
        Err(self.debug_unavailable())
    }
    fn debug_events(
        &mut self,
        _: &Capabilities,
        _: JobId,
        _: DebugEventsRequest,
    ) -> Result<JobPending<DebugRecord, DebugEventsOutcome>, DebugUnavailable> {
        Err(self.debug_unavailable())
    }
}

pub struct NoKnowledge;
impl KnowledgeBackend for NoKnowledge {
    fn query(&self, _: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        // Explicit fake failure; this specimen does not need catalog contents.
        Box::pin(
            async move { query.decode(b"FAKE knowledge unavailable".to_vec(), vec![], Some(1)) },
        )
    }
}

pub fn prepare(scene: Scene) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let parent = exe.parent().ok_or("견본 실행 파일의 부모 폴더 없음")?;
    let mut serial = 0u64;
    let root = loop {
        let path = parent.join(format!("fake-run-{}-{serial}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => serial += 1,
            Err(e) => return Err(e.to_string()),
        }
    };
    std::fs::create_dir(root.join("project")).map_err(|e| e.to_string())?;
    std::fs::write(root.join("FAKE.exe"), b"FAKE NONEXECUTABLE").map_err(|e| e.to_string())?;
    for name in ["FAKE.csv", "FAKE.hbtc"] {
        std::fs::write(
            root.join("project").join(name),
            if scene.result_file().is_some() {
                RESULT_SOURCE
            } else {
                hbs_project::fixtures::PLAIN_TC
            },
        )
        .map_err(|e| e.to_string())?;
    }
    std::fs::create_dir(root.join("results")).map_err(|e| e.to_string())?;
    for (name, bytes) in [
        ("FAKE 한글 mixed.csv", RESULT_MIXED),
        ("FAKE-unbound.csv", RESULT_UNBOUND),
        ("FAKE-open.csv", RESULT_OPEN),
    ] {
        std::fs::write(root.join("results").join(name), bytes).map_err(|e| e.to_string())?;
    }
    let mut large = RESULT_HEADER.to_vec();
    for _ in 0..10_000 {
        large.extend_from_slice(b"2,1,Other,,,FAKE,,FAKE_OK,FAKE_REASON\n");
    }
    std::fs::write(root.join("results/FAKE-large.csv"), large).map_err(|e| e.to_string())?;
    Ok(root)
}

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../hbs_project/fixtures/run_control.rs"]
mod fixture;

#[test]
fn handwritten_payloads_match_the_shared_contract_fixture() {
    assert_eq!(
        [
            START, BUSY, RUNNING, CANCELLED, ACCEPTED, SUMMARY, NOT_FOUND
        ],
        [
            fixture::START,
            fixture::BUSY,
            fixture::RUNNING,
            fixture::CANCELLED,
            fixture::ACCEPTED,
            fixture::SUMMARY,
            fixture::NOT_FOUND
        ]
    );
    assert_eq!(Scene::ALL.len(), 20);
    for scene in Scene::ALL {
        assert!(!scene.name().is_empty());
    }
}

pub const RESULT_SOURCE: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n1,1,Fake,,,first\n1,1,Fake,,,second\n2,1,Other,,,third\n";
pub const RESULT_HEADER: &[u8] =
    b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n";
pub const RESULT_MIXED: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n\n# FAKE comment\n   \n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n2,1,Other,,,fake,\"FAKE quoted\",FAKE_OK,FAKE_REASON\n2,1,Unknown,,,fake,,Fail,FAKE_REASON\n9,9,Other,,,fake,,Fail,FAKE_REASON\nbroken,line\n1,1,\"Fake\"tail,,,fake,,Fail,FAKE_REASON\n";
pub const RESULT_UNBOUND: &[u8] = b"FAKE,header\n1,1,Fake,,,fake,Executed=No,Fail,FAKE_REASON\n";
pub const RESULT_OPEN: &[u8] = b"TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode\n1,1,Fake,,,fake,\"FAKE open\n";
