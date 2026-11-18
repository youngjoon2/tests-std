//! Text projection only. Called on the background executor, never from render.
use gpui::SharedString;
use hbs_doc::{IndexedLookupError, IndexedRowLookup, RowId};
use hbs_plan::{CheckKind, CheckMatch, CheckTarget, Outcome};
use hbs_project::{
    derived::{CatalogGeneration, DerivedResult},
    inspection::*,
    revision::{Freshness, RevisionBound, RevisionStamp},
    rowlink::{CurrentDocument, InspectionLinks, RowLink, Unlinked},
    run::RunError,
    selection::SelectionTarget,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    None,
    Select(SelectionTarget),
    Candidates(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub text: SharedString,
    pub location: SharedString,
    pub action: Action,
    pub diagnostic: Option<usize>,
}
impl Row {
    fn info(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            location: "".into(),
            action: Action::None,
            diagnostic: None,
        }
    }
}

pub(crate) struct Input {
    pub current: Option<RevisionStamp>,
    pub derived: Option<DerivedResult>,
    pub studio_freshness: Option<Freshness>,
    pub updating: bool,
    pub inspection: Option<InspectionState>,
    pub expanded: bool,
    pub chosen: Option<usize>,
    pub previous: Arc<Prepared>,
}

#[derive(Default)]
pub(crate) struct Prepared {
    pub current: Option<RevisionStamp>,
    pub studio_stamp: Option<RevisionStamp>,
    pub studio_generation: Option<CatalogGeneration>,
    pub result: Option<Arc<RevisionBound<InspectionResult>>>,
    pub studio_status: SharedString,
    pub hilbench_status: SharedString,
    pub availability: SharedString,
    pub studio: Vec<Row>,
    pub hilbench: Vec<Row>,
    pub candidates: Vec<Row>,
    pub detail_title: SharedString,
    pub chosen: Option<usize>,
    pub unchanged: [bool; 3],
}

pub(crate) fn revision_label(
    stamp: &RevisionStamp,
    current: &RevisionStamp,
    stale: bool,
) -> String {
    let label = if stale || stamp.freshness(current) == Freshness::Stale {
        format!("낡음(기준 {})", stamp.revision())
    } else {
        format!("현재(기준 {})", stamp.revision())
    };
    if stamp.editor_id() != current.editor_id() {
        format!("{label} · 다시 읽기 전 결과")
    } else {
        label
    }
}

pub(crate) fn can_request(state: Option<&InspectionState>) -> bool {
    state.is_some_and(|s| {
        !s.in_progress && matches!(s.availability, InspectionAvailability::Available)
    })
}
pub(crate) fn can_save(state: Option<&InspectionState>) -> bool {
    state.is_some_and(|s| !s.in_progress && (matches!(s.availability, InspectionAvailability::Available)
        || matches!(&s.availability, InspectionAvailability::Unavailable(InspectionUnavailable::Source(e)) if matches!(e.as_ref(), RunError::UnsavedChanges))))
}

