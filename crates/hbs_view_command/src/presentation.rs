//! Prepared off the foreground. No KB interpretation or catalog-derived validation.
use gpui::SharedString;
use hbs_catalog::{CommandMatch, Coverage, Evidence, Knowledge, Lookup, NameSource};
use hbs_doc::{Column, Document, Input, LookupUncertainty, Row};
use hbs_project::{
    knowledge::{CardFailure, CardResult, KnowledgeState, KnowledgeSupplySnapshot},
    selection::{Presence, SelectionSnapshot, SelectionTarget},
    service::DocumentSnapshot,
};
use std::sync::Arc;

pub(crate) const SELECT_ROW: &str = "행을 고르면 그 명령을 보입니다";
pub(crate) const PARTIAL: &str = "부분: 이어 읽는 방법이 정해지지 않아 더 읽지 않았음(Q-05)";
pub(crate) const COMPLETE: &str =
    "전부: 이어 읽기 키가 없음. 명령 설명의 완전성을 확인한 것은 아님";

#[derive(Clone, Debug)]
pub(crate) struct DisplayRow {
    pub text: SharedString,
    pub beside: Option<SharedString>,
    pub content: bool,
}
impl DisplayRow {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            beside: None,
            content: false,
        }
    }
}

#[derive(Default)]
pub(crate) struct CommandData {
    pub rows: Arc<Vec<DisplayRow>>,
    pub banner: SharedString,
    pub input: Option<Arc<str>>,
    pub index: Option<usize>,
    pub card_reason: SharedString,
}

