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
            _ => write!(f, "검사 사용 불가: {self:?}"),
        }
    }
}
impl std::error::Error for InspectionUnavailable {}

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