pub(crate) fn prepare(input: Input) -> Prepared {
    let mut data = Prepared {
        current: input.current.clone(),
        chosen: input.chosen,
        ..Prepared::default()
    };
    let Some(current) = &input.current else {
        data.studio_status = "보일 문서 없음".into();
        data.hilbench_status = "보일 문서 없음".into();
        data.availability = "사용 불가(보일 문서 없음)".into();
        return data;
    };
    data.studio_status = input
        .derived
        .as_ref()
        .map_or_else(
            || "결과 없음".to_owned(),
            |r| {
                revision_label(
                    &r.stamp,
                    current,
                    input.studio_freshness == Some(Freshness::Stale),
                )
            },
        )
        .into();
    if input.updating {
        data.studio_status = format!("{} · 갱신 중", data.studio_status).into();
    }
    data.studio.push(Row::info("hilbench의 판단이 아님"));
    if let Some(result) = &input.derived {
        data.studio_stamp = Some(result.stamp.clone());
        data.studio_generation = Some(result.catalog_generation.clone());
        for kind in [
            CheckKind::ExplicitWaitTime,
            CheckKind::ActiveResource,
            CheckKind::ReferenceBeforeDefinition,
        ] {
            let summary = result.analysis.check_summary(kind);
            data.studio.push(Row::info(format!(
                "{}: 해당 {} · 해당 안 됨 {} · 판정할 수 없음 {}",
                kind_label(kind),
                summary.applies,
                summary.does_not_apply,
                summary.cannot_check
            )));
        }
        for check in &result.analysis.checks {
            let text = match &check.fact.outcome {
                Outcome::Determined(CheckMatch::DoesNotApply) => continue,
                Outcome::Determined(CheckMatch::Applies) => {
                    format!("{} · 해당", kind_label(check.kind))
                }
                Outcome::Undetermined(issues) => format!(
                    "{} · 판정할 수 없음(미확정): {issues:?}",
                    kind_label(check.kind)
                ),
            };
            let same_editor = result.stamp.document_id() == current.document_id()
                && result.stamp.editor_id() == current.editor_id();
            let (location, action) = match check.target {
                CheckTarget::Row(row) if same_editor => (
                    format!("행 {row:?}"),
                    Action::Select(SelectionTarget::Row(row)),
                ),
                CheckTarget::Row(_) => ("다시 읽기 전 결과: 행 이동 안 됨".into(), Action::None),
                other => (format!("{other:?} · 행 대상 아님"), Action::None),
            };
            data.studio.push(Row {
                text: text.into(),
                location: location.into(),
                action,
                diagnostic: None,
            });
        }
    }
    let Some(state) = &input.inspection else {
        data.hilbench_status = "결과 없음 · 연동 미검증".into();
        data.availability = "사용 불가(실행 서비스가 열리지 않음)".into();
        return data;
    };
    data.availability = availability(&state.availability).into();
    availability_details(&state.availability, input.expanded, &mut data.hilbench);
    let phase = match state.phase() {
        InspectionPhase::Idle => "결과 없음",
        InspectionPhase::InProgress => "진행 중",
        InspectionPhase::Result => "결과 수신",
        InspectionPhase::Unknown => "결과 불명",
    };
    data.hilbench_status = format!("{phase} · 연동 미검증").into();
    if state.in_progress
        && let Some(stamp) = &state.requested
    {
        data.hilbench.push(Row::info(format!(
            "진행 중 요청: {}",
            revision_label(stamp, current, false)
        )));
    }
    let Some(result) = &state.result else {
        return data;
    };
    data.result = Some(result.clone());
    data.hilbench_status = format!(
        "{phase} · {} · 연동 미검증",
        revision_label(&result.stamp, current, false)
    )
    .into();
    data.hilbench.push(Row::info(result.value.limitation()));
    data.hilbench.push(Row::info(result.value.input_notice()));
    let mapping = state.current_links(current);
    let links = mapping.unwrap_or(&result.value.links);
    data.hilbench.push(Row::info(links.route.limitation()));
    data.hilbench
        .push(Row::info(match mapping.map(|l| l.source.current_state) {
            Some(CurrentDocument::SameBytes) => "지금 문서와 바이트 같음",
            Some(CurrentDocument::DifferentBytes) => "지금 문서와 다름: 검사 당시 행만",
            _ => "연결 준비 중",
        }));
    data.hilbench
        .push(Row::info(format!("위치 지원: {:?}", result.value.support)));
    match &links.outcome {
        InspectOutcome::Inspection(report) => {
            data.hilbench
                .push(Row::info(truncation_label(report.truncation)));
            data.hilbench.push(Row::info(format!(
                "보고된 오류 {}개 · build 검사 제공 안 됨",
                report.errors.len()
            )));
            for (index, diagnostic) in report.errors.iter().enumerate() {
                let text = match diagnostic {
                    InspectDiagnostic::Text(text) => text.clone(),
                    InspectDiagnostic::Location(location) => location.raw.as_str().to_owned(),
                };
                let (location, action) =
                    link_label(links, links.links.get(index), index, mapping.is_some());
                data.hilbench.push(Row {
                    text: text.into(),
                    location: location.into(),
                    action,
                    diagnostic: Some(index),
                });
            }
            if input.expanded
                && let Some(samples) = &report.command_samples
            {
                append_raw(
                    "command_samples 원문(제한된 샘플)",
                    samples.as_str(),
                    &mut data.hilbench,
                );
            }
        }
        other => data.hilbench.push(Row::info(outcome_label(other))),
    }
    if input.expanded {
        if let Some(response) = &links.original.response {
            append_raw("응답 원문", response.raw(), &mut data.hilbench);
        } else if let InspectOutcome::Mcp(error) = &links.original.outcome {
            match error {
                InspectionMcpError::Rejected { response, .. }
                | InspectionMcpError::InvalidResult { response, .. }
                | InspectionMcpError::UnsupportedVersion { response, .. }
                | InspectionMcpError::Pagination { response, .. } => {
                    append_raw("MCP 응답 원문", response.raw(), &mut data.hilbench)
                }
                _ => data
                    .hilbench
                    .push(Row::info(format!("MCP 원래 오류: {error:?}"))),
            }
        }
    }
    if let Some(index) = input.chosen {
        prepare_details(links, index, mapping.is_some(), &mut data);
    }
    data.unchanged = [
        data.studio == input.previous.studio,
        data.hilbench == input.previous.hilbench,
        data.candidates == input.previous.candidates,
    ];
    data
}

