//! MCP bodies for the read-only knowledge server. JSON-RPC identifiers are
//! forwarded from the parsed request as raw JSON so large integer ids survive.
use serde_json::{Map, Value, json, value::RawValue};

pub type Params = Map<String, Value>;

#[derive(Debug)]
pub struct Fault {
    pub code: i32,
    pub message: &'static str,
    pub detail: Value,
}
impl Fault {
    pub fn new(code: i32, message: &'static str) -> Self {
        Self {
            code,
            message,
            detail: Value::Null,
        }
    }
    pub fn detail(mut self, detail: Value) -> Self {
        self.detail = detail;
        self
    }
    /// Preserve the original, bounded JSON-RPC parser excerpt as bytes.
    pub fn with_excerpt(self, excerpt: &[u8]) -> Self {
        self.detail(json!({"excerpt":excerpt}))
    }
    pub fn invalid() -> Self {
        Self::new(-32602, "invalid_params")
    }
}

pub fn params(raw: Option<&RawValue>) -> Result<Params, Fault> {
    let Some(raw) = raw else {
        return Ok(Params::new());
    };
    crate::json::read(raw.get()).map_err(|error| match error {
        crate::WireError::DuplicateKey { key } => {
            Fault::new(-32011, "duplicate_key").detail(json!({"reason":key}))
        }
        _ => Fault::invalid(),
    })?;
    serde_json::from_str(raw.get()).map_err(|_| Fault::invalid())
}

fn only(map: &Params, keys: &[&str]) -> Result<(), Fault> {
    if map
        .keys()
        .any(|key| !keys.contains(&key.as_str()) && key != "_meta")
        || map.get("_meta").is_some_and(|v| !v.is_object())
    {
        return Err(Fault::invalid());
    }
    Ok(())
}
pub fn empty(params: &Params) -> Result<(), Fault> {
    only(params, &[])
}
fn string<'a>(p: &'a Params, key: &str) -> Result<&'a str, Fault> {
    p.get(key)
        .and_then(Value::as_str)
        .ok_or_else(Fault::invalid)
}

pub fn initialize(p: &Params) -> Result<Value, Fault> {
    let requested = string(p, "protocolVersion")?;
    if !p.get("capabilities").is_some_and(Value::is_object) {
        return Err(Fault::invalid());
    }
    let info = p
        .get("clientInfo")
        .and_then(Value::as_object)
        .ok_or_else(Fault::invalid)?;
    string(info, "name")?;
    string(info, "version")?;
    const SUPPORTED: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
    let revision = if SUPPORTED.contains(&requested) {
        requested
    } else {
        SUPPORTED[0]
    };
    Ok(
        json!({"protocolVersion":revision,"capabilities":{"tools":{}},
        "serverInfo":{"name":"hbs_knowledge_mcp","version":"0.1.0"},"instructions":"Read-only Studio knowledge for this conversation."}),
    )
}

pub fn tool_list() -> Value {
    let offset = json!({"type":"integer","minimum":0});
    let text = json!({"type":"string"});
    let mut tools = Vec::new();
    for (name, description, key, schema) in [
        (
            "knowledge_page",
            "Return a page of the conversation snapshot.",
            "offset",
            offset,
        ),
        (
            "check",
            "Check the supplied test text.",
            "text",
            text.clone(),
        ),
        ("plan", "Plan the supplied test text.", "text", text),
    ] {
        tools.push(json!({"name":name,"description":description,"inputSchema":{
            "type":"object","properties":{(key):schema},"required":[key],"additionalProperties":false}}));
    }
    json!({"tools":tools})
}

pub enum ToolCall<'a> {
    Page(usize),
    Check(&'a str),
    Plan(&'a str),
}

pub fn tool_call(params: &Params) -> Result<ToolCall<'_>, Fault> {
    only(params, &["name", "arguments"])?;
    let name = string(params, "name")?;
    let args = params
        .get("arguments")
        .and_then(Value::as_object)
        .ok_or_else(Fault::invalid)?;
    match name {
        "knowledge_page" if args.len() == 1 => args
            .get("offset")
            .and_then(Value::as_u64)
            .and_then(|offset| usize::try_from(offset).ok())
            .map(ToolCall::Page)
            .ok_or_else(Fault::invalid),
        "check" if args.len() == 1 => string(args, "text").map(ToolCall::Check),
        "plan" if args.len() == 1 => string(args, "text").map(ToolCall::Plan),
        "knowledge_page" | "check" | "plan" => Err(Fault::invalid()),
        _ => Err(Fault::new(-32602, "unknown_tool").detail(json!(name))),
    }
}

pub fn content(text: String) -> Value {
    json!({"content":[{"type":"text","text":text}],"isError":false})
}
pub fn tool_error(code: &str, detail: Value) -> Value {
    let text = json!({"reason":code,"detail":detail}).to_string();
    json!({"content":[{"type":"text","text":text}],"isError":true})
}
pub fn success(id: &RawValue, body: &Value) -> String {
    let id = id.get();
    format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{body}}}"#)
}
pub fn failure(id: Option<&RawValue>, fault: Fault) -> String {
    let id = id.map_or("null", RawValue::get);
    let body = json!({"code":fault.code,"message":fault.message,"data":fault.detail});
    format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{body}}}"#)
}

pub mod names {
    pub const ARGUMENTS: &str = "arguments";
    pub const BODY: &str = "body";
    pub const BOUND: &str = "bound";
    pub const CODE: &str = "code";
    pub const CONTENT: &str = "content";
    pub const DATA: &str = "data";
    pub const DIAGNOSTICS: &str = "diagnostics";
    pub const ENTRIES: &str = "entries";
    pub const ERROR: &str = "error";
    pub const EXCERPT: &str = "excerpt";
    pub const INITIALIZE: &str = "initialize";
    pub const ITEM: &str = "item";
    pub const KIND: &str = "kind";
    pub const LENGTH: &str = "length";
    pub const LINE: &str = "line";
    pub const NAME: &str = "name";
    pub const NANOSECONDS: &str = "nanoseconds";
    pub const NEXT_OFFSET: &str = "next_offset";
    pub const NOTIFICATIONS_INITIALIZED: &str = "notifications/initialized";
    pub const OFFSET: &str = "offset";
    pub const PARAMS: &str = "params";
    pub const PING: &str = "ping";
    pub const PLAN: &str = "plan";
    pub const PROTOCOL_VERSION: &str = "protocolVersion";
    pub const RANGE: &str = "range";
    pub const REGISTRY_DIGEST: &str = "registry_digest";
    pub const REGISTRY_GENERATION: &str = "registry_generation";
    pub const RESULT: &str = "result";
    pub const SOURCE_DIGEST: &str = "source_digest";
    pub const TESTS: &str = "tests";
    pub const TEXT: &str = "text";
    pub const TIMELINE: &str = "timeline";
    pub const TOOLS: &str = "tools";
    pub const TOOLS_CALL: &str = "tools/call";
    pub const TOOLS_LIST: &str = "tools/list";
    pub const TOTAL: &str = "total";
    pub const UNKNOWN: &str = "unknown";
    pub const VALUE: &str = "value";
    pub const VERB: &str = "verb";
}
