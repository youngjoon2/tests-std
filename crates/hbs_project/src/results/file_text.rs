use super::*;
use crate::connection::file_error_text;
use crate::rowlink::{HashMissing, HashStatus, LinkRoute, LocatorUnavailable, RowLink, Unlinked};
use hbs_doc::{Column, IndexedLookupError, IndexedRowLookup, LineKind, Span, Uncertainty};
use hbs_hilbench::{
    ContractStatus, ErrorKind, ShapeProblem, SourceLocatorPlace, SourceLocatorUnavailable,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultFileDisplay {
    Reading,
    Read,
    ReadFailed,
    LinkFailed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultLineDisplay {
    Header,
    Row,
    Unbound,
    Broken,
    Blank,
    CommentLike,
    WhitespaceOnly,
}
#[derive(Clone, Debug)]
pub struct ContractText {
    pub id: String,
    pub status: &'static str,
}
#[derive(Clone, Debug)]
pub struct CellText {
    pub span: Span,
    /// CSV spelling, including quotes and whitespace. Not the decoded value.
    pub raw: String,
    pub interpretation: &'static str,
}
#[derive(Clone, Debug)]
pub struct LineText {
    pub number: usize,
    pub kind: ResultLineDisplay,
    pub kind_text: &'static str,
    pub span: Span,
    pub raw: String,
    pub cells: Vec<CellText>,
    pub problems: Vec<String>,
    pub link: String,
    pub source_line: String,
}
#[derive(Clone, Debug)]
pub enum PartText {
    Bom {
        span: Span,
        description: &'static str,
    },
    Undecoded {
        span: Span,
        description: String,
    },
    Line(LineText),
}
#[derive(Clone, Debug)]
pub struct ResultFileText {
    /// Same length and order as ResultLinks.file.parts and ResultLinks.links.
    pub parts: Vec<PartText>,
    pub limitations: Vec<&'static str>,
    pub shape_errors: Vec<String>,
    pub encoding: &'static str,
    pub contracts: Vec<ContractText>,
    pub link_contracts: Vec<ContractText>,
    pub route: String,
    pub route_limitation: &'static str,
    pub hash: String,
    pub local_hash: String,
    pub current: &'static str,
}
#[derive(Clone, Debug)]
pub struct SelectedResultText {
    pub path: String,
    pub kind: ResultFileDisplay,
    pub status: String,
    pub association_notice: &'static str,
    pub file: Option<ResultFileText>,
    // Prepared once per selection/link, never a rescan during job publication.
    pub(super) reasons: Arc<[ResultReason]>,
}
impl SelectedResultText {
    pub(super) fn prepare(path: &std::path::Path, state: &ResultFileState) -> Self {
        let mut reasons = vec![
            ResultReason::AssociationUnverified,
            ResultReason::LocatorExecutableNotRecorded,
        ];
        let (kind, status, file) = match state {
            ResultFileState::Reading => {
                reasons.push(ResultReason::Reading);
                (ResultFileDisplay::Reading, "RESULT 읽는 중".into(), None)
            }
            ResultFileState::ReadFailed(error) => {
                reasons.push(ResultReason::ReadFailed(error.clone()));
                (ResultFileDisplay::ReadFailed, file_error_text(error), None)
            }
            ResultFileState::LinkFailed(error) => {
                reasons.push(ResultReason::LinkFailed(error.clone()));
                (
                    ResultFileDisplay::LinkFailed,
                    format!("RESULT 내부 연결 오류: {error}"),
                    None,
                )
            }
            ResultFileState::Read(links) => {
                reasons.push(ResultReason::LinkRoute(links.route.clone()));
                reasons.extend(
                    links
                        .file
                        .limitations
                        .iter()
                        .copied()
                        .map(ResultReason::ResultLimitation),
                );
                reasons.extend(
                    links
                        .file
                        .shape_errors
                        .iter()
                        .cloned()
                        .map(ResultReason::ShapeError),
                );
                for part in &links.file.parts {
                    if let ResultPart::Line(line) = part {
                        reasons.extend(line.problems.iter().cloned().map(|problem| {
                            ResultReason::LineProblem {
                                line: line.number,
                                problem,
                            }
                        }));
                    }
                }
                (
                    ResultFileDisplay::Read,
                    "RESULT 읽음".into(),
                    Some(ResultFileText::prepare(links)),
                )
            }
        };
        Self {
            path: path.display().to_string(),
            kind,
            status,
            file,
            association_notice: ASSOCIATION_NOTICE,
            reasons: reasons.into(),
        }
    }
}
impl ResultFileText {
    fn prepare(links: &rowlink::ResultLinks) -> Self {
        let file = &links.file;
        let parts = file
            .parts
            .iter()
            .enumerate()
            .map(|(index, part)| match part {
                ResultPart::Bom(span) => PartText::Bom {
                    span: *span,
                    description: "BOM(원본 보존)",
                },
                ResultPart::Undecoded(span) => PartText::Undecoded {
                    span: *span,
                    description: format!(
                        "UTF-8로 읽지 못한 바이트: {}바이트(변환하지 않음)",
                        span.end - span.start
                    ),
                },
                ResultPart::Line(line) => PartText::Line(LineText {
                    number: line.number,
                    kind: line_display(line.kind),
                    kind_text: line_kind_text(line.kind),
                    span: line.span,
                    raw: raw_span(file, line.span),
                    cells: line
                        .cells
                        .iter()
                        .map(|cell| CellText {
                            span: cell.span,
                            raw: raw_span(file, cell.span),
                            interpretation: if cell.decoded.is_some() {
                                "해석됨"
                            } else {
                                "해석하지 못한 칸"
                            },
                        })
                        .collect(),
                    problems: line.problems.iter().map(problem_text).collect(),
                    link: links
                        .links
                        .get(index)
                        .and_then(Option::as_ref)
                        .map(row_link_text)
                        .unwrap_or_else(|| "행 잇기 제공 안 됨".into()),
                    source_line: text::optional(line.source_line.as_ref().map(|v| v.as_str())),
                }),
            })
            .collect();
        Self {
            parts,
            limitations: file
                .limitations
                .iter()
                .copied()
                .map(limitation_text)
                .collect(),
            shape_errors: file.shape_errors.iter().map(shape_text).collect(),
            encoding: match file.evidence.encoding {
                ResultEncodingPolicy::Utf8OnlyUnverifiedProposal => {
                    "UTF-8만 읽음(제안, 연동 미검증); 비 UTF-8은 변환하지 않음"
                }
            },
            contracts: file
                .evidence
                .contracts
                .iter()
                .map(|c| contract(c.id.as_str(), c.status))
                .collect(),
            link_contracts: links
                .contracts
                .iter()
                .map(|c| contract(&c.id, c.status))
                .collect(),
            route: route_text(&links.route),
            route_limitation: links.route.limitation(),
            hash: hash_text(&links.hash),
            local_hash: text::optional(links.source.local_sha256.as_deref()),
            current: links.source.current_state.notice(),
        }
    }
}
fn raw_span(file: &ResultFile, span: Span) -> String {
    match file.bytes(span).and_then(|b| std::str::from_utf8(b).ok()) {
        Some(raw) => raw.into(),
        None => "원문 글자 제공 안 됨(원본 바이트 보존)".into(),
    }
}
fn contract(id: &str, status: ContractStatus) -> ContractText {
    ContractText {
        id: id.into(),
        status: match status {
            ContractStatus::DocumentedUnverified => "문서 명시 · 연동 미검증",
            ContractStatus::AssumedUnverified => "가정 · 연동 미검증",
            ContractStatus::ProposedUnverified => "제안 · 연동 미검증",
        },
    }
}
fn line_display(kind: ResultLineKind) -> ResultLineDisplay {
    match kind {
        ResultLineKind::Header => ResultLineDisplay::Header,
        ResultLineKind::Row => ResultLineDisplay::Row,
        ResultLineKind::Unbound => ResultLineDisplay::Unbound,
        ResultLineKind::Broken => ResultLineDisplay::Broken,
        ResultLineKind::NonRow(ResultNonRow::Blank) => ResultLineDisplay::Blank,
        ResultLineKind::NonRow(ResultNonRow::CommentLike) => ResultLineDisplay::CommentLike,
        ResultLineKind::NonRow(ResultNonRow::WhitespaceOnly) => ResultLineDisplay::WhitespaceOnly,
    }
}
pub(super) fn line_kind_text(kind: ResultLineKind) -> &'static str {
    match line_display(kind) {
        ResultLineDisplay::Header => "머리",
        ResultLineDisplay::Row => "데이터",
        ResultLineDisplay::Unbound => "역할 없음",
        ResultLineDisplay::Broken => "깨짐",
        ResultLineDisplay::Blank => "데이터 아님: 빈 줄",
        ResultLineDisplay::CommentLike => "데이터 아님: 주석 같은 줄",
        ResultLineDisplay::WhitespaceOnly => "데이터 아님: 공백뿐",
    }
}
pub(super) fn limitation_text(value: ResultLimitation) -> &'static str {
    match value {
        ResultLimitation::InputCorrespondenceUnknown => "RESULT와 입력 행의 수·순서 대응 미확정",
        ResultLimitation::ReportingCompletenessUnknown => "RESULT의 보고 완전성 미확인",
        ResultLimitation::NoRows => "RESULT 데이터 행 없음",
        ResultLimitation::ShapeErrorsPresent => "RESULT 형태 오류 있음",
        ResultLimitation::BrokenLinesPresent => "RESULT 깨진 줄 있음",
        ResultLimitation::OpenQuoteAtEnd => "파일 끝까지 닫히지 않은 CSV 인용(잘림 여부 미확정)",
        ResultLimitation::NonRowLinesPresent => "RESULT 데이터 아닌 줄 있음",
        ResultLimitation::CsvConventionsUnverified => "RESULT CSV 읽기 규칙 연동 미검증",
    }
}
pub(super) fn problem_text(value: &ResultLineProblem) -> String {
    match value {
        ResultLineProblem::ColumnCount { expected, actual } => {
            format!("열 수 다름: 기대 {expected} · 실제 {actual}")
        }
        ResultLineProblem::Csv(issue) => format!(
            "CSV 문제: 바이트 {}..{} · {}",
            issue.span.start,
            issue.span.end,
            uncertainty_text(issue.reason)
        ),
        ResultLineProblem::InvalidSourceLine { span, .. } => {
            format!("SourceLine 형식 오류: 바이트 {}..{}", span.start, span.end)
        }
    }
}
pub(super) fn shape_text(value: &ResultShapeError) -> String {
    match &value.kind {
        ResultShapeProblem::InvalidUtf8 {
            valid_up_to,
            error_len,
        } => format!(
            "RESULT UTF-8 아님: 위치 {valid_up_to} · {}",
            error_len
                .map(|n| format!("오류 {n}바이트"))
                .unwrap_or_else(|| "끝에서 끊긴 바이트".into())
        ),
        ResultShapeProblem::MissingHeader => "RESULT 머리 없음".into(),
        ResultShapeProblem::Header {
            line,
            span,
            differences,
            problems,
        } => {
            let mut lines = vec![format!(
                "RESULT 머리 다름: 물리 줄 {line} · 바이트 {}..{}",
                span.start, span.end
            )];
            lines.extend(differences.iter().map(|d| {
                format!(
                    "칸 {}: 기대 {} · 실제 {}{}",
                    d.index + 1,
                    d.expected.unwrap_or("열 없음"),
                    d.actual.as_deref().unwrap_or("칸 없음"),
                    d.actual_span
                        .map(|s| format!(" · 바이트 {}..{}", s.start, s.end))
                        .unwrap_or_default()
                )
            }));
            lines.extend(problems.iter().map(problem_text));
            lines.join("\n")
        }
    }
}
pub(super) fn route_text(route: &LinkRoute) -> String {
    match route {
        LinkRoute::SourceLocator => "SourceLine과 해시로 행 잇기(P4, 연동 미검증)".into(),
        LinkRoute::Lookup(LocatorUnavailable::CapabilitiesNotProvided) => {
            "TC#/Sequence/Command로 행 찾기: capabilities 제공 안 됨".into()
        }
        LinkRoute::Lookup(LocatorUnavailable::Reported(reason)) => {
            format!("TC#/Sequence/Command로 행 찾기: {}", locator_text(reason))
        }
    }
}
fn locator_text(value: &SourceLocatorUnavailable) -> String {
    match value {
        SourceLocatorUnavailable::CapabilityAbsent => "source_locator capability 제공 안 됨".into(),
        SourceLocatorUnavailable::NotObject => "source_locator가 객체 아님".into(),
        SourceLocatorUnavailable::Missing(path) => {
            format!("source_locator 필수 값 제공 안 됨: {path}")
        }
        SourceLocatorUnavailable::DuplicateKey(key) => format!("source_locator 겹친 키: {key}"),
        SourceLocatorUnavailable::WrongType { path, problem } => format!(
            "source_locator 형태 오류: {path} · {}",
            shape_problem_text(problem)
        ),
        SourceLocatorUnavailable::UnknownSchema(raw) => format!(
            "source_locator schema: 이 버전이 모르는 값 {}",
            raw.as_str()
        ),
        SourceLocatorUnavailable::NotAttached(place) => format!(
            "source_locator가 {} 위치를 알리지 않음",
            match place {
                SourceLocatorPlace::Inspect => "검사",
                SourceLocatorPlace::Progress => "진행",
                SourceLocatorPlace::Events => "사건",
                SourceLocatorPlace::Results => "결과",
            }
        ),
        SourceLocatorUnavailable::InvalidRaw(error) => {
            format!("source_locator 원문 오류: {}", error_kind_text(error))
        }
    }
}
fn shape_problem_text(value: &ShapeProblem) -> String {
    match value {
        ShapeProblem::Missing => "필수 값 제공 안 됨",
        ShapeProblem::Null => "null은 허용하지 않음",
        ShapeProblem::ExpectedObject => "객체가 필요함",
        ShapeProblem::ExpectedArray => "배열이 필요함",
        ShapeProblem::ExpectedString => "문자열이 필요함",
        ShapeProblem::ExpectedBoolean => "참·거짓이 필요함",
        ShapeProblem::ExpectedInteger => "정수가 필요함",
        ShapeProblem::ExpectedNonnegativeInteger => "0 이상 정수가 필요함",
        ShapeProblem::ExpectedPositiveInteger => "양의 정수가 필요함",
        ShapeProblem::ExpectedSha256 => "SHA-256 형식이 필요함",
        ShapeProblem::EventSequenceGap => "사건 순번이 이어지지 않음",
        ShapeProblem::ExpectedNumber => "숫자가 필요함",
        ShapeProblem::JobIdMismatch => "JobId가 다름",
        ShapeProblem::ExpectedStringOrInteger => "문자열 또는 정수가 필요함",
        ShapeProblem::ExpectedStringOrObject => "문자열 또는 객체가 필요함",
        ShapeProblem::ExpectedSingleText => "text 하나가 필요함",
        ShapeProblem::ForbiddenField => "허용하지 않는 필드",
        ShapeProblem::DuplicateKey { key } => return format!("겹친 키: {key}"),
        _ => "이 버전이 모르는 형태 오류",
    }
    .into()
}
fn error_kind_text(value: &ErrorKind) -> String {
    match value {
        ErrorKind::MissingExecutable => "실행 파일 제공 안 됨".into(),
        ErrorKind::Execution(error) => crate::connection::transport_error_text(error),
        ErrorKind::CaptureLimit => "수집 한도 초과".into(),
        ErrorKind::EmptyStdout => "표준 출력 없음".into(),
        ErrorKind::InvalidUtf8 { valid_up_to } => format!("UTF-8 아님: 위치 {valid_up_to}"),
        ErrorKind::InvalidJson { detail } => format!("JSON 오류: {detail}"),
        ErrorKind::Shape { path, problem, .. } => {
            format!("{path}: {}", shape_problem_text(problem))
        }
        ErrorKind::UnknownSchema { .. } => "schema: 이 버전이 모르는 값".into(),
        ErrorKind::Envelope { code, message } => format!("{code} — {message}"),
        ErrorKind::ExitMismatch => "종료 코드와 응답 어긋남".into(),
        ErrorKind::ContractDefinition(error) => format!("내부 계약 오류: {error}"),
    }
}
fn hash_missing_text(value: HashMissing) -> &'static str {
    match value {
        HashMissing::NotProvided => "해시 제공 안 됨",
        HashMissing::SummaryAbsent => "요약 아직 없음",
        HashMissing::SummaryUnavailable => "요약 사용 불가",
        HashMissing::SummaryResponseMissing => "요약 응답 원문 제공 안 됨",
        HashMissing::SummaryJobMissing => "요약의 조회 job 제공 안 됨",
        HashMissing::SummaryInvalidMessage => "요약 메시지 해석 오류",
        HashMissing::SummaryFailed => "요약 응답 실패",
    }
}
fn hash_text(value: &HashStatus) -> String {
    match value {
        HashStatus::NotUsed => "해시 사용 안 함".into(),
        HashStatus::Same(hash) => format!("해시 같음(연동 미검증): {}", hash.raw().as_str()),
        HashStatus::Different(hash) => format!("해시 다름: {}", hash.raw().as_str()),
        HashStatus::Missing(reason) => format!("해시 없음: {}", hash_missing_text(*reason)),
    }
}
fn columns(values: &[Column]) -> String {
    values
        .iter()
        .map(|c| c.name())
        .collect::<Vec<_>>()
        .join(", ")
}
fn lookup_text(value: &IndexedRowLookup) -> String {
    match value {
        IndexedRowLookup::Exact { .. } => "이은 행".into(),
        IndexedRowLookup::Ambiguous { candidates, .. } => {
            format!("모호: 후보 {}개", candidates.len())
        }
        IndexedRowLookup::SlotOnly { rows, .. } => format!("슬롯만: 행 {}개", rows.len()),
        IndexedRowLookup::NotFound => "찾지 못함".into(),
    }
}
fn row_link_text(value: &RowLink) -> String {
    match value {
        RowLink::Lookup(Ok(value)) => lookup_text(value),
        RowLink::Lookup(Err(IndexedLookupError::UnresolvedReference { .. })) => {
            "불완전: 참조의 값 미확정".into()
        }
        RowLink::Lookup(Err(IndexedLookupError::Incomplete {
            observed,
            unresolved,
        })) => format!(
            "불완전: 미확정 행 {}개 · 부분 관찰 {}",
            unresolved.len(),
            lookup_text(observed)
        ),
        RowLink::SourceLine {
            different,
            unavailable,
            ..
        } => format!(
            "SourceLine으로 이은 행 · 다른 열: {} · 없는 열: {}",
            if different.is_empty() {
                "없음".into()
            } else {
                columns(different)
            },
            if unavailable.is_empty() {
                "없음".into()
            } else {
                columns(unavailable)
            }
        ),
        RowLink::Unlinked(value) => unlinked_text(value),
    }
}
fn unlinked_text(value: &Unlinked) -> String {
    match value {
        Unlinked::InvalidSource(error) => format!("잇지 못함: 실행 당시 CSV UTF-8 오류 · {error}"),
        Unlinked::HashMissing(reason) => format!("잇지 못함: {}", hash_missing_text(*reason)),
        Unlinked::HashMismatch => "잇지 못함: 실행 당시 바이트의 해시 다름".into(),
        Unlinked::HashNotAssessed => "잇지 못함: 해시 확인 안 함".into(),
        Unlinked::SourceLineMissing => "잇지 못함: SourceLine 제공 안 됨".into(),
        Unlinked::InvalidSourceLine => "잇지 못함: SourceLine 형식 오류".into(),
        Unlinked::SourceLineOutOfRange => "잇지 못함: SourceLine 범위 밖".into(),
        Unlinked::SourceLineNotData(kind) => format!(
            "잇지 못함: SourceLine이 데이터 행 아님 · {}",
            match kind {
                LineKind::Blank => "빈 줄",
                LineKind::Comment => "주석",
                LineKind::Header => "머리",
                LineKind::Data(_) => "데이터",
                LineKind::Unresolved { reason, .. } => uncertainty_text(*reason),
            }
        ),
        Unlinked::LocationMissing => "잇지 못함: TC#/Sequence 위치 제공 안 됨".into(),
        Unlinked::TextDiagnostic => "잇지 못함: 위치 없는 문자열 진단".into(),
        Unlinked::ResultShapeErrors => "잇지 못함: RESULT 형태 오류".into(),
        Unlinked::ResultNonRow(kind) => {
            format!("잇지 못함: RESULT 줄 종류 · {}", line_kind_text(*kind))
        }
    }
}
fn uncertainty_text(value: Uncertainty) -> &'static str {
    match value {
        Uncertainty::HeaderUnavailable => "머리 제공 안 됨",
        Uncertainty::MalformedRow => "행 형식 오류",
        Uncertainty::CsvQuotePlacement => "CSV 인용 위치 오류",
        Uncertainty::UnclosedCsvQuote => "닫히지 않은 CSV 인용",
        Uncertainty::QuotedLineBreak => "인용 안 줄바꿈 미확정",
        Uncertainty::MixedLineEndings => "줄바꿈 혼합",
        Uncertainty::LoneCarriageReturn => "단독 CR",
        Uncertainty::WhitespaceOnlyLine => "공백뿐인 줄",
        Uncertainty::DashIdentity => "식별자 대시 미확정",
        Uncertainty::EmptyIdentity => "빈 식별자",
        Uncertainty::ZeroIdentity => "식별자 0 미확정",
        Uncertainty::LeadingZeroIdentity => "식별자 앞자리 0 미확정",
        Uncertainty::SignedIdentity => "부호 있는 식별자 미확정",
        Uncertainty::NonDecimalInteger => "10진 정수 아님",
        Uncertainty::IntegerOverflow => "정수 범위 초과",
        Uncertainty::WindowTimeNotation => "WindowTime 표기 미확정",
        Uncertainty::LegacyTimeoutMeaning => "Timeout 의미 미확정",
        Uncertainty::SingleQuotedParams => "Params 작은따옴표 미확정",
        Uncertainty::ParamsQuoteSyntax => "Params 인용 문법 미확정",
        Uncertainty::SurroundingWhitespace => "앞뒤 공백 미확정",
        Uncertainty::EmptyParamPair => "빈 Params 쌍",
        Uncertainty::DuplicateParamKey => "겹친 Params 키",
        Uncertainty::ParamKeyCase => "Params 키 대소문자 미확정",
        Uncertainty::InvalidParamPair => "Params 쌍 형식 오류",
    }
}

#[cfg(test)]
#[path = "file_text_tests.rs"]
mod tests;
