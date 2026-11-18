//! Saved-file hilbench inspections, independent of Studio analysis and job waits.
mod service;
pub use service::{
    InspectionAvailability, InspectionBackend, InspectionDocument, InspectionPhase,
    InspectionService, InspectionState,
};

use crate::{
    authoring::AuthoringSnapshot,
    knowledge::LoadedKnowledge,
    revision::{DocumentId, RevisionBound, RevisionStamp},
    rowlink::{InspectionLinkRequest, InspectionLinks, link_inspection},
    run::{ConnectionSnapshot, RunAuthoringSource, RunError},
    service::DocumentSnapshot,
};
use gpui::{BackgroundExecutor, Task};
use hbs_doc::Document;
// Views and consumer fixtures use the model boundary without direct IO dependencies.
pub use hbs_hilbench::{
    BuildInspection, Contract, ContractStatus, ErrorKind as InspectionDecodeError,
    InspectDiagnostic, InspectLocation, InspectOutcome, InspectPathProblem, InspectPending,
    InspectRecord, InspectResponse, InspectTruncation, Inspection, InspectionScope, RawJson,
    ShapeProblem, SourceLocatorAvailability, SourceLocatorCapability, SourceLocatorPlace,
    SourceLocatorUnavailable, Unavailable, UnavailableReason,
};
pub use hbs_rpc::{
    EndReason as InspectionTransportEnd, Message as InspectionMessage,
    mcp::{McpError as InspectionMcpError, Operation as InspectionMcpOperation},
};
use std::{path::PathBuf, sync::Arc};

#[derive(Clone, Debug)]
pub enum InspectionTarget {
    Csv(DocumentSnapshot),
    Authoring(AuthoringSnapshot),
}

impl InspectionTarget {
    pub fn document_id(&self) -> &DocumentId {
        match self {
            Self::Csv(value) => value.stamp.document_id(),
            Self::Authoring(value) => value.stamp.document_id(),
        }
    }

    pub fn current(&self) -> Option<(RevisionStamp, Arc<Document>)> {
        match self {
            Self::Csv(value) => Some((value.stamp.clone(), value.document.clone())),
            Self::Authoring(value) => value
                .plan
                .as_ref()
                .ok()
                .map(|p| (p.stamp.clone(), p.document.clone())),
        }
    }

    /// Background IO. The same saved-input and authoring gates used by runs.
    pub fn capture(&self) -> Result<RevisionBound<InspectionSource>, RunError> {
        let (stamp, disk, document, authoring) = match self {
            Self::Csv(value) => (
                &value.stamp,
                value.disk.as_ref(),
                value.document.as_ref(),
                None,
            ),
            Self::Authoring(value) => {
                let (disk, document) = crate::run::authoring_inputs(value)?;
                let plan = value.plan.as_ref().map_err(|error| {
                    RunError::Authoring(Box::new(crate::run::AuthoringRunError::NoPlan(
                        error.clone(),
                    )))
                })?;
                (
                    &plan.stamp,
                    disk,
                    document,
                    Some(RunAuthoringSource {
                        path: value.disk.path().to_path_buf(),
                        bytes: Arc::from(value.saved_source.as_bytes()),
                    }),
                )
            }
        };
        let bytes = crate::run::saved_document_bytes(disk, document)?;
        Ok(RevisionBound::new(
            stamp.clone(),
            InspectionSource {
                path: disk.path().to_path_buf(),
                bytes,
                authoring,
            },
        ))
    }
}

#[derive(Clone, Debug)]
pub struct InspectionSource {
    pub path: PathBuf,
    pub bytes: Arc<[u8]>,
    pub authoring: Option<RunAuthoringSource>,
}

