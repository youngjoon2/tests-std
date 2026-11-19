use crate::{
    details::{self, Action, Command, ItemKey, ViewState},
    labels,
};
use gpui::SharedString;
use hbs_project::conversation::{acp::*, *};
use std::sync::Arc;

// ST-3: a display fragment is at most 80 scalars, for the fixed-height kit list.
// This is not a payload limit: all fragments remain in order; tooltips expose
// fragments clipped by a narrow viewport. Pages are never concatenated.
const ROW_SCALARS: usize = 80;
const RAW_PREVIEW_SCALARS: usize = 160;

#[derive(Clone)]
pub(crate) struct Choice {
    pub turn: TurnId,
    pub token: PermissionToken,
    pub decision: Decision,
    pub selectable: bool,
}
#[derive(Clone)]
pub(crate) struct Row {
    pub text: SharedString,
    pub choice: Option<Choice>,
    pub action: Option<Action>,
    pub raw: bool,
}
impl Row {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            choice: None,
            action: None,
            raw: false,
        }
    }
}
#[derive(Default)]
pub(crate) struct Prepared {
    pub rows: Vec<Row>,
    pub usage: SharedString,
}
pub(crate) fn fragments(text: &str, rows: &mut Vec<Row>) {
    let mut start = 0;
    let mut count = 0;
    for (at, ch) in text.char_indices() {
        count += 1;
        if ch == '\n' || count == ROW_SCALARS {
            let end = at + ch.len_utf8();
            rows.push(Row::text(text[start..end].to_owned()));
            start = end;
            count = 0;
        }
    }
    if start < text.len() {
        rows.push(Row::text(text[start..].to_owned()));
    }
}
fn pages(text: &TextPages, rows: &mut Vec<Row>) {
    for page in &text.pages {
        fragments(page, rows);
    }
}
pub(crate) fn attachment(info: &AttachmentInfo) -> String {
    let scope = match &info.scope {
        PromptScope::WholeDocument => "문서 전체".into(),
        PromptScope::Selected(items) => items
            .iter()
            .map(scope_item_description)
            .collect::<Vec<_>>()
            .join(", "),
    };
    format!(
        "{} · 기준 revision {} · {scope}",
        info.name,
        info.stamp.revision()
    )
}
#[cfg(test)]
pub(crate) fn prepare(snapshot: &ConversationSnapshot) -> Prepared {
    prepare_view(snapshot, &ViewState::default())
}
pub(crate) fn prepare_view(snapshot: &ConversationSnapshot, view: &ViewState) -> Prepared {
    let mut result = Prepared {
        usage: usage(snapshot.display.usage.as_deref()).into(),
        ..Default::default()
    };
    if let Some(detail) = &view.detail {
        result.rows = details::detail_rows(detail);
        return result;
    }
    if snapshot.dropped_turns > 0 {
        result.rows.push(Row::text(format!(
            "앞부분 잘림 · 완료 턴 {}개",
            snapshot.dropped_turns
        )));
    }
    append(
        &snapshot.display.outside_turn,
        None,
        snapshot.active.as_ref(),
        view,
        &mut result.rows,
    );
    for (id, transcript) in &snapshot.display.turns {
        result.rows.push(Row::text(format!("턴 {}", id.0)));
        append(
            transcript,
            Some(*id),
            snapshot.active.as_ref(),
            view,
            &mut result.rows,
        );
        if let Some(active) = snapshot.active.as_ref().filter(|a| a.id == *id) {
            for permission in &active.pending_permissions {
                if !transcript.items.iter().any(|item| matches!(&item.content, TranscriptContent::Tool(tool) if tool.permissions.iter().any(|p| p.permission.token == permission.token))) {
                    result.rows.push(Row::text(format!("도구 {} · 앞선 카드 기록 잘림 · 현재 권한 요청", permission.tool_call_id)));
                    if let Some(title) = &permission.title { fragments(&format!("제목 · 에이전트가 쓴 글: {title}"), &mut result.rows); }
                    permission_rows(permission, Some(active), &mut result.rows);
                }
            }
        }
    }
    result
}
fn speaker(value: Speaker) -> &'static str {
    match value {
        Speaker::User => "에이전트가 보고한 사용자 글",
        Speaker::Agent => "에이전트",
        Speaker::Thought => "에이전트 생각",
    }
}
fn append(
    transcript: &Transcript,
    turn: Option<TurnId>,
    active: Option<&ActiveTurn>,
    view: &ViewState,
    rows: &mut Vec<Row>,
) {
    for item in &transcript.items {
        let key = (turn, item.id);
        match &item.content {
            TranscriptContent::User { text, attachments } => {
                rows.push(Row::text("사용자 · 보낸 글"));
                pages(text, rows);
                for info in attachments.iter() {
                    fragments(
                        view.names
                            .get(&info.id)
                            .map_or("사용자 문서 경로 제공 안 됨", |name| {
                                name.as_ref()
                            }),
                        rows,
                    );
                    rows.push(Row::text(format!(
                        "{} · 기준 revision {}",
                        info.name,
                        info.stamp.revision()
                    )));
                    match &info.scope {
                        PromptScope::WholeDocument => rows.push(Row::text("문서 전체")),
                        PromptScope::Selected(items) => {
                            for item in items {
                                rows.push(Row::text(scope_item_description(item)));
                            }
                        }
                    }
                }
            }
            TranscriptContent::Text {
                speaker: who,
                text,
                source,
                ..
            } => {
                rows.push(Row::text(speaker(*who)));
                pages(text, rows);
                details::source(key, "최근 글 조각", source, rows);
            }
            TranscriptContent::Content {
                speaker: who,
                block,
                source,
                ..
            } => {
                let kind = match block.as_ref() {
                    ContentBlock::Text(_) => "text",
                    ContentBlock::Other { kind, .. } => kind,
                };
                rows.push(Row::text(format!(
                    "{} · 콘텐츠 {kind} · 상세 보기 미지원",
                    speaker(*who)
                )));
                details::source(key, "콘텐츠", source, rows);
            }
            TranscriptContent::Tool(tool) => tool_rows(tool, key, active, view, rows),
            TranscriptContent::Plan { entries, source } => {
                rows.push(Row::text("에이전트 계획"));
                for entry in entries.iter() {
                    rows.push(Row::text(format!(
                        "상태 {} · 우선순위 {}",
                        entry.status, entry.priority
                    )));
                    fragments(&entry.content, rows);
                }
                details::source(key, "계획", source, rows);
            }
            TranscriptContent::Notice { notice, source } => {
                let severity = match &notice.severity {
                    Severity::Info => "info · 정보",
                    Severity::Warning => "warning · 주의",
                    Severity::Error => "error · 오류",
                    Severity::Unknown(raw) => raw,
                };
                rows.push(Row::text(format!("알림 · {severity}")));
                if matches!(notice.severity, Severity::Unknown(_)) {
                    rows.push(Row::text("이 버전이 모르는 값"));
                }
                fragments(&notice.title, rows);
                if let Some(text) = &notice.description {
                    fragments(text, rows);
                }
                details::source(key, "알림", source, rows);
            }
            TranscriptContent::Raw(event) => {
                fragments(&raw_description(event), rows);
                details::source(key, "원문 사건", event, rows);
            }
            TranscriptContent::Result(result) => {
                rows.push(Row::text("턴 결과"));
                if result.closed {
                    rows.push(Row::text("닫기로 중단 · 턴 응답 제공 안 됨"));
                }
                if let Some(cancel) = &result.cancellation {
                    rows.push(Row::text(cancel.description()));
                }
                if result.cancellation_confirmed {
                    rows.push(Row::text("취소됨"));
                }
                match &result.report {
                    Some(Err(error)) => {
                        fragments(&format!("턴 실패: {}", error.description()), rows)
                    }
                    Some(Ok(report)) => {
                        if let Err(error) = &report.preparation {
                            fragments(
                                &format!("준비 실패: {}", workspace_error_description(error)),
                                rows,
                            );
                        }
                        if let Ok(preparation) = &report.preparation {
                            for document in &preparation.documents {
                                fragments(
                                    &format!(
                                        "{} · 준비 {}",
                                        document.name,
                                        document
                                            .result
                                            .as_ref()
                                            .map_or_else(resync_error_description, |_| "완료"
                                                .into())
                                    ),
                                    rows,
                                );
                            }
                            for retired in &preparation.retired {
                                fragments(
                                    &format!(
                                        "{} · 이전 첨부 정리 {}",
                                        retired.name,
                                        retired
                                            .result
                                            .as_ref()
                                            .map_or_else(resync_error_description, |_| {
                                                "완료(이미 없음 포함)".into()
                                            })
                                    ),
                                    rows,
                                );
                            }
                        }
                        match &report.prompt {
                            Some(Ok(value)) => fragments(&labels::stop(&value.stop_reason), rows),
                            Some(Err(error)) => fragments(
                                &format!("턴 응답 오류: {}", acp_error_description(error)),
                                rows,
                            ),
                            None => rows.push(Row::text("턴 응답 제공 안 됨")),
                        }
                        if let Some(Err(error)) = &report.collection {
                            fragments(
                                &format!("수집 실패: {}", workspace_error_description(error)),
                                rows,
                            );
                        }
                    }
                    None => {}
                }
            }
            TranscriptContent::Truncated(value) => rows.push(Row::text(format!(
                "앞부분 잘림 · 항목 {}개 · payload {}바이트 · 권한 기록 {}개",
                value.items, value.bytes, value.permissions
            ))),
        }
    }
}
fn tool_rows(
    tool: &ToolCard,
    key: ItemKey,
    active: Option<&ActiveTurn>,
    view: &ViewState,
    rows: &mut Vec<Row>,
) {
    rows.push(Row::text(format!("도구 {} · 에이전트 보고", tool.id)));
    rows.push(Row::text(tool.kind.as_ref().map_or_else(
        || "kind 제공 안 됨".into(),
        |v| labels::tool(&v.value),
    )));
    rows.push(Row::text(tool.status.as_ref().map_or_else(
        || "status 제공 안 됨".into(),
        |v| labels::status(&v.value),
    )));
    rows.push(Row::text("제목 · 에이전트가 쓴 글"));
    if let Some(title) = &tool.title {
        fragments(&title.value, rows);
    } else {
        rows.push(Row::text("제공 안 됨"));
    }
    let expanded = view.expanded.contains(&key);
    rows.push(details::action(
        "도구 상세 · 에이전트 보고",
        format!("{}-{}-tool", key.0.map_or(0, |id| id.0), key.1),
        if expanded { "접기" } else { "펼치기" },
        Command::Tool(key),
    ));
    if expanded {
        details::tool_detail(tool, key, rows);
    }
    for record in &tool.permissions {
        let permission = &record.permission;
        let pending = active.filter(|a| Some(a.id) == key.0).and_then(|a| {
            a.pending_permissions
                .iter()
                .find(|p| p.token == permission.token)
                .map(|_| a)
        });
        permission_rows(permission, pending, rows);
        fragments(&permission_summary(record), rows);
    }
}
fn permission_rows(permission: &Permission, pending: Option<&ActiveTurn>, rows: &mut Vec<Row>) {
    rows.push(Row::text(if pending.is_some() {
        "권한 · 확인 대기"
    } else {
        "권한 · 과거 기록"
    }));
    for option in &permission.options {
        let selectable = matches!(option.kind, OptionKind::AllowOnce | OptionKind::RejectOnce);
        let reason = match &option.kind {
            OptionKind::AllowAlways | OptionKind::RejectAlways => labels::ALWAYS_DISABLED,
            OptionKind::Unknown(_) => "이 버전이 모르는 값: 선택 불가",
            _ => {
                if pending.is_none() {
                    "현재 대기 요청 아님"
                } else {
                    ""
                }
            }
        };
        let text = format!(
            "{} · {}{}{}",
            option.name,
            labels::option(&option.kind),
            if reason.is_empty() { "" } else { " · " },
            reason
        );
        let choice = pending.map(|a| Choice {
            turn: a.id,
            token: permission.token,
            decision: Decision::Select(option.id.clone()),
            selectable,
        });
        rows.push(Row {
            text: text.into(),
            choice,
            action: None,
            raw: false,
        });
    }
    if let Some(active) = pending
        && !permission
            .options
            .iter()
            .any(|o| o.kind == OptionKind::RejectOnce)
    {
        rows.push(Row {
            text: "한 번 거절 · reject_once 제공 안 됨: 턴 취소 요청".into(),
            choice: Some(Choice {
                turn: active.id,
                token: permission.token,
                decision: Decision::Reject,
                selectable: true,
            }),
            action: None,
            raw: false,
        });
    }
}
pub(crate) fn usage(event: Option<&DisplayEvent>) -> String {
    match event.map(|e| &e.content) {
        None => "사용량: 제공 안 됨".into(),
        Some(DisplayContent::Usage(value)) => {
            let mut text = format!("사용량: {} / {}", value.used, value.size);
            if let Some(cost) = &value.cost {
                text.push_str(&format!(" · 비용 {} {}", cost.amount.get(), cost.currency));
            }
            text
        }
        Some(DisplayContent::Malformed(problem)) => format!("사용량 형태 오류 · {}", problem.field),
        _ => "사용량: 해석할 수 없는 보고".into(),
    }
}
fn preview(raw: &str) -> String {
    let mut chars = raw.chars();
    let mut text: String = chars.by_ref().take(RAW_PREVIEW_SCALARS).collect();
    if chars.next().is_some() {
        text.push_str("… (짧은 원문)");
    }
    text
}
fn raw_description(event: &DisplayEvent) -> String {
    let kind = match &event.content {
        DisplayContent::Raw(UpdateKind::Known(kind)) => {
            format!("원문 사건 · 알려진 갈래(상세 미지원) {kind}")
        }
        DisplayContent::Raw(UpdateKind::Unknown(kind)) => {
            format!("원문 사건 · 이 버전이 모르는 값 {kind}")
        }
        DisplayContent::Malformed(problem) => format!(
            "원문 사건 · 형태 오류 · {} · {}",
            problem.field,
            invalid_kind(&problem.kind)
        ),
        _ => "원문 사건".into(),
    };
    let raw = match event.event.as_ref() {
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
        } => preview(message.raw()),
        Event::Permission { permission, .. } => preview(permission.request.raw()),
        Event::Transport(_) => "전송 사건 · 원문 메시지 제공 안 됨".into(),
    };
    format!("{kind}\n{raw}")
}

fn invalid_kind(kind: &InvalidKind) -> String {
    match kind {
        InvalidKind::MissingField => "필수 필드 없음".into(),
        InvalidKind::WrongType => "필드 타입 오류".into(),
        InvalidKind::InvalidValue => "필드 값 오류".into(),
        InvalidKind::DuplicateKey { key } => format!("겹친 키: {key}"),
    }
}

pub(crate) fn snapshot_arc(service: &ConversationService) -> Arc<ConversationSnapshot> {
    Arc::new(service.snapshot().clone())
}
