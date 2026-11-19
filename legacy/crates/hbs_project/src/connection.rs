//! Workspace connection orchestration. Construction opens storage, never a session.
//! Session truth remains RunService::connection; explicit actions use its sole queue.
use crate::{
    knowledge::KnowledgeSupply,
    run::{ConnectionSnapshot, ConnectionState, DisconnectReason, RunError, StoreError},
    run_service::{RunService, RunServiceError},
    service::ServiceError,
    settings::{
        ItemState, PathState, SettingKey, SettingsLocations, SettingsProblem, SettingsService,
    },
    workspace::{ProjectGeneration, Workspace},
};
use gpui::{Context, Entity, Subscription, Task};
use std::{path::PathBuf, sync::Arc};

/// Called once per opening, on the foreground; only allocate a memory peer here.
/// Storage and all backend operations run on the background executor.
pub type BackendFactory = Arc<dyn Fn() -> Box<dyn crate::run::backend::Backend> + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionAction {
    Connect,
    Disconnect,
}

#[derive(Clone, Debug)]
pub enum ConnectionUnavailable {
    NoProject,
    Opening,
    Location(SettingsProblem),
    Storage(Arc<StoreError>),
    SettingChecking,
    SettingUnavailable {
        path: Option<PathBuf>,
        reason: String,
        item: Box<ItemState>,
    },
    MissingSetting,
    InProgress(ConnectionAction),
    OpenFailed(ServiceError),
    Operation(Arc<ConnectionFailure>),
}

#[derive(Clone, Debug)]
pub enum ConnectionFailureCause {
    Run(RunError),
    Service(RunServiceError),
}

#[derive(Clone, Debug)]
pub struct ConnectionFailure {
    pub action: ConnectionAction,
    pub cause: ConnectionFailureCause,
    /// Original error's Display, prepared off the foreground, with no rewriting.
    pub description: String,
}

#[derive(Clone, Debug)]
pub enum ConnectionStatus {
    NotConnected,
    Unavailable(ConnectionUnavailable),
    Connecting,
    Connected,
    Disconnecting,
    Disconnected(DisconnectReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurrogateStatus {
    Unchecked,
    /// Matching capabilities did not declare a surrogate. Not real-runner proof.
    NotDeclared,
    Declared(String),
}

#[derive(Clone, Debug)]
pub struct ConnectionViewSnapshot {
    pub status: ConnectionStatus,
    /// Connect rejection, independently of an existing session's connected state.
    pub connect_unavailable: Option<ConnectionUnavailable>,
    /// Executable selected for this session/explicit connection attempt.
    pub executable: Option<PathBuf>,
    pub workspace: Option<PathBuf>,
    pub state_directory: Option<PathBuf>,
    pub surrogate: SurrogateStatus,
    pub integration_notice: &'static str,
    pub contracts: &'static [hbs_hilbench::Contract],
    pub applies_on_reconnect: bool,
    /// Unmodified service connection, recent events and discarded-event count.
    pub connection: Option<ConnectionSnapshot>,
    pub failure: Option<Arc<ConnectionFailure>>,
}

/// Text prepared when the snapshot changes, outside the render path. Original
/// errors/events remain in the snapshot; these labels do not infer job outcomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionText {
    pub status: String,
    pub connect_unavailable: Option<String>,
    pub surrogate: Option<String>,
    pub details: Vec<String>,
}

impl ConnectionViewSnapshot {
    pub fn text(&self) -> ConnectionText {
        let mut details = vec![
            format!("실행 파일: {}", optional_path(self.executable.as_deref())),
            format!("작업 폴더: {}", optional_path(self.workspace.as_deref())),
            format!(
                "상태 폴더: {}",
                optional_path(self.state_directory.as_deref())
            ),
        ];
        let connect_unavailable = self.connect_unavailable.as_ref().map(ToString::to_string);
        if let Some(reason) = &connect_unavailable {
            details.push(format!("연결 사용 불가: {reason}"));
        }
        if let Some(failure) = &self.failure {
            details.push(format!(
                "{} 실패 원문: {}",
                action_text(failure.action),
                failure.description
            ));
        }
        if let Some(connection) = &self.connection {
            details.extend(connection_details(connection));
        } else {
            details.push("연결 관찰 제공 안 됨".into());
        }
        details.push(contract_text(self.contracts));
        ConnectionText {
            status: self.status.to_string(),
            connect_unavailable,
            surrogate: match &self.surrogate {
                SurrogateStatus::Unchecked => Some("대역 여부 확인 안 됨".into()),
                SurrogateStatus::NotDeclared => None,
                SurrogateStatus::Declared(scenario) => Some(format!("대역 {scenario}")),
            },
            details,
        }
    }
}

impl std::fmt::Display for ConnectionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConnected => f.write_str("연결 안 됨"),
            Self::Unavailable(reason) => write!(f, "사용 불가({reason})"),
            Self::Connecting => f.write_str("연결 중"),
            Self::Connected => f.write_str("연결됨"),
            Self::Disconnecting => f.write_str("끊는 중"),
            Self::Disconnected(reason) => write!(f, "끊김({})", disconnect_text(reason)),
        }
    }
}