#[derive(Clone, Debug)]
pub enum InspectionUnavailable {
    Connection(Box<ConnectionSnapshot>),
    Client(Box<Unavailable>),
    Source(Box<RunError>),
    InProgress,
    NotTracked,
    ServiceClosed,
}
impl From<RunError> for InspectionUnavailable {
    fn from(value: RunError) -> Self {
        Self::Source(Box::new(value))
    }
}
impl From<Unavailable> for InspectionUnavailable {
    fn from(value: Unavailable) -> Self {
        Self::Client(Box::new(value))
    }
}
impl std::fmt::Display for InspectionUnavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(error) if matches!(error.as_ref(), RunError::UnsavedChanges) => {
                f.write_str("저장하지 않은 편집 있음: 저장 후 검사")
            }
            Self::Source(error) if matches!(error.as_ref(), RunError::Authoring(inner) if matches!(inner.as_ref(), crate::run::AuthoringRunError::UnsavedSource)) => {
                f.write_str("저장하지 않은 편집 있음: 저장 후 검사")
            }
            Self::Connection(snapshot) => write!(
                f,
                "사용 불가(연결): {}",
                crate::connection::connection_state_text(&snapshot.state)
            ),
            Self::Client(error) => write!(
                f,
                "사용 불가(도구·경로): {}",
                unavailable_text(&error.reason)
            ),
            Self::Source(error) if matches!(error.as_ref(), RunError::ExternalChange(_)) => {
                write!(f, "사용 불가(바깥 변경): {}", source_text(error))
            }
            Self::Source(error) => write!(f, "사용 불가(원천): {}", source_text(error)),
            Self::InProgress => f.write_str("사용 불가(진행 중)"),
            Self::NotTracked => f.write_str("사용 불가(등록 안 됨)"),
            Self::ServiceClosed => f.write_str("사용 불가(서비스 닫힘)"),
        }
    }
}
impl std::error::Error for InspectionUnavailable {}

impl InspectionUnavailable {
    /// Prepare alongside availability, outside rendering. Raw tool pages and
    /// original typed reasons remain available through the unchanged enum.
    pub fn details(&self) -> Vec<String> {
        match self {
            Self::Connection(snapshot) => crate::connection::connection_details(snapshot),
            Self::Client(error) => vec![
                format!(
                    "요청 경로: {} · 작업공간: {}",
                    crate::connection::optional_path(error.requested_path.as_deref()),
                    error.workspace.display()
                ),
                crate::connection::contract_text(error.contracts),
            ],
            _ => Vec::new(),
        }
    }
}

fn path_problem_text(problem: InspectPathProblem) -> &'static str {
    match problem {
        InspectPathProblem::Empty => "빈 경로",
        InspectPathProblem::Relative => "절대 경로가 아님",
        InspectPathProblem::NonUnicode => "유니코드로 표현할 수 없는 경로",
        InspectPathProblem::DevicePath => "장치 경로는 지원하지 않음",
        InspectPathProblem::AmbiguousComponent => "모호한 경로 구성 요소",
        InspectPathProblem::EscapesRoot => "루트를 벗어나는 경로",
        InspectPathProblem::OutsideWorkspace => "작업 폴더 밖의 경로",
        InspectPathProblem::WorkspaceItself => "파일 대신 작업 폴더를 지정함",
    }
}

fn unavailable_text(reason: &UnavailableReason) -> String {
    match reason {
        UnavailableReason::MissingExecutable => "hilbench 실행 파일 제공 안 됨".into(),
        UnavailableReason::Workspace(problem) => {
            format!("작업 폴더 오류: {}", path_problem_text(*problem))
        }
        UnavailableReason::File(problem) => {
            format!("요청 파일 오류: {}", path_problem_text(*problem))
        }
        UnavailableReason::Execution(error) => format!(
            "실행 실패: {}",
            crate::connection::transport_error_text(error)
        ),
        UnavailableReason::Mcp(error) => mcp_error_text(error),
        UnavailableReason::Shape(error) => decode_error_text(error),
        UnavailableReason::ToolAbsent => "검사 도구 제공 안 됨".into(),
        UnavailableReason::AmbiguousTool => "검사 도구가 여럿이라 선택할 수 없음".into(),
        UnavailableReason::ArgumentAbsent(argument) => format!("도구 인자 제공 안 됨: {argument}"),
        UnavailableReason::MissingRequired(arguments) => {
            format!("필수 인자 값 제공 안 됨: {}", arguments.join(", "))
        }
        UnavailableReason::InputPath { argument, problem } => format!(
            "인자 {argument}의 경로 오류: {}",
            path_problem_text(*problem)
        ),
        UnavailableReason::UnsupportedRequired(arguments) => {
            format!("지원하지 않는 필수 인자: {}", arguments.join(", "))
        }
        UnavailableReason::NotPrepared => "도구 준비 안 됨".into(),
        UnavailableReason::PreparationAlreadyStarted => "도구 준비를 이미 시작함".into(),
        UnavailableReason::JobNotTerminal(status) => {
            format!("job 종료가 관찰되지 않음: {}", status.raw)
        }
    }
}