fn prepare_details(links: &InspectionLinks, index: usize, ready: bool, data: &mut Prepared) {
    let mut add = |id: RowId, selectable: bool, prefix: &str| {
        let (location, action) = source_row(links, id, ready);
        data.candidates.push(Row {
            text: links
                .source
                .row(id)
                .map_or_else(|| "원문 제공 안 됨".into(), |row| row.raw.to_owned().into()),
            location: format!("{prefix} · {location}").into(),
            action: if selectable { action } else { Action::None },
            diagnostic: None,
        });
    };
    match links.links.get(index) {
        Some(RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { candidates, .. }))) => {
            data.detail_title = "모호 · 후보 목록(파일 순서): 후보 하나를 선택".into();
            for row in candidates.iter() {
                add(*row, true, "후보");
            }
        }
        Some(RowLink::Lookup(Ok(IndexedRowLookup::SlotOnly { rows, .. }))) => {
            data.detail_title = "슬롯까지 · 검사 당시 행 원문(개별 행 일치 아님)".into();
            for row in rows.iter() {
                add(*row, false, "슬롯의 행");
            }
        }
        Some(RowLink::Lookup(Ok(IndexedRowLookup::Exact { row, .. })))
        | Some(RowLink::SourceLine { row, .. }) => {
            data.detail_title = "정확 · 검사 당시 행 원문".into();
            add(*row, true, "정확");
        }
        Some(RowLink::Lookup(Err(IndexedLookupError::Incomplete {
            observed,
            unresolved,
        }))) => {
            data.detail_title = "읽지 못함 · 부분 관찰과 미확정 행(이동 안 됨)".into();
            match observed {
                IndexedRowLookup::Exact { row, .. } => add(*row, false, "부분 관찰"),
                IndexedRowLookup::Ambiguous { candidates, .. } => {
                    for row in candidates.iter() {
                        add(*row, false, "부분 관찰");
                    }
                }
                IndexedRowLookup::SlotOnly { rows, .. } => {
                    for row in rows.iter() {
                        add(*row, false, "부분 관찰");
                    }
                }
                IndexedRowLookup::NotFound => {}
            }
            for unresolved in unresolved.iter() {
                add(
                    unresolved.row,
                    false,
                    &format!("미확정: {:?}", unresolved.problems),
                );
            }
        }
        _ => {}
    }
}

