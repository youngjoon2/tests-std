// Hand-authored wire expectations from interface §3-4 and MCP lifecycle/tools.
pub const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"fake-client","version":"fake-version"}}}"#;
pub const READY: &str = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
pub const SEARCH: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"studio_knowledge_search","arguments":{"query":"fake-a"}}}"#;
pub const SEARCH_PAYLOAD: &str = r#"{"surrogate":{"status":"declared","scenario":"fake-knowledge"},"status":"ok","matches":[{"index":0,"name":"FakeAlpha","name_evidence":{"status":"confirmed"}}],"total":1,"truncated":false,"matching_evidence":{"status":"unverified","contracts":["HC-188"]}}"#;
pub const VERSIONS: &str = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"studio_knowledge_versions","arguments":{}}}"#;
pub const VERSIONS_PAYLOAD: &str = r#"{"surrogate":{"status":"declared","scenario":"fake-knowledge"},"status":"ok","versions":{"runner":{"status":"known","value":"fake-runner","evidence":{"status":"confirmed"}},"catalog":{"status":"not_provided"},"kb":{"status":"unverified","value":"","evidence":{"status":"unverified","contracts":["HC-161","HC-004","HC-161"]}}}}"#;
pub const LIST: &str = r#"{"jsonrpc":"2.0","id":4,"method":"tools/list"}"#;
pub const TOOLS: &str = r#"[{"name":"studio_knowledge_search","description":"Read name/alias matches in snapshot order. not_provided means 제공 안 됨; unverified means 미검증. Never infer command semantics.","inputSchema":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}},{"name":"studio_knowledge_command","description":"Read complete supplied knowledge by exact name/alias or snapshot index. Ambiguous names return candidates; no winner is chosen.","inputSchema":{"type":"object","properties":{"name":{"type":"string"},"index":{"type":"integer","minimum":0}},"oneOf":[{"required":["name"]},{"required":["index"]}],"additionalProperties":false}},{"name":"studio_knowledge_versions","description":"Read runner, catalog and KB identifiers with their independent knowledge states. No compatibility inference.","inputSchema":{"type":"object","additionalProperties":false}}]"#;
pub fn initialized(revision: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":1,"result":{{"protocolVersion":"{revision}","capabilities":{{"tools":{{}}}},"serverInfo":{{"name":"hbs_knowledge_mcp","version":"0.1.0"}},"instructions":"Read-only Studio snapshot. not_provided = 제공 안 됨; unverified = 미검증. Surrogate not_declared does not prove a real runner. Actual agent integration: 연동 미검증."}}}}"#
    )
}
pub fn tool_result(id: &str, payload: &str, is_error: bool) -> String {
    let quoted = serde_json::to_string(payload).unwrap();
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"result":{{"content":[{{"type":"text","text":{quoted}}}],"isError":{is_error}}}}}"#
    )
}
pub fn listed() -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":4,"result":{{"tools":{TOOLS},"_meta":{{"surrogate":{{"status":"declared","scenario":"fake-knowledge"}}}}}}}}"#
    )
}