fn mcp_error_text(error: &InspectionMcpError) -> String {
    use hbs_rpc::mcp::{Operation, PaginationLimit};
    let operation_text = |operation: &Operation| match operation {
        Operation::Initialize => "초기화",
        Operation::ListTools => "도구 목록 조회",
        Operation::CallTool => "도구 호출",
    };
    match error {
        InspectionMcpError::Transport(error) => format!(
            "전송 오류: {}",
            crate::connection::transport_error_text(error)
        ),
        InspectionMcpError::NoResponse(reason) => {
            format!("응답 없이 전송 끝: {}", crate::connection::end_text(reason))
        }
        InspectionMcpError::NotReady => "MCP 초기화 안 됨".into(),
        InspectionMcpError::InitializationAlreadyStarted => "MCP 초기화를 이미 시작함".into(),
        InspectionMcpError::ToolsUnavailable { .. } => "서버가 도구 기능을 제공하지 않음".into(),
        InspectionMcpError::InvalidArguments { .. } => "도구 인자 JSON이 올바르지 않음".into(),
        InspectionMcpError::Rejected { operation, .. } => {
            format!("MCP {} 거절", operation_text(operation))
        }
        InspectionMcpError::UnsupportedVersion { version, .. } => {
            format!("지원하지 않는 MCP 프로토콜 판: {version}")
        }
        InspectionMcpError::InvalidResult {
            operation, field, ..
        } => format!("MCP {} 응답 형태 오류: {field}", operation_text(operation)),
        InspectionMcpError::Pagination { limit, .. } => format!(
            "도구 목록 조회 중단: {}",
            match limit {
                PaginationLimit::RepeatedCursor => "반복된 다음 페이지 위치",
                PaginationLimit::Pages => "페이지 수 한도",
                PaginationLimit::Bytes => "바이트 수 한도",
                PaginationLimit::Tools => "도구 수 한도",
            }
        ),
    }
}

fn decode_error_text(error: &InspectionDecodeError) -> String {
    match error {
        InspectionDecodeError::MissingExecutable => "실행 파일 제공 안 됨".into(),
        InspectionDecodeError::Execution(error) => format!(
            "실행 실패: {}",
            crate::connection::transport_error_text(error)
        ),
        InspectionDecodeError::CaptureLimit => "응답 수집 한도 초과".into(),
        InspectionDecodeError::EmptyStdout => "표준 출력이 비어 있음".into(),
        InspectionDecodeError::InvalidUtf8 { valid_up_to } => {
            format!("응답 UTF-8 오류: {valid_up_to}바이트 뒤")
        }
        InspectionDecodeError::InvalidJson { detail } => format!("응답 JSON 오류: {detail}"),
        InspectionDecodeError::Shape { path, .. } => format!("응답 형태 오류: {path}"),
        InspectionDecodeError::UnknownSchema { .. } => "이 버전이 모르는 응답 스키마".into(),
        InspectionDecodeError::Envelope { code, message } => {
            format!("오류 응답: {code} · {message}")
        }
        InspectionDecodeError::ExitMismatch => "응답과 종료 코드가 맞지 않음".into(),
        InspectionDecodeError::ContractDefinition(_) => "근거 계약 정의 오류".into(),
    }
}

fn source_text(error: &RunError) -> String {
    use crate::run::AuthoringRunError;
    match error {
        RunError::Storage(error) => crate::connection::store_text(error),
        RunError::UnsavedChanges => "저장하지 않은 편집 있음: 저장 후 검사".into(),
        RunError::ExternalChange(change) => detection_text(change),
        RunError::ScriptMismatch => "요청 파일과 열린 문서가 다름".into(),
        RunError::NonUnicodePath(path) => {
            format!("유니코드로 표현할 수 없는 경로: {}", path.display())
        }
        RunError::Blocked(_) => "해소되지 않은 실행 기록이 있음".into(),
        RunError::NotConnected => "연결 안 됨".into(),
        RunError::DriverStopped => "사건 구동기가 멈춤".into(),
        RunError::MissingRun(_) => "실행 기록 없음".into(),
        RunError::NoJob(_) => "job 식별자 제공 안 됨".into(),
        RunError::AlreadyRequested => "이미 요청함".into(),
        RunError::Unavailable(error) => unavailable_text(&error.reason),
        RunError::Close(error) => format!(
            "끊기 실패: {}",
            crate::connection::transport_error_text(error)
        ),
        RunError::IdentifierExhausted => "실행 식별자 한도에 도달함".into(),
        RunError::WrongModel => "다른 실행 서비스의 요청임".into(),
        RunError::Authoring(error) => match error.as_ref() {
            AuthoringRunError::UnsavedSource => "저장하지 않은 편집 있음: 저장 후 검사".into(),
            AuthoringRunError::NoPlan(_) => "저작 형식에서 검사할 CSV 계획을 만들 수 없음".into(),
            AuthoringRunError::Artifact(_) => {
                "생성 CSV가 현재 저장본과 일치하지 않거나 읽을 수 없음".into()
            }
            AuthoringRunError::SourceChanged(change) => {
                format!("저작 원천의 바깥 변경: {}", detection_text(change))
            }
        },
        RunError::Debug(_) => "디버그 조건을 충족하지 못함".into(),
    }
}