fn kind_label(kind: CheckKind) -> &'static str {
    match kind {
        CheckKind::ExplicitWaitTime => "명시한 waitTime",
        CheckKind::ActiveResource => "지속 자원 연결",
        CheckKind::ReferenceBeforeDefinition => "정의 전 참조",
    }
}
pub(crate) fn truncation_label(value: InspectTruncation) -> &'static str {
    match value {
        InspectTruncation::Truncated => "잘림: 보고된 오류 목록이 잘림",
        InspectTruncation::NotTruncated => "잘림 없음(완전함을 보장하지 않음)",
        InspectTruncation::Unknown => "잘림 여부 미확정",
    }
}
fn outcome_label(value: &InspectOutcome) -> String {
    match value {
        InspectOutcome::Envelope { code, message } => {
            format!("검사 보고 아님 · envelope · code={code} · {message}")
        }
        InspectOutcome::ToolFailure { envelope } => {
            format!("검사 도구 실패(isError): {envelope:?}")
        }
        InspectOutcome::Invalid(error) => format!("검사 응답 형태 오류: {error:?}"),
        InspectOutcome::Mcp(InspectionMcpError::NoResponse(error)) => {
            format!("결과 불명 · 응답 없음: {error:?}")
        }
        InspectOutcome::Mcp(InspectionMcpError::Transport(error)) => {
            format!("결과 불명 · 전송 오류: {error:?}")
        }
        InspectOutcome::Mcp(InspectionMcpError::Rejected { operation, .. }) => {
            format!("MCP 거절: {operation:?} · 원문 펼치기")
        }
        InspectOutcome::Mcp(error) => format!("MCP 오류(검사 보고 아님): {error:?}"),
        InspectOutcome::Inspection(_) => "검사 보고".into(),
    }
}
fn availability(value: &InspectionAvailability) -> String {
    match value {
        InspectionAvailability::Checking => "사용 불가(사전 판정 준비 중)".into(),
        InspectionAvailability::Available => "검사 요청 가능".into(),
        InspectionAvailability::Unavailable(error) => match error {
            InspectionUnavailable::Connection(snapshot) => {
                format!("사용 불가(연결): {:?}", snapshot.state)
            }
            InspectionUnavailable::Client(error) => {
                format!("사용 불가(도구·경로): {:?}", error.reason)
            }
            InspectionUnavailable::Source(error)
                if matches!(error.as_ref(), RunError::UnsavedChanges) =>
            {
                "저장하지 않은 편집 있음: 저장 후 검사".into()
            }
            InspectionUnavailable::Source(error)
                if matches!(error.as_ref(), RunError::ExternalChange(_)) =>
            {
                format!("사용 불가(바깥 변경): {error}")
            }
            InspectionUnavailable::Source(error) => format!("사용 불가(원천): {error}"),
            InspectionUnavailable::InProgress => "사용 불가(진행 중)".into(),
            InspectionUnavailable::NotTracked => "사용 불가(등록 안 됨)".into(),
            InspectionUnavailable::ServiceClosed => "사용 불가(서비스 닫힘)".into(),
        },
    }
}
fn availability_details(value: &InspectionAvailability, expanded: bool, rows: &mut Vec<Row>) {
    if let InspectionAvailability::Unavailable(error) = value {
        match error {
            InspectionUnavailable::Client(error) => {
                rows.push(Row::info(format!(
                    "요청 경로: {:?} · 작업공간: {:?}",
                    error.requested_path, error.workspace
                )));
                rows.push(Row::info(if error.tool_list.is_some() {
                    "도구 목록 원문: 원문 펼치기로 확인"
                } else {
                    "도구 목록 제공 안 됨"
                }));
                if expanded && let Some(list) = &error.tool_list {
                    append_tool_pages(&list.pages, rows);
                    for tool in &list.tools {
                        append_raw("도구 원문", tool.get(), rows);
                    }
                }
            }
            InspectionUnavailable::Connection(snapshot) if expanded => {
                rows.push(Row::info(format!("연결 관찰: {snapshot:?}")));
            }
            _ => {}
        }
    }
}

fn append_tool_pages(pages: &[InspectionMessage], rows: &mut Vec<Row>) {
    for page in pages {
        append_raw("도구 목록 원문", page.raw(), rows);
    }
}

