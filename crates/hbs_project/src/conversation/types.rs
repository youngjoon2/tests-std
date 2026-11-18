use super::*;
use hbs_agent::{acp, conversation as agent};
use std::{collections::VecDeque, ffi::OsString};

// ST-3: bounded in-memory evidence, not a persistent conversation archive.
pub const EVENT_LIMIT: usize = 128;
pub const TURN_LIMIT: usize = 8;
pub const ATTACHMENT_LIMIT: usize = 8;
pub const MCP_INHERITANCE: &str = "이 에이전트는 사용자 설정의 MCP 서버를 함께 띄울 수 있습니다. 그 서버의 도구는 Studio가 막지 못합니다";
pub const UNVERIFIED_ISOLATION: &str = "연동 미검증";
pub const FORMAT_UNDECIDED: &str = "AI가 쓰는 파일 형식 미정(F5, ux.md 10절)";

/// Resolved by the settings launch service, or supplied by a test backend.
#[derive(Clone, Debug)]
pub struct LaunchRequest {
    pub agent_name: String,
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub environment: Vec<(OsString, OsString)>,
    pub meta: Option<Box<hbs_rpc::RawValue>>,
    pub isolation_options: Vec<String>,
    pub knowledge_executable: PathBuf,
}
#[derive(Clone, Debug)]
pub struct LaunchNotice {
    pub agent_name: String,
    pub isolation_options: Vec<String>,
}
impl LaunchNotice {
    pub fn inheritance(&self) -> &'static str {
        MCP_INHERITANCE
    }
    pub fn isolation_verification(&self) -> &'static str {
        UNVERIFIED_ISOLATION
    }
}
impl LaunchRequest {
    pub fn notice(&self) -> LaunchNotice {
        LaunchNotice {
            agent_name: self.agent_name.clone(),
            isolation_options: self.isolation_options.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TurnId(pub u64);

#[derive(Clone, Debug)]
pub enum Rejection {
    AlreadyOpen,
    ConfirmationRequired,
    Knowledge {
        state: KnowledgeState,
        failure: Option<Arc<crate::knowledge::KnowledgeFailure>>,
    },
    SupplyMismatch,
    ProjectNotOpen,
    ProjectChanged,
    DocumentClosed,
    FormatUndecided,
    AttachmentLimit,
    DuplicateDocument,
    ForeignAttachment,
    IdentifierExhausted,
    NotOpen,
    ConversationUnavailable,
    QueueFull,
    QueueEmpty,
    TurnNotRunning,
    AlreadyCancelling,
    PermissionNotPending,
    OptionNotSelectable,
    ProposalNotFound,
    Closed,
}
impl std::fmt::Display for Rejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FormatUndecided => f.write_str(FORMAT_UNDECIDED),
            Self::DocumentClosed => f.write_str("반영 불가(문서가 닫힘)"),
            Self::OptionNotSelectable => f.write_str("항상·미지 선택지는 고를 수 없음: 에이전트가 기억한 결정을 Studio가 보거나 되돌릴 수 없음"),
            Self::Knowledge { state, failure } => write!(f, "사용 불가(명령 지식 없음: {state:?}, {failure:?})"),
            _ => write!(f, "대화 요청 거절: {self:?}"),
        }
    }
}
impl std::error::Error for Rejection {}

#[derive(Clone, Debug)]
pub struct LocationError {
    pub path: Option<PathBuf>,
    pub reason: String,
}
impl std::fmt::Display for LocationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "대화 자리 오류: {}", self.reason)?;
        if let Some(path) = &self.path {
            write!(f, " · {}", path.display())?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub enum Stage {
    Closed,
    Unavailable(Rejection),
    Opening,
    Open,
    Unusable,
    Closing,
    Ended,
    OpenFailed(Arc<OpenFailure>),
}
#[derive(Debug)]
pub enum OpenFailure {
    Location(LocationError),
    Agent(agent::OpenError),
}
impl std::fmt::Display for OpenFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Location(error) => error.fmt(f),
            Self::Agent(error) => write!(f, "{error}\n{}", close_summary(&error.cleanup)),
        }
    }
}
impl OpenFailure {
    /// Opening errors only. Ordinary prompt errors never become a login hint.
    pub fn login_requirement<'a>(
        &self,
        details: &'a hbs_agent::launch_line::LaunchDetails,
    ) -> Option<&'a hbs_agent::launch_line::LoginContext> {
        self.authentication_required().then_some(&details.login)
    }
    pub fn authentication_required(&self) -> bool {
        matches!(self, Self::Agent(agent::OpenError { cause: agent::OpenFailure::Acp(e), .. }) if authentication_required(e))
    }
}
pub fn authentication_required(error: &acp::Error) -> bool {
    matches!(
        error.kind,
        acp::ErrorKind::Rejected {
            authentication_required: true,
            ..
        }
    )
}