impl std::fmt::Display for ConnectionUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoProject => f.write_str("프로젝트 없음"),
            Self::Opening => f.write_str("실행 기록을 여는 중"),
            Self::Location(error) => write!(f, "상태 폴더 위치를 얻지 못함: {error}"),
            Self::Storage(error) => f.write_str(&store_text(error)),
            Self::SettingChecking => f.write_str("hilbench 실행 파일 설정 확인 중"),
            Self::SettingUnavailable { path, reason, .. } => write!(
                f,
                "hilbench 실행 파일 설정 사용 불가: {reason} · 경로: {}",
                optional_path(path.as_deref())
            ),
            Self::MissingSetting => f.write_str("hilbench 실행 파일 설정 제공 안 됨"),
            Self::InProgress(action) => match action {
                ConnectionAction::Connect => f.write_str("연결 중"),
                ConnectionAction::Disconnect => f.write_str("끊는 중"),
            },
            Self::OpenFailed(error) => {
                write!(f, "실행 서비스 열기 실패: {}", service_error_text(error))
            }
            Self::Operation(error) => write!(f, "{} 실패", action_text(error.action)),
        }
    }
}

fn action_text(action: ConnectionAction) -> &'static str {
    match action {
        ConnectionAction::Connect => "연결",
        ConnectionAction::Disconnect => "끊기",
    }
}

pub(crate) fn optional_path(path: Option<&std::path::Path>) -> String {
    path.map_or_else(|| "제공 안 됨".into(), |path| path.display().to_string())
}

pub(crate) fn store_text(error: &StoreError) -> String {
    format!(
        "상태 저장소 오류: {} · 경로: {}",
        error.reason,
        optional_path(error.path.as_deref())
    )
}

fn service_error_text(error: &ServiceError) -> String {
    match error {
        ServiceError::Closed => "서비스 닫힘".into(),
        ServiceError::RunOpening => "실행 서비스를 여는 중".into(),
        ServiceError::File(error) => file_error_text(error),
        ServiceError::SaveInProgress => "저장 중".into(),
        ServiceError::Stale { .. } => "요청의 기준 문서가 낡음".into(),
        ServiceError::Edit(_) => "문서 편집 거절".into(),
        ServiceError::Proposal(_) => "변경 제안 반영 거절".into(),
    }
}

pub(crate) fn file_error_text(error: &crate::FileError) -> String {
    use crate::{EntryKind, FileErrorKind};
    let reason = match &error.kind {
        FileErrorKind::Io { code, message } => match code {
            Some(code) => format!("파일 IO 오류: {message} · OS 코드 {code}"),
            None => format!("파일 IO 오류: {message} · OS 코드 제공 안 됨"),
        },
        FileErrorKind::InvalidPath => "올바르지 않은 파일 경로".into(),
        FileErrorKind::Missing => "파일 없음".into(),
        FileErrorKind::NotFile(kind) => format!(
            "일반 파일이 아님: {}",
            match kind {
                EntryKind::File => "파일".into(),
                EntryKind::Directory => "폴더".into(),
                EntryKind::SymbolicLink => "심볼릭 링크".into(),
                EntryKind::Junction => "정션".into(),
                EntryKind::ReparsePoint(tag) => format!("재분석 지점(태그 {tag})"),
                EntryKind::Other => "기타 항목".into(),
            }
        ),
        FileErrorKind::InvalidUtf8(error) => format!("파일 UTF-8 오류: {error}"),
        FileErrorKind::TooLarge { size, limit } => {
            format!("파일 크기 한도 초과: {size}바이트 · 한도 {limit}바이트")
        }
        FileErrorKind::LinkNotWritable => "링크를 통한 파일 쓰기 지원 안 됨".into(),
        FileErrorKind::ReadOnly => "읽기 전용 파일".into(),
        FileErrorKind::MultipleHardLinks(count) => format!("하드 링크가 여러 개임: {count}개"),
        FileErrorKind::NameOccupied => "파일 이름이 이미 사용 중".into(),
        FileErrorKind::TemporaryChanged => "임시 파일이 바뀜".into(),
        FileErrorKind::VerificationMismatch => "기록 뒤 확인한 파일이 예상과 다름".into(),
        FileErrorKind::UnsupportedPlatform => "이 플랫폼에서 파일 처리 지원 안 됨".into(),
    };
    format!(
        "파일 처리 실패: {} · {} · {reason}",
        error.operation,
        error.path.display()
    )
}