fn detection_text(change: &crate::Detection) -> String {
    use crate::Detection;
    match change {
        Detection::Unchanged(disk) => format!("관찰한 파일과 같음: {}", disk.path().display()),
        Detection::Changed(disk) => format!("파일이 바뀜: {}", disk.path().display()),
        Detection::Deleted(disk) => format!("파일이 없어짐: {}", disk.path().display()),
        Detection::KindChanged(disk) => format!("파일 종류가 바뀜: {}", disk.path().display()),
        Detection::Unreadable(error) => crate::connection::file_error_text(error),
    }
}

#[derive(Clone, Debug)]
pub enum InspectionLocatorSupport {
    KnowledgeAbsent,
    ExecutableMismatch {
        knowledge: PathBuf,
        connected: Option<PathBuf>,
    },
    Assessed(SourceLocatorAvailability),
}
impl InspectionLocatorSupport {
    pub fn assess(knowledge: Option<&LoadedKnowledge>, executable: Option<&PathBuf>) -> Self {
        match knowledge {
            None => Self::KnowledgeAbsent,
            Some(value) if executable != Some(&value.source.executable) => {
                Self::ExecutableMismatch {
                    knowledge: value.source.executable.clone(),
                    connected: executable.cloned(),
                }
            }
            Some(value) => Self::Assessed(SourceLocatorAvailability::assess(
                value.snapshot.capabilities(),
            )),
        }
    }
    pub fn availability(&self) -> Option<&SourceLocatorAvailability> {
        match self {
            Self::Assessed(value) => Some(value),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct InspectionResult {
    pub source: InspectionSource,
    /// Historical links have no current-document IDs. See InspectionState::current_links.
    pub links: InspectionLinks,
    pub support: InspectionLocatorSupport,
}
impl InspectionResult {
    pub fn limitation(&self) -> &'static str {
        // Document 04 §3 L44–45, HC-086, also shown for failed/missing responses.
        "제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다. Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다."
    }
    pub fn unknown(&self) -> bool {
        matches!(
            &self.links.original.outcome,
            InspectOutcome::Mcp(
                hbs_rpc::mcp::McpError::NoResponse(_) | hbs_rpc::mcp::McpError::Transport(_)
            )
        )
    }
    pub fn input_notice(&self) -> &'static str {
        "요청할 때 관찰한 저장 바이트다. 보낸 뒤 hilbench가 읽기 전의 파일 변화는 확인할 수 없다. 결과는 메모리에만 보관하며 앱을 다시 열면 없다."
    }
}

/// A sent request, independent of the run model borrow and of subsequent sessions.
/// Keep its completion task alive; dropping it does not cancel or resend remotely.
pub struct PendingInspection {
    pub source: RevisionBound<InspectionSource>,
    pub support: InspectionLocatorSupport,
    pub response: InspectPending,
}
impl PendingInspection {
    pub fn complete(self, executor: &BackgroundExecutor) -> Task<RevisionBound<InspectionResult>> {
        let executor_copy = executor.clone();
        executor.spawn(async move {
            let response = self.response.await;
            let links = link_inspection(
                &executor_copy,
                InspectionLinkRequest {
                    saved_bytes: self.source.value.bytes.clone(),
                    response,
                    availability: self.support.availability().cloned(),
                    current: None,
                },
            )
            .await;
            RevisionBound::new(
                self.source.stamp,
                InspectionResult {
                    source: self.source.value,
                    links,
                    support: self.support,
                },
            )
        })
    }
}