#[derive(Clone, Debug)]
pub struct AttachmentInfo {
    pub id: hbs_agent::AttachmentId,
    pub name: String,
    pub stamp: RevisionStamp,
    pub scope: hbs_agent::PromptScope,
}
/// Frozen at capture: chip, bytes and revision cannot be independently replaced.
#[derive(Clone)]
pub struct AttachedDocument {
    pub(super) owner: Arc<()>,
    pub(super) entity: gpui::WeakEntity<OpenDocument>,
    pub(super) project: gpui::WeakEntity<Project>,
    pub(super) document: Arc<hbs_doc::Document>,
    pub(super) info: AttachmentInfo,
}
impl AttachedDocument {
    pub fn info(&self) -> &AttachmentInfo {
        &self.info
    }
}
#[derive(Clone)]
pub struct Draft {
    pub message: String,
    pub attachments: Vec<AttachedDocument>,
}

#[derive(Clone, Debug)]
pub enum TurnFailure {
    Context(Arc<agent::ContextTurnError>),
    Start(agent::TurnStartError),
}
impl std::fmt::Display for TurnFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Context(error) => error.fmt(f),
            Self::Start(error) => error.fmt(f),
        }
    }
}

/// Human-readable evidence, without interpreting a missing cleanup as success.
/// CloseReport belongs to the IO module, so this is a function, not an impl.
pub fn close_summary(report: &agent::CloseReport) -> String {
    fn step<T, E: std::fmt::Display>(value: &agent::Step<T, E>) -> String {
        match value {
            agent::Step::NotNeeded => "필요 없음(삭제 증거 아님)".into(),
            agent::Step::Finished(Ok(_)) => "완료".into(),
            agent::Step::Finished(Err(error)) => format!("실패: {error}"),
            agent::Step::ProcessNotReaped => "프로세스 회수 미확인: 정리하지 않음".into(),
        }
    }
    let mut text = format!(
        "회수: {}\n준비 되돌리기: {}\n작업공간: {}\n스냅샷: {}",
        step(&report.process),
        step(&report.preparation),
        step(&report.workspace),
        step(&report.snapshot)
    );
    if !matches!(report.workspace, agent::Step::Finished(Ok(()))) {
        text.push_str(&format!(
            "\n작업공간 경로(제거 확인 안 됨): {}",
            report.workspace_path.display()
        ));
    }
    if !matches!(report.snapshot, agent::Step::Finished(Ok(()))) {
        text.push_str(&format!(
            "\n스냅샷 경로(제거 확인 안 됨): {}",
            report.snapshot_path.display()
        ));
    }
    text
}

impl CancelState {
    pub fn description(&self) -> String {
        match self {
            Self::NotRequested => "취소 요청 안 함".into(),
            Self::Sending => "취소 요청 전송 중".into(),
            Self::Written(Err(error)) => format!("취소 요청 실패: {error}"),
            Self::Written(Ok(value)) => match &value.notification {
                Ok(()) => "취소 요청됨".into(),
                Err(error) => format!("취소 요청 쓰기 실패: {error}"),
            },
        }
    }
}