pub(crate) fn transport_error_text(error: &hbs_rpc::Error) -> String {
    format!(
        "{}: {} · 경로: {}",
        error.operation,
        error.detail,
        optional_path(error.path.as_deref())
    )
}

pub(crate) fn end_text(reason: &hbs_rpc::EndReason) -> String {
    match reason {
        hbs_rpc::EndReason::StdoutClosed => "표준 출력 닫힘".into(),
        hbs_rpc::EndReason::OwnerDropped => "연결 소유자 해제".into(),
        hbs_rpc::EndReason::Fault(error) => format!("전송 오류: {}", transport_error_text(error)),
    }
}

fn disconnect_text(reason: &DisconnectReason) -> String {
    match reason {
        DisconnectReason::Transport(reason) => format!("전송 끝: {}", end_text(reason)),
        DisconnectReason::StreamEnded { last_fault: None } => "사건 스트림 끝".into(),
        DisconnectReason::StreamEnded {
            last_fault: Some(error),
        } => format!(
            "사건 스트림 끝 · 마지막 전송 오류: {}",
            transport_error_text(error)
        ),
        DisconnectReason::DriverDropped => "사건 구동기 해제".into(),
    }
}

pub(crate) fn connection_state_text(state: &ConnectionState) -> String {
    match state {
        ConnectionState::Dormant => "연결 안 됨".into(),
        ConnectionState::Connected => "연결됨".into(),
        ConnectionState::Disconnected(reason) => format!("끊김({})", disconnect_text(reason)),
    }
}

