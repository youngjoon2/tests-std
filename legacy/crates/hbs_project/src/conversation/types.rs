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
            Self::Knowledge { state, failure } => {
                let state = match state {
                    KnowledgeState::Absent => "조회 전".into(),
                    KnowledgeState::Querying => "조회 중".into(),
                    KnowledgeState::Loaded => "불러온 스냅샷 없음".into(),
                    KnowledgeState::Failed => "조회 실패".into(),
                    KnowledgeState::Unavailable { path, reason } => match path {
                        Some(path) => format!("사용 불가: {reason} · {}", path.display()),
                        None => format!("사용 불가: {reason}"),
                    },
                };
                write!(f, "사용 불가(명령 지식 없음: {state}")?;
                if let Some(failure) = failure { write!(f, " · {}", failure.description)?; }
                f.write_str(")")
            }
            Self::AlreadyOpen => f.write_str("이미 열린 대화입니다. 닫은 뒤 새 대화를 여세요"),
            Self::ConfirmationRequired => f.write_str("에이전트를 띄우기 전에 MCP 상속 안내를 확인하세요"),
            Self::SupplyMismatch => f.write_str("명령 지식 공급자가 현재 작업공간과 다릅니다"),
            Self::ProjectNotOpen => f.write_str("열린 프로젝트가 없습니다"),
            Self::ProjectChanged => f.write_str("대화를 연 뒤 프로젝트가 바뀌었습니다"),
            Self::AttachmentLimit => write!(f, "첨부는 {ATTACHMENT_LIMIT}개까지 가능합니다"),
            Self::DuplicateDocument => f.write_str("같은 문서를 두 번 붙일 수 없습니다"),
            Self::ForeignAttachment => f.write_str("다른 대화에서 만든 첨부입니다. 다시 붙이세요"),
            Self::IdentifierExhausted => f.write_str("대화 식별 번호를 더 만들 수 없습니다"),
            Self::NotOpen => f.write_str("대화가 열려 있지 않습니다"),
            Self::ConversationUnavailable => f.write_str("사용 불가(대화 연결을 다시 쓸 수 없음)"),
            Self::QueueFull => f.write_str("대기 글이 이미 있습니다. 편집하거나 삭제하세요"),
            Self::QueueEmpty => f.write_str("대기 글이 없습니다"),
            Self::TurnNotRunning => f.write_str("진행 중인 턴이 없습니다"),
            Self::AlreadyCancelling => f.write_str("이미 취소를 요청한 턴입니다"),
            Self::PermissionNotPending => f.write_str("현재 확인을 기다리는 권한 요청이 아닙니다"),
            Self::ProposalNotFound => f.write_str("변경 제안을 찾을 수 없습니다"),
            Self::Closed => f.write_str("대화 서비스가 닫혔습니다"),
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

