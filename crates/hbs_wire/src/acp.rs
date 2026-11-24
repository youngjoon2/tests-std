//! ACP v1 message bodies written by Studio (contract 42).
pub mod config;
pub mod names;
use serde_json::{Value, json};
/// claude-agent-acp v0.107.2 session/new extension (reference 4.5), checked against source only.
pub const CLAUDE_STRICT_META: &str = r#"{"claudeCode":{"options":{"strictMcpConfig":true}}}"#;
pub fn initialize() -> Value {
    json!({"protocolVersion":1,"clientCapabilities":{},"clientInfo":{"name":"hbstudio","version":"0.1.0"}})
}
pub fn variable(name: &str, value: &str) -> Value {
    json!({"name":name,"value":value})
}
pub fn server(name: &str, command: &str, args: &[&str], env: &[Value]) -> Value {
    json!({"name":name,"command":command,"args":args,"env":env})
}
pub fn failure(code: i32, message: &str) -> Value {
    json!({"code":code,"message":message})
}
pub fn prompt_text(text: &str) -> Value {
    json!({"type":"text","text":text})
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    MaxTurnRequests,
    Refusal,
    Cancelled,
    Unknown(String),
}
impl StopReason {
    /// The peer's spelling, including a value unknown to this client.
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndTurn => "end_turn",
            Self::MaxTokens => "max_tokens",
            Self::MaxTurnRequests => "max_turn_requests",
            Self::Refusal => "refusal",
            Self::Cancelled => "cancelled",
            Self::Unknown(raw) => raw,
        }
    }
}
pub fn stop_reason(name: String) -> StopReason {
    match name.as_str() {
        "end_turn" => StopReason::EndTurn,
        "max_tokens" => StopReason::MaxTokens,
        "max_turn_requests" => StopReason::MaxTurnRequests,
        "refusal" => StopReason::Refusal,
        "cancelled" => StopReason::Cancelled,
        _ => StopReason::Unknown(name),
    }
}
pub fn permission_reply(selected: Option<&str>) -> Value {
    match selected {
        Some(id) => json!({"outcome":{"outcome":"selected","optionId":id}}),
        None => json!({"outcome":{"outcome":"cancelled"}}),
    }
}
pub fn cancel(id: &str) -> Value {
    json!({"sessionId":id})
}

/// These serializers retain raw vendor metadata and prompt blocks, including numeric spelling.
pub fn new_session(
    cwd: &str,
    servers: &[Value],
    meta: Option<&serde_json::value::RawValue>,
) -> serde_json::Result<Box<serde_json::value::RawValue>> {
    #[derive(serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    struct NewSession<'a> {
        cwd: &'a str,
        mcp_servers: &'a [Value],
        #[serde(rename = "_meta", skip_serializing_if = "Option::is_none")]
        meta: Option<&'a serde_json::value::RawValue>,
    }
    serde_json::value::to_raw_value(&NewSession {
        cwd,
        mcp_servers: servers,
        meta,
    })
}
pub fn prompt(
    session: &str,
    blocks: &[Box<serde_json::value::RawValue>],
) -> serde_json::Result<Box<serde_json::value::RawValue>> {
    #[derive(serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Prompt<'a> {
        session_id: &'a str,
        prompt: &'a [Box<serde_json::value::RawValue>],
    }
    serde_json::value::to_raw_value(&Prompt {
        session_id: session,
        prompt: blocks,
    })
}