pub(crate) fn contract_text(contracts: &[hbs_hilbench::Contract]) -> String {
    if contracts.is_empty() {
        "근거 계약 ID 제공 안 됨".into()
    } else {
        format!(
            "근거 계약 ID: {}",
            contracts
                .iter()
                .map(|contract| contract.id)
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

pub(crate) fn connection_details(snapshot: &ConnectionSnapshot) -> Vec<String> {
    let mut lines = vec![format!(
        "연결 관찰: {}",
        connection_state_text(&snapshot.state)
    )];
    if snapshot.discarded_events != 0 {
        lines.push(format!(
            "최근 사건 기록에서 앞선 {}개 제외됨",
            snapshot.discarded_events
        ));
    }
    if snapshot.events.is_empty() {
        lines.push("최근 사건 없음".into());
    }
    lines.extend(snapshot.events.iter().map(|event| event_text(event)));
    lines
}

// Event previews are bounded, single-line projections. Exact messages and bytes
// stay in ConnectionSnapshot, including malformed UTF-8 and transport loss.
fn preview(text: &str) -> String {
    let mut chars = text.chars();
    let mut value: String = chars
        .by_ref()
        .take(256)
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    if chars.next().is_some() {
        value.push_str("… (앞부분 256자)");
    }
    value
}

fn event_text(event: &hbs_rpc::mcp::McpEvent) -> String {
    use hbs_rpc::{Event, mcp::McpEvent};
    match event {
        McpEvent::Transport(Event::Message(message)) => {
            format!("메시지 수신: {}", preview(message.raw()))
        }
        McpEvent::Transport(Event::Stderr(bytes)) => format!(
            "표준 오류 수신: {}",
            preview(&String::from_utf8_lossy(bytes))
        ),
        McpEvent::Transport(Event::StderrDropped(loss)) => format!(
            "표준 오류 유실: {}{}바이트",
            if loss.overflowed { "최소 " } else { "" },
            loss.bytes
        ),
        McpEvent::Transport(Event::Fault(error)) => {
            format!("전송 오류: {}", preview(&transport_error_text(error)))
        }
        McpEvent::Transport(Event::Ended(reason)) => {
            format!("전송 끝: {}", preview(&end_text(reason)))
        }
        McpEvent::ServerRequest { request, reply } => format!(
            "서버 요청: {} · 응답 {}",
            preview(request.raw()),
            match reply {
                Ok(()) => "로컬 쓰기 완료(서버 수신 여부 미확정)".into(),
                Err(error) => format!("쓰기 실패: {}", preview(&transport_error_text(error))),
            }
        ),
        McpEvent::RequestAfterClose(message) => {
            format!("닫힌 뒤 서버 요청: {}", preview(message.raw()))
        }
        McpEvent::InvalidServerMessage { message, field } => {
            format!("서버 메시지 형태 오류({field}): {}", preview(message.raw()))
        }
    }
}

/// Keep one alongside the matching Workspace, SettingsService and KnowledgeSupply.
/// Observe this entity; do not connect from rendering or a project-open callback.
pub struct ConnectionService {
    settings: Entity<SettingsService>,
    workspace: Entity<Workspace>,
    knowledge: Entity<KnowledgeSupply>,
    directory: Result<PathBuf, SettingsProblem>,
    backend: Option<BackendFactory>,
    generation: Option<ProjectGeneration>,
    run: Option<Entity<RunService>>,
    opening_error: Option<ServiceError>,
    pending: Option<ConnectionAction>,
    snapshot: ConnectionViewSnapshot,
    _observations: Vec<Subscription>,
    project_observation: Option<Subscription>,
    run_observation: Option<Subscription>,
    opening: Option<Task<()>>,
    operation: Option<Task<()>>,
}

impl ConnectionService {
    pub fn new(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        knowledge: Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(settings, workspace, knowledge, locations, None, cx)
    }

    /// Uses the real RunModel, store, event driver and queue with memory-only peers.
    pub fn with_backend(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        knowledge: Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        backend: BackendFactory,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(settings, workspace, knowledge, locations, Some(backend), cx)
    }

    fn build(
        settings: Entity<SettingsService>,
        workspace: Entity<Workspace>,
        knowledge: Entity<KnowledgeSupply>,
        locations: &SettingsLocations,
        backend: Option<BackendFactory>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observations = vec![
            cx.observe(&settings, |this, _, cx| this.reconcile(cx)),
            cx.observe(&workspace, |this, _, cx| this.reconcile(cx)),
            cx.observe(&knowledge, |this, _, cx| {
                this.reconcile(cx);
                this.forward_knowledge(cx);
                this.refresh(cx);
            }),
        ];
        let directory = locations
            .local_app_data
            .clone()
            .map(|p| p.join("hbstudio").join("run-state"));
        let mut this = Self {
            settings,
            workspace,
            knowledge,
            backend,
            snapshot: ConnectionViewSnapshot {
                status: ConnectionStatus::NotConnected,
                connect_unavailable: None,
                executable: None,
                workspace: None,
                state_directory: directory.as_ref().ok().cloned(),
                surrogate: SurrogateStatus::Unchecked,
                integration_notice: crate::run::INTEGRATION_NOTICE,
                contracts: crate::run::Feature::Summary.contracts(),
                applies_on_reconnect: false,
                connection: None,
                failure: None,
            },
            directory,
            generation: None,
            run: None,
            opening_error: None,
            pending: None,
            _observations: observations,
            project_observation: None,
            run_observation: None,
            opening: None,
            operation: None,
        };
        this.reconcile(cx);
        this
    }

    pub fn snapshot(&self) -> &ConnectionViewSnapshot {
        &self.snapshot
    }
    pub fn run(&self) -> Option<&Entity<RunService>> {
        self.run.as_ref()
    }

    /// Enqueue exactly once when all current preconditions hold. Completion/errors
    /// are observed in snapshot; rejection never enqueues a future retry.
    pub fn connect(&mut self, cx: &mut Context<Self>) -> Result<(), ConnectionUnavailable> {
        self.reconcile(cx);
        if let Some(reason) = &self.snapshot.connect_unavailable {
            return Err(reason.clone());
        }
        let Some(PathState::FilePresent { path, .. }) =
            self.settings.read(cx).snapshot().path(SettingKey::Hilbench)
        else {
            return Err(ConnectionUnavailable::MissingSetting);
        };
        let executable = path.clone();
        self.snapshot.executable = Some(executable.clone());
        self.snapshot.surrogate = SurrogateStatus::Unchecked;
        self.begin(ConnectionAction::Connect, Some(executable), cx)
    }

    /// Cooperative close. No timeout, remote cancel, kill, or retry.
    pub fn disconnect(&mut self, cx: &mut Context<Self>) -> Result<(), ConnectionUnavailable> {
        self.reconcile(cx);
        if let Some(action) = self.pending {
            return Err(ConnectionUnavailable::InProgress(action));
        }
        if self.snapshot.workspace.is_none() {
            return Err(ConnectionUnavailable::NoProject);
        }
        self.begin(ConnectionAction::Disconnect, None, cx)
    }

    fn begin(
        &mut self,
        action: ConnectionAction,
        executable: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Result<(), ConnectionUnavailable> {
        let Some(run) = &self.run else {
            return Err(ConnectionUnavailable::Opening);
        };
        let receipt = run.read(cx).execute(
            move |model| {
                Box::pin(async move {
                    let result = match action {
                        ConnectionAction::Connect => model.connect(executable).await,
                        ConnectionAction::Disconnect => model.close().await,
                    };
                    result.map_err(|error| {
                        Arc::new(ConnectionFailure {
                            action,
                            description: error.to_string(),
                            cause: ConnectionFailureCause::Run(error),
                        })
                    })
                })
            },
            cx,
        );
        self.pending = Some(action);
        self.snapshot.failure = None;
        let generation = self.generation.clone();
        self.operation = Some(cx.spawn(async move |entity, cx| {
            let result = receipt.await;
            let _ = entity.update(cx, |this, cx| {
                this.reconcile(cx);
                if this.generation != generation {
                    return;
                }
                this.pending = None;
                this.snapshot.failure = match result {
                    Ok(result) => result.err(),
                    Err(error) => Some(Arc::new(ConnectionFailure {
                        action,
                        description: error.to_string(),
                        cause: ConnectionFailureCause::Service(error),
                    })),
                };
                this.refresh(cx);
            });
        }));
        self.refresh(cx);
        Ok(())
    }

    fn reconcile(&mut self, cx: &mut Context<Self>) {
        let generation = self.workspace.read(cx).project_generation().clone();
        if self.generation.as_ref() != Some(&generation) {
            self.generation = Some(generation.clone());
            self.opening = None;
            self.operation = None;
            self.pending = None;
            self.run_observation = None;
            self.project_observation = None;
            self.run = None;
            self.opening_error = None;
            self.snapshot.executable = None;
            self.snapshot.failure = None;
            self.snapshot.surrogate = SurrogateStatus::Unchecked;
            let project = self.workspace.read(cx).project().cloned();
            self.snapshot.workspace = project.as_ref().map(|p| p.read(cx).root().to_owned());
            if let (Some(project), Ok(directory)) = (project, &self.directory) {
                self.project_observation =
                    Some(cx.observe(&project, |this, _, cx| this.reconcile(cx)));
                let directory = Some(directory.clone());
                let backend = if project.read(cx).run().is_none() {
                    self.backend.as_ref().map(|factory| factory())
                } else {
                    None
                };
                let receipt = project.update(cx, |p, cx| match backend {
                    Some(backend) => p.open_run_with_backend(directory, backend, cx),
                    None => p.open_run(directory, cx),
                });
                self.opening = Some(cx.spawn(async move |entity, cx| {
                    let result = receipt.await;
                    let _ = entity.update(cx, |this, cx| {
                        this.reconcile(cx);
                        if this.generation.as_ref() != Some(&generation) {
                            return;
                        }
                        if let Err(error) = result
                            && error != ServiceError::RunOpening
                        {
                            this.opening_error = Some(error);
                        }
                        this.refresh(cx);
                    });
                }));
            }
        }
        let current_run = self
            .workspace
            .read(cx)
            .project()
            .and_then(|p| p.read(cx).run().cloned());
        if self.run != current_run {
            self.run = current_run;
            self.run_observation = self
                .run
                .as_ref()
                .map(|run| cx.observe(run, |this, _, cx| this.reconcile(cx)));
            self.forward_knowledge(cx);
        }
        self.refresh(cx);
    }

    fn forward_knowledge(&self, cx: &mut Context<Self>) {
        let Some(run) = &self.run else {
            return;
        };
        let knowledge = self.knowledge.read(cx).snapshot().loaded.clone();
        let inspections = run.update(cx, |run, cx| run.inspections(cx));
        inspections.update(cx, |service, cx| {
            service.set_knowledge(knowledge.clone(), cx)
        });
        run.read(cx)
            .execute(
                move |model| {
                    Box::pin(async move {
                        model.set_debug_knowledge(knowledge);
                    })
                },
                cx,
            )
            .detach();
    }

    fn precondition(&self, cx: &Context<Self>) -> Option<ConnectionUnavailable> {
        if self.snapshot.workspace.is_none() {
            return Some(ConnectionUnavailable::NoProject);
        }
        if let Err(error) = &self.directory {
            return Some(ConnectionUnavailable::Location(error.clone()));
        }
        if let Some(error) = &self.opening_error {
            return Some(ConnectionUnavailable::OpenFailed(error.clone()));
        }
        let Some(run) = &self.run else {
            return Some(ConnectionUnavailable::Opening);
        };
        if let Some(action) = self.pending {
            return Some(ConnectionUnavailable::InProgress(action));
        }
        if let Some(error) = run.read(cx).storage_error() {
            return Some(ConnectionUnavailable::Storage(error.clone()));
        }
        let settings = self.settings.read(cx).snapshot();
        match settings.path(SettingKey::Hilbench) {
            Some(PathState::FilePresent { .. }) => None,
            Some(PathState::Checking) => Some(ConnectionUnavailable::SettingChecking),
            Some(PathState::Unavailable { path, reason }) => {
                Some(ConnectionUnavailable::SettingUnavailable {
                    path: path.clone(),
                    reason: reason.clone(),
                    item: Box::new(settings.item(SettingKey::Hilbench).clone()),
                })
            }
            None => Some(ConnectionUnavailable::MissingSetting),
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        // Restoring/reusing an existing Project must use its actual session path,
        // including sessions explicitly opened through the run-panel queue.
        if self.pending != Some(ConnectionAction::Connect) {
            let executable = self
                .run
                .as_ref()
                .and_then(|r| r.read(cx).snapshot().executable.clone());
            if executable != self.snapshot.executable {
                self.snapshot.executable = executable;
                self.snapshot.surrogate = SurrogateStatus::Unchecked;
            }
        }
        self.snapshot.connection = self.run.as_ref().map(|r| r.read(cx).connection().clone());
        self.snapshot.connect_unavailable = self.precondition(cx);
        let state = self.snapshot.connection.as_ref().map(|c| &c.state);
        self.snapshot.applies_on_reconnect = matches!(state, Some(ConnectionState::Connected))
            && self.snapshot.executable.is_some()
            && !matches!(self.settings.read(cx).snapshot().path(SettingKey::Hilbench),
                Some(PathState::FilePresent { path, .. }) if Some(path) == self.snapshot.executable.as_ref());
        if let Some(loaded) = &self.knowledge.read(cx).snapshot().loaded
            && Some(&loaded.source.executable) == self.snapshot.executable.as_ref()
        {
            self.snapshot.surrogate = match &loaded.surrogate {
                Some(scenario) => SurrogateStatus::Declared(scenario.clone()),
                None => SurrogateStatus::NotDeclared,
            };
        }
        self.snapshot.status = match (self.pending, state, &self.snapshot.failure) {
            (Some(ConnectionAction::Connect), _, _) => ConnectionStatus::Connecting,
            (Some(ConnectionAction::Disconnect), _, _) => ConnectionStatus::Disconnecting,
            (_, Some(ConnectionState::Disconnected(reason)), _) => {
                ConnectionStatus::Disconnected(reason.clone())
            }
            (_, _, Some(error)) => {
                ConnectionStatus::Unavailable(ConnectionUnavailable::Operation(error.clone()))
            }
            (_, Some(ConnectionState::Connected), _) => ConnectionStatus::Connected,
            _ => match &self.snapshot.connect_unavailable {
                Some(reason) => ConnectionStatus::Unavailable(reason.clone()),
                None => ConnectionStatus::NotConnected,
            },
        };
        cx.notify();
    }
}
