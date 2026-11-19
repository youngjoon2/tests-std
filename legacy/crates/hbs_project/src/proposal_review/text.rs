use super::ProposalReview;
use crate::{
    conversation::{
        agent::{ExtraGroup, TurnReport},
        *,
    },
    service::{OperationResult, ServiceError},
};
use hbs_doc::{DiffApplyError, EditError, LineEnding, Uncertainty};
use std::path::PathBuf;

pub const EXTRA_NOTICE: &str = "제안에 들지 않음: Studio가 반영하지 않음";
pub const EXTRA_ORIGIN: &str = "에이전트가 만들었다고 단정하지 않음";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentResultText {
    pub description: String,
    /// Raw bytes, never replacement-character text. None for all other outcomes.
    pub raw_excerpt: Option<Vec<u8>>,
}
pub fn document_result_text(result: &DocumentResult) -> DocumentResultText {
    let description = match result {
        DocumentResult::Unchanged => "바뀌지 않음".into(),
        DocumentResult::Proposal(_) => "변경 제안".into(),
        DocumentResult::InvalidUtf8 { size, .. } => {
            format!("UTF-8 아님: {size}바이트 · 앞부분 원시 바이트")
        }
        DocumentResult::Missing => "없어짐: 문서 전체 삭제 제안이 아님".into(),
        DocumentResult::TooLarge { size, limit } => {
            format!("크기 한도 초과: {size}바이트 · 한도 {limit}바이트")
        }
        DocumentResult::Unreadable(error) => {
            format!("읽지 못함: {}", workspace_error_description(error))
        }
    };
    DocumentResultText {
        description,
        raw_excerpt: match result {
            DocumentResult::InvalidUtf8 { excerpt, .. } => Some(excerpt.clone()),
            _ => None,
        },
    }
}

