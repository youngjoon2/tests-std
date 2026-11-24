//! ACP v1 message bodies written by Studio (contract 42).
pub mod config;
use serde_json::{Value, json};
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