fn permission_reply_summary(reply: &acp::PermissionReply) -> String {
    let outcome = match &reply.outcome {
        acp::PermissionOutcome::Selected(id) => format!("선택지 {id}"),
        acp::PermissionOutcome::Cancelled => "권한 요청 취소".into(),
    };
    match &reply.written {
        Ok(()) => format!("{outcome} · 응답 쓰기 완료"),
        Err(error) => format!("{outcome} · 응답 쓰기 실패: {error}"),
    }
}
impl DecisionReceipt {
    pub fn description(&self) -> String {
        match &self.result {
            Err(error) => format!("권한 결정 실패: {error}"),
            Ok(acp::DecisionResult::Replied(reply)) => permission_reply_summary(reply),
            Ok(acp::DecisionResult::NoRejectOption(cancel)) => format!(
                "reject_once 제공 안 됨: 턴 취소 요청 · {}",
                CancelState::Written(Ok(cancel.clone())).description()
            ),
        }
    }
}
/// Historical permission evidence; current selectability is pending_permissions.
pub fn permission_summary(value: &PermissionDisplay) -> String {
    if let Some(receipt) = &value.decision {
        return receipt.description();
    }
    if let Some(reply) = &value.cancellation {
        return permission_reply_summary(reply);
    }
    match &value.resolution {
        acp::Resolution::AwaitingDecision => "당시 사건: 확인 대기".into(),
        acp::Resolution::TurnCancelled(reply) => permission_reply_summary(reply),
        acp::Resolution::Rejected { reason, reply } => format!(
            "정책 거절({}) · {}",
            denial_description(reason),
            permission_reply_summary(reply)
        ),
        acp::Resolution::NoRejectOption {
            reason,
            cancellation,
        } => format!(
            "reject_once 제공 안 됨 · {} · {}",
            reason.as_ref().map_or("정책 사유 없음", denial_description),
            CancelState::Written(Ok(cancellation.clone())).description()
        ),
    }
}
fn denial_description(reason: &acp::Denial) -> &'static str {
    match reason {
        acp::Denial::Execute => "실행 요청",
        acp::Denial::OutsideWorkspace => "작업공간 밖",
        acp::Denial::PendingLimit => "대기 권한 한도",
    }
}
#[derive(Clone, Debug)]
pub struct CompletedTurn {
    pub id: TurnId,
    pub result: Result<Arc<agent::TurnReport>, TurnFailure>,
    pub controls: Option<ActiveTurn>,
    pub proposals: BTreeMap<AttachmentId, Arc<hbs_agent::Proposal>>,
}
impl CompletedTurn {
    /// A cancellation write alone, or response loss, is never "취소됨".
    pub fn cancellation_confirmed(&self) -> bool {
        self.result.as_ref().is_ok_and(|report| {
            report.cancelled
                && match &report.prompt {
                    Some(Ok(_)) => true,
                    Some(Err(error)) => error.message.is_some(),
                    None => false,
                }
        })
    }
}
#[derive(Clone, Debug)]
pub enum CancelState {
    NotRequested,
    Sending,
    Written(Result<acp::Cancellation, acp::Error>),
}
impl CancelState {
    pub fn requested(&self) -> bool {
        matches!(self, Self::Written(Ok(value)) if value.notification.is_ok())
    }
}
#[derive(Clone, Debug)]
pub struct DecisionReceipt {
    pub token: acp::PermissionToken,
    pub result: Result<acp::DecisionResult, acp::Error>,
}
#[derive(Clone, Debug)]
pub struct ActiveTurn {
    pub id: TurnId,
    pub cancellation: CancelState,
    pub pending_permissions: Vec<Arc<acp::Permission>>,
    pub decisions: Vec<Arc<DecisionReceipt>>,
    pub dropped_decisions: u64,
}
#[derive(Clone, Debug)]
pub struct RecordedEvent {
    pub turn: Option<TurnId>,
    pub event: Arc<acp::Event>,
}
#[derive(Clone, Debug)]
pub struct OpenedConversation {
    pub workspace: PathBuf,
    pub snapshot_path: PathBuf,
    pub initialization: acp::Initialization,
    pub session: acp::SessionInfo,
}
#[derive(Clone, Debug)]
pub struct ConversationSnapshot {
    pub stage: Stage,
    pub opened: Option<Arc<OpenedConversation>>,
    pub active: Option<ActiveTurn>,
    pub events: VecDeque<RecordedEvent>,
    pub dropped_events: u64,
    pub turns: VecDeque<CompletedTurn>,
    pub dropped_turns: u64,
    /// None is "제공 안 됨". Preserve the complete reported usage event.
    pub usage: Option<Arc<acp::Event>>,
    pub last_cancellation: Option<(TurnId, CancelState)>,
    pub close: Option<Arc<agent::CloseReport>>,
    /// Explicit close interrupted a turn; no prompt response or collection is invented.
    pub closed_turn: Option<ActiveTurn>,
    pub empty_root_cleanup: Option<Result<(), LocationError>>,
    pub display: ConversationDisplay,
}
impl Default for ConversationSnapshot {
    fn default() -> Self {
        Self {
            stage: Stage::Closed,
            opened: None,
            active: None,
            events: VecDeque::new(),
            dropped_events: 0,
            turns: VecDeque::new(),
            dropped_turns: 0,
            usage: None,
            last_cancellation: None,
            close: None,
            closed_turn: None,
            empty_root_cleanup: None,
            display: ConversationDisplay::default(),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ProposalAvailability {
    Current,
    Stale,
    DocumentClosed,
}
#[derive(Clone, Debug)]
pub enum ApplyResult {
    Applied(Result<Arc<crate::service::OperationReceipt>, crate::service::ServiceError>),
    Rejected(Rejection),
}