impl TurnFailure {
    /// UI wording; the original error and its Display remain unchanged.
    pub fn description(&self) -> String {
        match self {
            Self::Context(error) => match error.as_ref() {
                agent::ContextTurnError::Prompt(error) => prompt_error_description(error),
                agent::ContextTurnError::Start(error) => turn_start_description(error).into(),
            },
            Self::Start(error) => turn_start_description(error).into(),
        }
    }
}
pub fn turn_start_description(error: &agent::TurnStartError) -> &'static str {
    match error {
        agent::TurnStartError::TurnInProgress => "이미 진행 중인 턴이 있습니다",
        agent::TurnStartError::NoPendingTurn => "결과를 기다리는 턴이 없습니다",
        agent::TurnStartError::ConversationUnavailable => "사용 불가(대화 연결을 다시 쓸 수 없음)",
    }
}
pub fn scope_item_description(item: &ScopeItem) -> String {
    match item {
        ScopeItem::TestCase(tc) => format!("TC {tc}"),
        ScopeItem::Slot(slot) => format!("TC {} / Sequence {}", slot.tc, slot.sequence),
    }
}
pub fn prompt_error_description(error: &PromptError) -> String {
    match error {
        PromptError::DuplicateAttachment(id) => format!("첨부 {}가 중복되었습니다", id.0),
        PromptError::InvalidAttachmentName { id, name } => {
            format!("첨부 {}의 파일 이름을 사용할 수 없습니다: {name}", id.0)
        }
        PromptError::UnknownAttachment(id) => format!("첨부 {}를 찾을 수 없습니다", id.0),
        PromptError::DuplicateScope(id) => format!("첨부 {}의 범위 지정이 중복되었습니다", id.0),
        PromptError::MissingScope(id) => format!("첨부 {}의 범위가 제공되지 않았습니다", id.0),
        PromptError::EmptySelection(id) => format!("첨부 {}의 선택 범위가 비어 있습니다", id.0),
        PromptError::UnknownTestCase { id, tc } => format!("첨부 {}에 TC {tc}가 없습니다", id.0),
        PromptError::UnknownSlot { id, slot } => format!(
            "첨부 {}에 TC {} / Sequence {} 슬롯이 없습니다",
            id.0, slot.tc, slot.sequence
        ),
        PromptError::DuplicateItem { id, item } => format!(
            "첨부 {}에 같은 범위가 두 번 있습니다: {}",
            id.0,
            scope_item_description(item)
        ),
        PromptError::OverlappingItems { id, slot } => format!(
            "첨부 {}의 TC {}와 그 안의 Sequence {} 슬롯 범위가 겹칩니다",
            id.0, slot.tc, slot.sequence
        ),
        PromptError::MissingRow { id, .. } => {
            format!("첨부 {}의 문서 색인에 해당하는 행을 찾을 수 없습니다", id.0)
        }
        PromptError::ContextTooLarge { size, limit } => {
            format!("대화 문맥이 너무 큽니다: {size}바이트, 한도 {limit}바이트")
        }
        PromptError::Encoding(reason) => format!("대화 문맥 인코딩 실패: {reason}"),
    }
}
fn workspace_kind_description(kind: &WorkspaceErrorKind) -> String {
    match kind {
        WorkspaceErrorKind::InvalidRoot => "작업공간의 루트 경로가 올바르지 않습니다".into(),
        WorkspaceErrorKind::InvalidName => "파일 이름을 사용할 수 없습니다".into(),
        WorkspaceErrorKind::DuplicateName => "파일 이름이 중복되었습니다".into(),
        WorkspaceErrorKind::DuplicateDocument(id) => format!("첨부 {}가 중복되었습니다", id.0),
        WorkspaceErrorKind::NotEmpty => "작업공간이 비어 있지 않습니다".into(),
        WorkspaceErrorKind::Link => "링크 또는 재분석 지점은 사용할 수 없습니다".into(),
        WorkspaceErrorKind::NotDirectory => "폴더가 아닙니다".into(),
        WorkspaceErrorKind::NotFile => "일반 파일이 아닙니다".into(),
        WorkspaceErrorKind::NotOwned => "Studio가 소유한 작업공간임을 확인할 수 없습니다".into(),
        WorkspaceErrorKind::CleanupIncomplete => "작업공간 제거를 확인하지 못했습니다".into(),
        WorkspaceErrorKind::Io(error) => match error.raw_os_error {
            Some(code) => format!("파일 작업 실패: {} · OS 오류 {code}", error.message),
            None => format!("파일 작업 실패: {}", error.message),
        },
    }
}
pub fn workspace_error_description(error: &WorkspaceError) -> String {
    format!(
        "{} · {}",
        error.path.display(),
        workspace_kind_description(&error.kind)
    )
}
pub fn resync_error_description(error: &ResyncError) -> String {
    let reason = match &error.kind {
        ResyncErrorKind::Directory => "첨부 경로에 폴더가 있습니다".into(),
        ResyncErrorKind::Occupied => "첨부 경로를 다른 항목이 차지하고 있습니다".into(),
        ResyncErrorKind::Changed => "확인하는 동안 첨부 경로가 바뀌었습니다".into(),
        ResyncErrorKind::Other => "첨부 경로의 항목을 사용할 수 없습니다".into(),
        ResyncErrorKind::Workspace(kind) => workspace_kind_description(kind),
    };
    format!("{} · {reason}", error.path.display())
}
fn rpc_error_description(error: &rpc::Error) -> String {
    use rpc::ErrorKind as K;
    let kind = match error.kind {
        K::RelativeExecutable => "실행 파일에 절대 경로가 필요합니다",
        K::ScriptShim => "배치 실행 파일은 사용할 수 없습니다",
        K::NotExecutable => "실행 파일이 아닙니다",
        K::MissingExecutable => "실행 파일이 없습니다",
        K::InvalidWorkingDirectory => "작업 폴더가 올바르지 않습니다",
        K::InvalidEnvironment => "실행 환경 값이 올바르지 않습니다",
        K::UnsupportedTreeTermination => "프로세스 트리 회수를 지원하지 않습니다",
        K::Spawn => "프로세스를 시작하지 못했습니다",
        K::OperatingSystem => "운영체제 작업 실패",
        K::Worker => "백그라운드 작업 실패",
        K::Read => "읽기 실패",
        K::Write => "쓰기 실패",
        K::CaptureLimit => "출력 수집 한도 초과",
        K::LineLimit => "메시지 길이 한도 초과",
        K::UnterminatedLine => "메시지 줄이 끝나지 않았습니다",
        K::InvalidUtf8 => "UTF-8 형식 오류",
        K::InvalidJson => "JSON 형식 오류",
        K::DuplicateKey => "메시지에 중복 키가 있습니다",
        K::BatchUnsupported => "묶음 메시지를 지원하지 않습니다",
        K::InvalidVersion => "통신 규약 판이 올바르지 않습니다",
        K::InvalidMessage => "메시지 형태 오류",
        K::InvalidResponse => "응답 형태 오류",
        K::UnknownId => "알 수 없는 요청 번호입니다",
        K::DuplicateResponse => "중복 응답입니다",
        K::QueueFull => "전송 대기열이 가득 찼습니다",
        K::PendingLimit => "응답 대기 요청 한도 초과",
        K::IdExhausted => "요청 번호를 더 만들 수 없습니다",
        K::Closed => "전송 연결이 닫혔습니다",
        K::ForceForbidden => "강제 종료가 허용되지 않습니다",
    };
    let mut text = format!("{kind} · {} · {}", error.operation, error.detail);
    if let Some(path) = &error.path {
        text.push_str(&format!(" · {}", path.display()));
    }
    text
}
fn invalid_description(problem: &acp::Invalid) -> String {
    let kind = match &problem.kind {
        acp::InvalidKind::MissingField => "필수 필드 없음".into(),
        acp::InvalidKind::WrongType => "필드 타입 오류".into(),
        acp::InvalidKind::InvalidValue => "필드 값 오류".into(),
        acp::InvalidKind::DuplicateKey { key } => format!("겹친 키: {key}"),
    };
    format!("{} · {kind}", problem.field)
}
pub fn acp_error_description(error: &acp::Error) -> String {
    use acp::ErrorKind as K;
    let mut text = match &error.kind {
        K::Transport(cause) => format!("전송 오류: {}", rpc_error_description(cause)),
        K::NoResponse(reason) => format!(
            "응답 없이 연결 종료: {}",
            match reason.as_ref() {
                rpc::EndReason::StdoutClosed => "출력 통로 닫힘".into(),
                rpc::EndReason::OwnerDropped => "연결 소유자 해제".into(),
                rpc::EndReason::Fault(cause) => rpc_error_description(cause),
            }
        ),
        K::Rejected {
            operation,
            authentication_required,
        } => format!(
            "{} 요청을 에이전트가 거절했습니다{}",
            match operation {
                acp::Operation::Initialize => "초기화",
                acp::Operation::NewSession => "세션 열기",
                acp::Operation::Prompt => "턴",
            },
            if *authentication_required {
                " · 사용 불가(벤더 CLI에서 로그인 필요)"
            } else {
                ""
            }
        ),
        K::VersionMismatch { received } => {
            format!("ACP 판이 맞지 않습니다 · 받은 값: {}", received.get())
        }
        K::Invalid(problem) => format!("응답 형태 오류: {}", invalid_description(problem)),
        K::InvalidPrompt { index, problem } => format!(
            "프롬프트 항목 {index} 오류: {}",
            invalid_description(problem)
        ),
        K::WorkspaceNotUnicode => "작업공간 경로를 유니코드로 표현할 수 없습니다".into(),
        K::LaunchNotConfirmed => "에이전트를 띄우기 전 확인이 필요합니다".into(),
        K::InvalidSessionOptions(problem) => {
            format!("세션 옵션 오류: {}", invalid_description(problem))
        }
        K::WrongPhase => "현재 대화 단계에서는 요청할 수 없습니다".into(),
        K::TurnInProgress => "이미 진행 중인 턴이 있습니다".into(),
        K::AlreadyCancelled => "이미 취소를 요청한 턴입니다".into(),
        K::PermissionNotPending => "현재 확인을 기다리는 권한 요청이 아닙니다".into(),
        K::OptionNotSelectable => "선택할 수 없는 권한 항목입니다".into(),
    };
    if let Some(message) = &error.message {
        text.push_str(&format!("\n에이전트 응답 원문: {}", message.raw()));
    }
    if let Some(cleanup) = &error.cleanup {
        text.push_str(&match cleanup {
            Ok(_) => "\n프로세스 회수 완료".into(),
            Err(cause) => format!("\n프로세스 회수 실패: {}", rpc_error_description(cause)),
        });
    }
    text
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