fn link_label(
    links: &InspectionLinks,
    link: Option<&RowLink>,
    index: usize,
    ready: bool,
) -> (String, Action) {
    match link {
        Some(RowLink::Lookup(Ok(IndexedRowLookup::Exact { row, .. }))) => {
            let (text, action) = source_row(links, *row, ready);
            (format!("정확 · {text}"), action)
        }
        Some(RowLink::SourceLine {
            row,
            different,
            unavailable,
        }) => {
            let (text, action) = source_row(links, *row, ready);
            (
                format!(
                    "정확(P4 줄 번호) · {text} · 글자 다름 {different:?} · 읽지 못함 {unavailable:?}"
                ),
                action,
            )
        }
        Some(RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { candidates, .. }))) => (
            format!("모호 · 후보 {}개: 고르면 후보 목록 표시", candidates.len()),
            Action::Candidates(index),
        ),
        Some(RowLink::Lookup(Ok(IndexedRowLookup::SlotOnly { slot, rows }))) => (
            format!(
                "슬롯까지 · TC# {} / Sequence {} · {}개 행: 고르면 검사 당시 원문 표시",
                slot.tc,
                slot.sequence,
                rows.len()
            ),
            if ready && links.source.current_state == CurrentDocument::SameBytes {
                Action::Select(SelectionTarget::Slot(*slot))
            } else {
                Action::None
            },
        ),
        Some(RowLink::Lookup(Ok(IndexedRowLookup::NotFound))) => {
            ("없음: 맞는 위치 없음".into(), Action::None)
        }
        Some(RowLink::Lookup(Err(error))) => {
            let detail = match error {
                IndexedLookupError::Incomplete { unresolved, .. } => format!(
                    "부분 관찰 · 미확정 {}개: 고르면 원문과 이유 표시",
                    unresolved.len()
                ),
                other => format!("{other:?}"),
            };
            (format!("읽지 못함: {detail}"), Action::None)
        }
        Some(RowLink::Unlinked(reason)) => (
            match reason {
                Unlinked::TextDiagnostic => "위치 없음(문자열 오류)".into(),
                Unlinked::LocationMissing => "위치 없음(TC#·Sequence 제공 안 됨)".into(),
                Unlinked::InvalidSource(error) => format!("읽지 못함: {error:?}"),
                other => format!("연결 안 됨(P4 실패): {other:?}"),
            },
            Action::None,
        ),
        None => ("연결 준비 중".into(), Action::None),
    }
}
fn source_row(links: &InspectionLinks, id: RowId, ready: bool) -> (String, Action) {
    match links.source.row(id) {
        Some(row) => (
            format!("줄 {} · 고르면 검사 당시 원문 표시", row.physical_line),
            if ready && links.source.current_state == CurrentDocument::SameBytes {
                row.current_row
                    .map_or(Action::None, |id| Action::Select(SelectionTarget::Row(id)))
            } else {
                Action::None
            },
        ),
        None => ("행 원문 제공 안 됨".into(), Action::None),
    }
}
// Raw bytes are never parsed/reformatted here. View segments preserve every
// Unicode scalar, including newline characters, and can be joined losslessly.
fn append_raw(title: &str, raw: &str, rows: &mut Vec<Row>) {
    rows.push(Row::info(title.to_owned()));
    let mut begin = 0;
    let mut count = 0;
    for (offset, ch) in raw.char_indices() {
        count += 1;
        if ch == '\n' || count == 120 {
            let end = offset + ch.len_utf8();
            rows.push(Row::info(raw[begin..end].to_owned()));
            begin = end;
            count = 0;
        }
    }
    if begin < raw.len() {
        rows.push(Row::info(raw[begin..].to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expanded_raw_preserves_unicode_newlines_spacing_and_tokens() {
        let raw = format!(
            "  {{\"fake\":1e-999,\"한글\":\"{}\"}}\r\n\n",
            "한글🙂".repeat(100)
        );
        let mut rows = Vec::new();
        append_raw("원문", &raw, &mut rows);
        assert_eq!(
            rows[1..]
                .iter()
                .map(|r| r.text.as_ref())
                .collect::<String>(),
            raw
        );
        assert!(rows[1..].iter().all(|r| r.text.chars().count() <= 120));
    }

    #[test]
    fn expanded_tool_pages_keep_page_order_and_unknown_fields() {
        let pages = [
            br#"{"jsonrpc":"2.0","id":1,"result":{"tools":[],"fake_unknown":"first"}}"#.as_slice(),
            br#"{"jsonrpc":"2.0","id":2,"result":{"tools":[],"fake_unknown":"second"}}"#.as_slice(),
        ];
        let messages = pages.map(|bytes| match InspectionMessage::parse(bytes) {
            Ok(message) => message,
            Err(error) => panic!("fixture: {error}"),
        });
        let mut rows = Vec::new();
        append_tool_pages(&messages, &mut rows);
        assert_eq!(rows[0].text, "도구 목록 원문");
        assert_eq!(rows[1].text.as_bytes(), pages[0]);
        assert_eq!(rows[2].text, "도구 목록 원문");
        assert_eq!(rows[3].text.as_bytes(), pages[1]);
    }
}
