use hbs_project::conversation::acp::{OptionKind, StopReason, ToolKind, ToolStatus};

// ACP v1 excerpts §4.2 (stop), §5 (tool kinds/status), §5.1 (options).
// Korean explanations are Studio wording, never a TC success verdict.
pub const STOP: &[(&str, &str)] = &[
    ("end_turn", "추가 도구 요청 없이 응답 종료"),
    ("max_tokens", "토큰 상한에 도달"),
    ("max_turn_requests", "한 턴의 모델 요청 상한 초과"),
    (
        "refusal",
        "에이전트가 계속하기를 거절함; 이번 사용자 글과 이후 내용은 다음 프롬프트에 포함되지 않음",
    ),
    ("cancelled", "에이전트가 보고한 턴 취소"),
];
pub const OPTION: &[(&str, &str)] = &[
    ("allow_once", "한 번 허용"),
    ("reject_once", "한 번 거절"),
    ("allow_always", "항상 허용"),
    ("reject_always", "항상 거절"),
];
pub const TOOL: &[(&str, &str)] = &[
    ("read", "읽기"),
    ("edit", "편집"),
    ("delete", "삭제"),
    ("move", "이동"),
    ("search", "검색"),
    ("execute", "실행"),
    ("think", "생각"),
    ("fetch", "가져오기"),
    ("switch_mode", "모드 변경"),
    ("other", "기타 도구"),
];
pub const STATUS: &[(&str, &str)] = &[
    ("pending", "시작 전 대기"),
    ("in_progress", "진행 중"),
    ("completed", "도구 완료 보고"),
    ("failed", "도구 실패 보고"),
];
pub const ALWAYS_DISABLED: &str = "에이전트 쪽에 기억되어 Studio가 보거나 되돌릴 수 없음";
fn pair(value: (&str, &str)) -> String {
    format!("{} · {}", value.0, value.1)
}
fn unknown(value: &str) -> String {
    format!("{value} · 이 버전이 모르는 값")
}
pub fn stop(value: &StopReason) -> String {
    pair(
        STOP[match value {
            StopReason::EndTurn => 0,
            StopReason::MaxTokens => 1,
            StopReason::MaxTurnRequests => 2,
            StopReason::Refusal => 3,
            StopReason::Cancelled => 4,
            StopReason::Unknown(raw) => return unknown(raw),
        }],
    )
}
pub fn option(value: &OptionKind) -> String {
    pair(
        OPTION[match value {
            OptionKind::AllowOnce => 0,
            OptionKind::RejectOnce => 1,
            OptionKind::AllowAlways => 2,
            OptionKind::RejectAlways => 3,
            OptionKind::Unknown(raw) => return unknown(raw),
        }],
    )
}
pub fn tool(value: &ToolKind) -> String {
    pair(
        TOOL[match value {
            ToolKind::Read => 0,
            ToolKind::Edit => 1,
            ToolKind::Delete => 2,
            ToolKind::Move => 3,
            ToolKind::Search => 4,
            ToolKind::Execute => 5,
            ToolKind::Think => 6,
            ToolKind::Fetch => 7,
            ToolKind::SwitchMode => 8,
            ToolKind::Other => 9,
            ToolKind::Unknown(raw) => return unknown(raw),
        }],
    )
}
pub fn status(value: &ToolStatus) -> String {
    pair(
        STATUS[match value {
            ToolStatus::Pending => 0,
            ToolStatus::InProgress => 1,
            ToolStatus::Completed => 2,
            ToolStatus::Failed => 3,
            ToolStatus::Unknown(raw) => return unknown(raw),
        }],
    )
}
