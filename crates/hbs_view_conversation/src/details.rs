//! Prepared off the render path. Raw fragments concatenate to the received text.
use crate::presentation::{Row, fragments};
use gpui::SharedString;
use hbs_project::{
    conversation::{acp::*, *},
    knowledge::LoadedKnowledge,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub(crate) type ItemKey = (Option<TurnId>, u64);
#[derive(Clone)]
pub(crate) enum Command {
    Tool(ItemKey),
    Raw(Arc<DisplayEvent>),
    Back,
}
#[derive(Clone)]
pub(crate) struct Action {
    pub key: String,
    pub label: SharedString,
    pub command: Command,
}
#[derive(Clone)]
pub(crate) enum Detail {
    Raw(Arc<DisplayEvent>),
    Knowledge(Option<Arc<LoadedKnowledge>>, bool),
}
#[derive(Clone, Default)]
pub(crate) struct ViewState {
    pub expanded: BTreeSet<ItemKey>,
    pub detail: Option<Detail>,
    // Attachment identity, never filename, binds labels to captured chips/history.
    pub names: BTreeMap<AttachmentId, SharedString>,
}
pub(crate) fn action(
    text: impl Into<SharedString>,
    key: String,
    label: &'static str,
    command: Command,
) -> Row {
    let mut row = Row::text(text);
    row.action = Some(Action {
        key,
        label: label.into(),
        command,
    });
    row
}
pub(crate) fn source(key: ItemKey, field: &str, event: &Arc<DisplayEvent>, rows: &mut Vec<Row>) {
    rows.push(action(
        format!("{field} · 출처 사건"),
        format!("{}-{}-{field}", key.0.map_or(0, |id| id.0), key.1),
        "원문 보기",
        Command::Raw(event.clone()),
    ));
}
pub(crate) fn raw(event: &DisplayEvent) -> Option<&str> {
    match event.event.as_ref() {
        Event::Update { message, .. }
        | Event::ForeignSession { message, .. }
        | Event::InvalidMessage { message, .. }
        | Event::PolicyError { message, .. }
        | Event::UnknownNotification(message)
        | Event::InactiveMessage(message)
        | Event::DuplicateRequest(message)
        | Event::RequestLimit(message)
        | Event::UnsupportedRequest {
            request: message, ..
        }
        | Event::InactivePermission {
            request: message, ..
        } => Some(message.raw()),
        Event::Permission { permission, .. } => Some(permission.request.raw()),
        Event::Transport(_) => None,
    }
}
pub(crate) fn detail_rows(detail: &Detail) -> Vec<Row> {
    let mut rows = vec![action(
        "상세 보기",
        "back".into(),
        "대화 기록으로",
        Command::Back,
    )];
    match detail {
        Detail::Raw(event) => {
            rows.push(Row::text("받은 원문 · 글자·공백·줄바꿈 그대로"));
            if let Some(raw) = raw(event) {
                let start = rows.len();
                fragments(raw, &mut rows);
                for row in &mut rows[start..] {
                    row.raw = true;
                }
            } else {
                rows.push(Row::text("전송 사건 · 원문 메시지 제공 안 됨"));
            }
        }
        Detail::Knowledge(knowledge, changed) => {
            rows.push(Row::text(if *changed {
                "열 때의 지식(지금 불러온 지식과 다름)"
            } else {
                "열 때의 지식"
            }));
            if let Some(knowledge) = knowledge {
                for text in [
                    format!("실행 파일: {}", knowledge.source.executable.display()),
                    format!("프로젝트 root: {}", knowledge.source.root.display()),
                    format!(
                        "기본 설치 위치: {}",
                        if knowledge.source.default_location {
                            "예"
                        } else {
                            "아니오 (설정 경로)"
                        }
                    ),
                    format!("프로필: {}", knowledge.source.profile.description()),
                    format!("명령 수: {}", knowledge.catalog.commands().len()),
                    knowledge.surrogate.as_ref().map_or_else(
                        || "대역 시나리오 제공 안 됨".into(),
                        |s| format!("대역 · {s}"),
                    ),
                ] {
                    fragments(&text, &mut rows);
                }
                if knowledge.contracts.is_empty() {
                    rows.push(Row::text("근거 계약 ID: 제공 안 됨"));
                }
                for contract in &knowledge.contracts {
                    rows.push(Row::text(format!("근거 계약 ID: {}", contract.id)));
                }
            } else {
                rows.push(Row::text("열 때의 지식: 제공 안 됨"));
            }
            for text in [
                "runner 판: 제공 안 됨",
                "catalog 판: 제공 안 됨",
                "KB 판: 제공 안 됨",
                "연동 미검증",
            ] {
                rows.push(Row::text(text));
            }
        }
    }
    rows
}
pub(crate) fn tool_detail(tool: &ToolCard, key: ItemKey, rows: &mut Vec<Row>) {
    rows.push(Row::text("도구 상세 · 모든 값은 에이전트 보고"));
    field_source("title", tool.title.as_ref(), key, rows);
    field_source("kind", tool.kind.as_ref(), key, rows);
    field_source("status", tool.status.as_ref(), key, rows);
    field_source("content", tool.content.as_ref(), key, rows);
    if let Some(content) = &tool.content {
        if content.value.is_empty() {
            rows.push(Row::text("content · 보고한 항목 없음"));
        }
        for value in content.value.iter() {
            match value {
                ToolContent::Content(ContentBlock::Text(text)) => {
                    rows.push(Row::text("글 · 에이전트 보고"));
                    fragments(text, rows);
                }
                ToolContent::Content(ContentBlock::Other { kind, raw }) => {
                    fragments(&format!("콘텐츠 {kind} · 원문"), rows);
                    fragments(raw.get(), rows);
                }
                ToolContent::Diff {
                    path,
                    old_text,
                    new_text,
                } => {
                    rows.push(Row::text(
                        "에이전트 보고 · 변경 제안 아님 · Studio가 적용하지 않음",
                    ));
                    fragments(&format!("diff 경로: {path}"), rows);
                    rows.push(Row::text("이전 글"));
                    match old_text {
                        OldText::NewFile => rows.push(Row::text("새 파일")),
                        OldText::Text(text) => fragments(text, rows),
                    }
                    rows.push(Row::text("새 글"));
                    fragments(new_text, rows);
                }
                ToolContent::Terminal { id } => {
                    fragments(&format!("터미널 {id} · 터미널 출력 제공 안 됨"), rows);
                }
                ToolContent::Unknown { kind, raw } => {
                    fragments(&format!("{kind} · 이 버전이 모르는 값"), rows);
                    fragments(raw.get(), rows);
                }
            }
        }
    }
    field_source("locations", tool.locations.as_ref(), key, rows);
    if let Some(locations) = &tool.locations {
        if locations.value.is_empty() {
            rows.push(Row::text("locations · 보고한 항목 없음"));
        }
        for location in locations.value.iter() {
            fragments(
                &format!(
                    "경로: {} · {}",
                    location.path,
                    location
                        .line
                        .map_or_else(|| "줄 제공 안 됨".into(), |line| format!("줄 {line}"))
                ),
                rows,
            );
        }
    }
}
fn field_source<T>(name: &str, field: Option<&Reported<T>>, key: ItemKey, rows: &mut Vec<Row>) {
    if let Some(field) = field {
        source(key, name, &field.source, rows);
    } else {
        rows.push(Row::text(format!(
            "{name} · 제공 안 됨 · 출처 사건 제공 안 됨"
        )));
    }
}