fn evidence(evidence: &Evidence) -> String {
    match evidence {
        Evidence::Confirmed => "알려짐".into(),
        Evidence::Unverified(basis) => format!(
            "연동 미검증 ({})",
            basis
                .contracts()
                .map(|id| id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}
fn field<T>(name: &str, value: &Knowledge<T>, show: impl FnOnce(&T) -> String) -> DisplayRow {
    DisplayRow::new(match value {
        Knowledge::NotProvided => format!("{name}: 제공 안 됨"),
        Knowledge::Provided {
            value,
            evidence: basis,
        } => format!("{name}: {} · {}", show(value), evidence(basis)),
    })
}
fn text_value(value: &str) -> String {
    if value.is_empty() {
        "빈 문자열 (길이 0)".into()
    } else {
        value.into()
    }
}
fn list<T>(name: &str, value: &Knowledge<Vec<T>>, show: impl Fn(&T) -> String) -> Vec<DisplayRow> {
    match value {
        Knowledge::NotProvided => vec![DisplayRow::new(format!("{name}: 제공 안 됨"))],
        Knowledge::Provided {
            value,
            evidence: basis,
        } if value.is_empty() => vec![DisplayRow::new(format!(
            "{name}: 빈 목록 (0개) · {}",
            evidence(basis)
        ))],
        Knowledge::Provided {
            value,
            evidence: basis,
        } => value
            .iter()
            .map(|v| DisplayRow::new(format!("{name}: {} · {}", show(v), evidence(basis))))
            .collect(),
    }
}

fn supplied_names(found: &CommandMatch<'_>, rows: &mut Vec<DisplayRow>) {
    rows.push(DisplayRow::new(format!(
        "명령 이름: {} · {}",
        text_value(&found.command.name),
        evidence(&found.command.name_evidence)
    )));
    for name in &found.names {
        rows.push(DisplayRow::new(format!(
            "일치한 {}: {} · {}",
            match name.source {
                NameSource::Name => "이름",
                NameSource::Alias(_) => "alias",
            },
            text_value(name.spelling),
            evidence(name.evidence)
        )));
    }
    rows.push(DisplayRow::new(format!(
        "이름 비교: {}",
        evidence(&found.matching_evidence)
    )));
}

fn params(doc: &Document, row: &Row) -> Vec<DisplayRow> {
    let mut rows = Vec::new();
    let raw = row
        .cell(Column::Params)
        .and_then(|cell| doc.text(cell.span()))
        .unwrap_or("원문 칸 없음");
    rows.push(DisplayRow::new(format!(
        "행 Params 원문: {}",
        text_value(raw)
    )));
    match &row.params.input {
        Input::Unresolved(reason) => {
            rows.push(DisplayRow::new(format!("Params 미확정: {reason:?}")))
        }
        Input::Empty => rows.push(DisplayRow::new("Params: 빈 입력")),
        Input::DashAsEmpty => rows.push(DisplayRow::new("Params: 대시 입력 (-)")),
        Input::Value(_) => {}
    }
    for pair in &row.params.pairs {
        let key = pair
            .key_span
            .and_then(|span| doc.text(span))
            .unwrap_or("키 미확정");
        let value = pair
            .value_span
            .and_then(|span| doc.text(span))
            .unwrap_or("값 미확정");
        rows.push(DisplayRow::new(format!("행 Params 쌍: {key} = {value}")));
        if let Input::Unresolved(reason) = &pair.value {
            rows.push(DisplayRow::new(format!("Params 값 미확정: {reason:?}")));
        }
    }
    rows.push(DisplayRow::new(format!(
        "Params 읽기: 연동 미검증 ({})",
        row.params
            .assumptions
            .iter()
            .map(|a| a.contract_id())
            .collect::<Vec<_>>()
            .join(", ")
    )));
    rows
}

fn command_fields(found: &CommandMatch<'_>, doc: &Document, row: &Row, rows: &mut Vec<DisplayRow>) {
    let command = found.command;
    supplied_names(found, rows);
    rows.extend(list("aliases", &command.aliases, |s| text_value(s)));
    let keys = list("허용 Params 키", &command.allowed_params, |s| {
        text_value(s)
    });
    let pairs = params(doc, row);
    for index in 0..keys.len().max(pairs.len()) {
        rows.push(DisplayRow {
            text: keys
                .get(index)
                .map_or_else(|| SharedString::from(""), |r| r.text.clone()),
            beside: pairs.get(index).map(|r| r.text.clone()),
            content: false,
        });
    }
    rows.push(DisplayRow::new(
        "허용 키 목록의 완전성·값 타입·단위·조건부 입력은 미확정 (문서 04 §1, CAT-5)",
    ));
    for (name, value) in [
        ("lifecycle.role", &command.lifecycle.role),
        ("lifecycle.family", &command.lifecycle.family),
        ("lifecycle.context_param", &command.lifecycle.context_param),
        ("effect", &command.effect),
    ] {
        rows.push(field(name, value, |s| text_value(s)));
    }
    rows.push(field(
        "분류 (제공 안 됨이면 미확정)",
        &command.kind,
        |v| match v {
            hbs_catalog::CommandKind::Action => "Action".into(),
            hbs_catalog::CommandKind::Expect => "Expect".into(),
            hbs_catalog::CommandKind::Wait => "Wait".into(),
            hbs_catalog::CommandKind::Other(raw) => format!("이 버전이 모르는 값: {raw}"),
        },
    ));
    rows.push(field("대기 성격", &command.wait_behavior, |v| match v {
        hbs_catalog::WaitBehavior::Direct => "직접 대기".into(),
        hbs_catalog::WaitBehavior::Conditional { timeout_param } => {
            format!("조건 대기 · 최대 대기 키: {timeout_param}")
        }
        hbs_catalog::WaitBehavior::Other(raw) => format!("이 버전이 모르는 값: {raw}"),
    }));
    rows.extend(list("역할", &command.roles, |v| match v {
        hbs_catalog::CommandRole::ResourceStart => "지속 자원 시작".into(),
        hbs_catalog::CommandRole::ResourceStop => "지속 자원 끝".into(),
        hbs_catalog::CommandRole::ContextDefinition => "context 정함".into(),
        hbs_catalog::CommandRole::ContextReference => "context 참조".into(),
        hbs_catalog::CommandRole::Other(raw) => format!("이 버전이 모르는 값: {raw}"),
    }));
    rows.push(field("증거 종류", &command.evidence_kind, |v| match v {
        hbs_catalog::EvidenceKind::ReceptionWindow => "수신 구간".into(),
        hbs_catalog::EvidenceKind::StateCapture => "상태 확보".into(),
        hbs_catalog::EvidenceKind::StoredResult => "저장 결과 검사".into(),
        hbs_catalog::EvidenceKind::Other(raw) => format!("이 버전이 모르는 값: {raw}"),
    }));
}

pub(crate) fn command_data(
    document: Option<DocumentSnapshot>,
    selection: Option<SelectionSnapshot>,
    supply: KnowledgeSupplySnapshot,
) -> CommandData {
    let mut rows = Vec::new();
    let mut data = CommandData {
        banner: "명령 설명".into(),
        card_reason: SELECT_ROW.into(),
        ..Default::default()
    };
    let state = match &supply.state {
        KnowledgeState::Absent => {
            if supply.has_project {
                "명령 지식 없음 (조회 전)".into()
            } else {
                "명령 지식 없음 (프로젝트 없음)".into()
            }
        }
        KnowledgeState::Unavailable { reason, .. } => format!("명령 지식 사용 불가: {reason}"),
        KnowledgeState::Querying => {
            if supply.loaded.is_some() {
                "명령 지식 다시 불러오는 중 · 낡음".into()
            } else {
                "명령 지식 조회 중".into()
            }
        }
        KnowledgeState::Failed => format!(
            "명령 지식 실패: {}",
            supply
                .failure
                .as_ref()
                .map_or("원인 제공 안 됨", |f| f.description.as_str())
        ),
        KnowledgeState::Loaded => {
            if supply
                .loaded
                .as_ref()
                .is_some_and(|k| k.catalog.commands().is_empty())
            {
                "빈 명령 지식 (불러옴, 명령 0개)".into()
            } else {
                "명령 지식 불러옴".into()
            }
        }
    };
    rows.push(DisplayRow::new(state));
    for label in ["프로필", "명령의 출처 (기본·플러그인)"] {
        rows.push(DisplayRow::new(format!(
            "{label}: {}",
            supply.profile.description()
        )));
    }
    if let Some(loaded) = &supply.loaded {
        rows.push(DisplayRow::new(format!(
            "지식의 출처: {}",
            loaded.source.executable.display()
        )));
        data.banner = match &loaded.surrogate {
            Some(scenario) => format!("명령 설명 · 대역 {scenario} · 연동 미검증").into(),
            None => "명령 설명 · 연동 미검증".into(),
        };
        for (name, value) in [
            ("runner 판", &loaded.catalog.versions().runner),
            ("catalog 판", &loaded.catalog.versions().catalog),
            ("KB 판", &loaded.catalog.versions().kb),
        ] {
            rows.push(field(name, value, |s| text_value(s)));
        }
    }
    let reason: SharedString = (|| {
        let Some(selection) = selection else {
            return SELECT_ROW.into();
        };
        let SelectionTarget::Row(id) = selection.target else {
            return SELECT_ROW.into();
        };
        let Some(document) = document else {
            return "보이는 문서 없음".into();
        };
        if selection.origin.document_id() != document.stamp.document_id()
            || selection.origin.editor_id() != document.stamp.editor_id()
        {
            return "고른 행은 다른 문서 또는 이전 편집 세대의 선택입니다".into();
        }
        if selection.stamp != document.stamp {
            return "선택의 현재 revision 확인 중".into();
        }
        match selection.presence {
            Presence::Checking => return "고른 행의 존재 확인 중".into(),
            Presence::Missing => return "고른 행이 현재 문서에 없음".into(),
            Presence::Present => {}
        }
        let Some(row) = document.document.row(id) else {
            return "고른 행이 현재 문서에 없음".into();
        };
        let input = match row.command_name() {
            Ok(input) => input,
            Err(reason) => {
                rows.push(DisplayRow::new(format!(
                    "행 원문: {}",
                    document.document.text(row.span).unwrap_or("원문 없음")
                )));
                return format!(
                    "명령 칸을 읽지 못함: {}",
                    match reason {
                        LookupUncertainty::Empty => "빈 입력".into(),
                        LookupUncertainty::DashAsEmpty => "대시 입력 (-)".into(),
                        LookupUncertainty::Unavailable => "명령 칸을 확정할 수 없음".into(),
                        LookupUncertainty::Unresolved(reason) => format!("미확정 ({reason:?})"),
                    }
                )
                .into();
            }
        };
        rows.push(DisplayRow::new(format!("행의 명령 칸: {input}")));
        let Some(loaded) = &supply.loaded else {
            return "사용 불가: 불러온 지식 없음".into();
        };
        if loaded.catalog.commands().is_empty() {
            return "빈 명령 지식 (명령 0개)".into();
        }
        match loaded.catalog.lookup(input) {
            Lookup::Missing => {
                "이 명령 지식에 없음. 설치본이 그 명령을 모른다는 뜻은 아닙니다".into()
            }
            Lookup::Ambiguous(candidates) => {
                for found in candidates {
                    supplied_names(&found, &mut rows);
                }
                "모호: 후보 명령 전부를 표시함. 한 명령을 고르지 않았음".into()
            }
            Lookup::Unique(found) => {
                command_fields(&found, &document.document, row, &mut rows);
                data.input = Some(Arc::from(input));
                data.index = Some(found.command_index);
                "명령 정보: 유일하게 일치함".into()
            }
        }
    })();
    rows.push(DisplayRow::new(reason.clone()));
    data.card_reason = reason;
    data.rows = Arc::new(rows);
    data
}

/// Keep physical endings in each tooltip string, including CRLF and lone CR.
/// Concatenating the content rows reproduces the original body byte-for-byte.
fn physical_lines(body: &str) -> Vec<DisplayRow> {
    if body.is_empty() {
        return vec![DisplayRow::new("본문: 빈 문자열 (길이 0)")];
    }
    let bytes = body.as_bytes();
    let mut rows = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' || bytes[i] == b'\n' {
            if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            i += 1;
            rows.push(DisplayRow {
                text: body[start..i].to_owned().into(),
                beside: None,
                content: true,
            });
            start = i;
        } else {
            i += 1;
        }
    }
    if start < body.len() {
        rows.push(DisplayRow {
            text: body[start..].to_owned().into(),
            beside: None,
            content: true,
        });
    }
    rows
}

pub(crate) fn card_rows(result: &CardResult) -> Arc<Vec<DisplayRow>> {
    let mut rows = vec![DisplayRow::new(format!("요청 id: {}", result.requested_id))];
    match &result.outcome {
        Err(failure) => match failure {
            CardFailure::BackendUnsupported => rows.push(DisplayRow::new(
                "카드 실패: 주입 backend에 카드 조회 구현 없음 (BackendUnsupported)",
            )),
            CardFailure::UnexpectedReply => rows.push(DisplayRow::new(
                "카드 실패: 다른 종류 응답 (UnexpectedReply)",
            )),
            CardFailure::Query(error) => {
                rows.push(DisplayRow::new(format!("카드 실패 종류: {:?}", error.kind)));
                rows.push(DisplayRow::new(format!("카드 실패 원인: {error}")));
                for (name, excerpt) in [
                    ("stdout 원문", &error.diagnostics.stdout),
                    ("stderr 원문", &error.diagnostics.stderr),
                ] {
                    rows.push(DisplayRow::new(match excerpt {
                        None => format!("{name}: 제공 안 됨"),
                        Some(excerpt) => format!(
                            "{name}: {}{}",
                            match std::str::from_utf8(&excerpt.bytes) {
                                Ok(s) => s.to_owned(),
                                Err(_) =>
                                    format!("UTF-8 아님 · 원문 바이트 {:02x?}", excerpt.bytes),
                            },
                            if excerpt.truncated {
                                " [발췌 잘림]"
                            } else {
                                ""
                            }
                        ),
                    }));
                }
            }
        },
        Ok(reply) => {
            rows.push(field("응답 id", &reply.card.id, |s| text_value(s)));
            rows.push(DisplayRow::new(format!(
                "KB 본문: {}",
                evidence(&reply.evidence)
            )));
            rows.push(field(
                "읽은 범위",
                &reply.card.coverage,
                |coverage| match coverage {
                    Coverage::Complete => COMPLETE.into(),
                    Coverage::Partial => PARTIAL.into(),
                },
            ));
            for (name, token) in [
                ("next_part", &reply.continuation.next_part),
                ("next_offset", &reply.continuation.next_offset),
            ] {
                if let Some(token) = token {
                    rows.push(DisplayRow::new(format!("{name} 원문: {}", token.as_str())));
                }
            }
            rows.extend(list(
                "출처 식별자 (파일 링크 아님)",
                &reply.card.sources,
                |s| text_value(s),
            ));
            rows.extend(physical_lines(&reply.card.body));
        }
    }
    rows.push(DisplayRow::new(
        "카드 id 규칙·응답 형식: 연동 미검증 (HC-162, HC-203)",
    ));
    Arc::new(rows)
}