#[derive(Clone, Debug)]
pub struct CollectedDocumentText {
    pub id: AttachmentId,
    pub name: String,
    pub base_revision: hbs_doc::Revision,
    pub result: DocumentResultText,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraEntryText {
    pub relative_path: PathBuf,
    pub kind: &'static str,
    pub size: Option<u64>,
    pub description: String,
}
pub fn extra_entry_text(entry: &ExtraEntry) -> ExtraEntryText {
    let kind = match entry.kind {
        EntryKind::File => "파일",
        EntryKind::Directory => "폴더",
        EntryKind::Link => "링크",
        EntryKind::Other => "기타",
    };
    let size = entry
        .size
        .map_or_else(|| "크기 없음".into(), |size| format!("{size}바이트"));
    ExtraEntryText {
        relative_path: entry.relative_path.clone(),
        kind,
        size: entry.size,
        description: format!(
            "{} · {kind} · {size} · {EXTRA_NOTICE} · {EXTRA_ORIGIN}",
            entry.relative_path.display()
        ),
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraListingText {
    pub notice: &'static str,
    pub origin: &'static str,
    pub entries: Vec<ExtraEntryText>,
    pub truncation: Option<&'static str>,
    pub errors: Vec<String>,
}
pub fn extra_listing_text(listing: &ExtraListing) -> ExtraListingText {
    ExtraListingText {
        notice: EXTRA_NOTICE,
        origin: EXTRA_ORIGIN,
        entries: listing.entries.iter().map(extra_entry_text).collect(),
        truncation: listing
            .truncated
            .then_some("제안 밖 목록 잘림: 전체 목록이 아님"),
        errors: listing
            .errors
            .iter()
            .map(|e| format!("제안 밖 목록 오류: {}", workspace_error_description(e)))
            .collect(),
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraGroupText {
    pub path: PathBuf,
    pub notice: &'static str,
    pub origin: &'static str,
    pub entries: Vec<ExtraEntryText>,
    pub errors: Vec<String>,
    pub preparation_failure: Option<String>,
}
pub fn extra_group_text(group: &ExtraGroup) -> ExtraGroupText {
    ExtraGroupText {
        path: group.path.clone(),
        notice: EXTRA_NOTICE,
        origin: EXTRA_ORIGIN,
        entries: group.entries.iter().map(extra_entry_text).collect(),
        errors: group
            .errors
            .iter()
            .map(|e| format!("제안 밖 목록 오류: {}", workspace_error_description(e)))
            .collect(),
        preparation_failure: group
            .preparation_failure
            .as_ref()
            .map(|e| format!("이 자리의 앞선 준비 실패: {}", resync_error_description(e))),
    }
}
#[derive(Clone, Debug)]
pub struct CollectionText {
    pub description: String,
    pub documents: Vec<CollectedDocumentText>,
    /// None means there was no collected listing, not an empty listing.
    pub extras: Option<ExtraListingText>,
    pub extra_groups: Vec<ExtraGroupText>,
}
pub fn collection_text(report: &TurnReport) -> CollectionText {
    let mut output = CollectionText {
        description: String::new(),
        documents: Vec::new(),
        extras: None,
        extra_groups: report.extras.iter().map(extra_group_text).collect(),
    };
    output.description = match &report.collection {
        None => {
            // Legacy scripts also have collection=None *with* a prompt response.
            // Do not attribute that absence to a preparation failure.
            let mut text = "수집하지 않음".to_owned();
            if report.prompt.is_none() {
                text.push_str(": 준비 실패로 프롬프트를 보내지 않음");
                match &report.preparation {
                    Err(error) => {
                        text.push_str(&format!(" · {}", workspace_error_description(error)))
                    }
                    Ok(resync) => {
                        for error in resync
                            .documents
                            .iter()
                            .filter_map(|d| d.result.as_ref().err())
                            .chain(
                                resync
                                    .retired
                                    .iter()
                                    .filter_map(|d| d.result.as_ref().err()),
                            )
                        {
                            text.push_str(&format!(" · {}", resync_error_description(error)));
                        }
                    }
                }
            }
            text
        }
        Some(Err(error)) => format!("수집 전체 실패: {}", workspace_error_description(error)),
        Some(Ok(collection)) => {
            output.documents = collection
                .documents
                .iter()
                .map(|document| CollectedDocumentText {
                    id: document.id,
                    name: document.name.clone(),
                    base_revision: document.base_revision,
                    result: document_result_text(&document.result),
                })
                .collect();
            output.extras = Some(extra_listing_text(&collection.extras));
            format!("수집 결과: 첨부 {}개", collection.documents.len())
        }
    };
    output
}

pub fn availability_description(value: &ProposalAvailability) -> &'static str {
    match value {
        ProposalAvailability::Current => "현재: 지금 문서에 대한 제안",
        ProposalAvailability::Stale => "낡음: 제안의 기준 이후 문서가 바뀜",
        ProposalAvailability::DocumentClosed => "반영 불가: 문서가 닫힘",
    }
}

/// Pass the review for the proposal that produced this result. Indices remain
/// zero-based, including the displayed unit index. Missing mapping is explicit.
pub fn apply_result_description(result: &ApplyResult, review: Option<&ProposalReview>) -> String {
    match result {
        ApplyResult::Rejected(error) => error.to_string(),
        ApplyResult::Applied(Err(error)) => service_error_description(error, review),
        ApplyResult::Applied(Ok(receipt)) => match &receipt.result {
            OperationResult::Edited(Ok(outcome)) if outcome.changed => {
                "반영됨: 이번 반영은 되돌리기 한 번으로 돌아갑니다".into()
            }
            OperationResult::Edited(Ok(_)) => "변경 없음: 새 되돌리기 단계가 생기지 않음".into(),
            OperationResult::Edited(Err(error)) | OperationResult::Rejected(error) => {
                service_error_description(error, review)
            }
            _ => "반영 결과 확인 불가: 문서 편집 결과가 아닌 응답".into(),
        },
    }
}
pub fn service_error_description(error: &ServiceError, review: Option<&ProposalReview>) -> String {
    match error {
        ServiceError::Closed => "반영 불가: 문서 서비스 닫힘".into(),
        ServiceError::File(error) => crate::connection::file_error_text(error),
        ServiceError::SaveInProgress => "반영 불가: 저장 중".into(),
        ServiceError::RunOpening => "반영 불가: 실행 서비스를 여는 중".into(),
        ServiceError::Stale { requested, current } => {
            let mut text = format!(
                "낡음: 기준 revision {} · 지금 revision {}",
                requested.revision(),
                current.revision()
            );
            if requested.document_id() != current.document_id() {
                text.push_str(" · 문서가 다름");
            }
            if requested.editor_id() != current.editor_id() {
                text.push_str(" · 편집기가 바뀜");
            }
            if requested.source_revision() != current.source_revision() {
                text.push_str(&format!(
                    " · 저작 원천 revision {} → {}",
                    requested
                        .source_revision()
                        .map_or_else(|| "없음".into(), |r| r.to_string()),
                    current
                        .source_revision()
                        .map_or_else(|| "없음".into(), |r| r.to_string())
                ));
            }
            text
        }
        ServiceError::Edit(error) => format!("문서 편집 거절: {}", edit_error_description(error)),
        ServiceError::Proposal(error) => proposal_error_description(error, review),
    }
}
pub fn proposal_error_description(error: &ApplyError, review: Option<&ProposalReview>) -> String {
    match error {
        ApplyError::Stale { base, current } => {
            format!("낡음: 기준 revision {base} · 지금 revision {current}")
        }
        ApplyError::Unconfirmed { changes } => {
            let mut text = "미확정값으로 반영 전체 거절".to_owned();
            for change in changes {
                let unit = review
                    .and_then(|r| r.unit_for_change(*change))
                    .map_or_else(|| "제공 안 됨".into(), |u| u.to_string());
                text.push_str(&format!(" · 구간 {change} (검토 단위 {unit})"));
            }
            text
        }
        ApplyError::Diff(error) => match error {
            DiffApplyError::BaseMismatch => "비교 반영 거절: 현재 원문과 제안 기준이 다름".into(),
            DiffApplyError::UnknownChange(index) => format!("비교 반영 거절: 없는 구간 {index}"),
            DiffApplyError::DuplicateChange(index) => {
                format!("비교 반영 거절: 겹친 선택, 구간 {index}를 두 번 고름")
            }
            DiffApplyError::Edit(error) => format!(
                "비교 반영 거절: 편집 엔진 거절 · {}",
                edit_error_description(error)
            ),
        },
    }
}
fn edit_error_description(error: &EditError) -> String {
    match error {
        EditError::InvalidSpan(span) => {
            format!("올바르지 않은 바이트 범위 {}..{}", span.start, span.end)
        }
        EditError::MissingRow(_) => "해당 행이 없음".into(),
        EditError::UnavailableColumn { column, .. } => {
            format!("해당 행의 {} 컬럼을 읽을 수 없음", column.name())
        }
        EditError::UnsupportedColumn(column) => format!("지원하지 않는 컬럼 {}", column.name()),
        EditError::UnavailableHeader => "머리를 읽을 수 없음".into(),
        EditError::UnresolvedParams { reason, .. } => {
            format!("Params 미확정: {}", uncertainty_description(*reason))
        }
        EditError::ParamIndex { index, .. } => format!("해당 행에 없는 Params 항목 {index}"),
        EditError::Notation(reason) => format!("표기 미확정: {}", uncertainty_description(*reason)),
        EditError::InvalidSeparator(ending) => format!(
            "사용할 수 없는 줄바꿈: {}",
            match ending {
                LineEnding::None => "없음",
                LineEnding::Lf => "LF",
                LineEnding::CrLf => "CRLF",
                LineEnding::Cr => "CR",
            }
        ),
        EditError::UnresolvedRowBoundary { reason, .. } => {
            format!("행 경계 미확정: {}", uncertainty_description(*reason))
        }
        EditError::RowUnavailableAtDestination(_) => "옮길 자리에 해당 행을 만들 수 없음".into(),
        EditError::IdentityExhausted => "행 식별 번호 발급 한도 도달".into(),
        EditError::RevisionExhausted => "revision 발급 한도 도달".into(),
    }
}
fn uncertainty_description(reason: Uncertainty) -> &'static str {
    match reason {
        Uncertainty::HeaderUnavailable => "머리를 읽을 수 없음",
        Uncertainty::MalformedRow => "깨진 행",
        Uncertainty::CsvQuotePlacement => "CSV 인용 위치",
        Uncertainty::UnclosedCsvQuote => "닫히지 않은 CSV 인용",
        Uncertainty::QuotedLineBreak => "인용 안 줄바꿈",
        Uncertainty::MixedLineEndings => "섞인 줄바꿈",
        Uncertainty::LoneCarriageReturn => "단독 CR",
        Uncertainty::WhitespaceOnlyLine => "공백만 있는 행",
        Uncertainty::DashIdentity => "번호의 대시",
        Uncertainty::EmptyIdentity => "빈 번호",
        Uncertainty::ZeroIdentity => "0인 번호",
        Uncertainty::LeadingZeroIdentity => "앞자리 0이 있는 번호",
        Uncertainty::SignedIdentity => "부호가 있는 번호",
        Uncertainty::NonDecimalInteger => "10진 정수가 아닌 번호",
        Uncertainty::IntegerOverflow => "정수 표현 한도 초과",
        Uncertainty::WindowTimeNotation => "WindowTime 표기",
        Uncertainty::LegacyTimeoutMeaning => "Timeout 의미",
        Uncertainty::SingleQuotedParams => "Params 작은따옴표",
        Uncertainty::ParamsQuoteSyntax => "Params 인용 문법",
        Uncertainty::SurroundingWhitespace => "둘레 공백",
        Uncertainty::EmptyParamPair => "빈 Params 쌍",
        Uncertainty::DuplicateParamKey => "중복 Params 키",
        Uncertainty::ParamKeyCase => "Params 키 대소문자",
        Uncertainty::InvalidParamPair => "올바르지 않은 Params 쌍",
    }
}

#[cfg(test)]
mod tests;
