use crate::{Snapshot, SnapshotError, codec};
use hbs_catalog::{CommandMatch, Lookup};
use hbs_rpc::{ErrorKind, Id, Message, MessageKind};
use serde_json::{Map, Value, json};
use std::io::{self, BufRead, Write};

// ST-3: requests carry a query/name/index, never a catalog. 64 KiB bounds input
// and leaves room for the response plus its original id inside I10's 256 KiB.
pub const MAX_REQUEST_BYTES: usize = 64 * 1024;
// ST-3: 32 summaries are inspectable in one model tool reply; total + truncated
// make overflow explicit. Index lookup can still retrieve every command.
pub const MAX_SEARCH_RESULTS: usize = 32;
const REVISIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];

#[derive(PartialEq, Eq)]
enum Phase {
    New,
    AwaitingInitialized,
    Ready,
    Failed,
}
struct Session {
    snapshot: std::result::Result<Snapshot, SnapshotError>,
    phase: Phase,
}
struct Fault {
    code: i32,
    message: &'static str,
    detail: Value,
}
impl Fault {
    fn new(code: i32, message: &'static str) -> Self {
        Self {
            code,
            message,
            detail: Value::Null,
        }
    }
    fn detail(mut self, detail: Value) -> Self {
        self.detail = detail;
        self
    }
}
type Result<T> = std::result::Result<T, Fault>;
fn invalid() -> Fault {
    Fault::new(-32602, "Invalid parameters")
}

fn params(message: &Message) -> Result<Map<String, Value>> {
    let Some(raw) = message.field("params") else {
        return Ok(Map::new());
    };
    let value: Value = serde_json::from_str(raw.get()).map_err(|_| invalid())?;
    codec::unique_json(raw.get()).map_err(|e| {
        // FB-9: include original parameter bytes, not only the decoded key.
        // Bound the excerpt as in snapshot decoding (interface section 2.3).
        let bytes = raw.get().as_bytes();
        Fault::new(-32011, "Duplicate object key").detail(json!({
            "reason": e, "excerpt": &bytes[..bytes.len().min(256)]
        }))
    })?;
    value.as_object().cloned().ok_or_else(invalid)
}
fn only(map: &Map<String, Value>, keys: &[&str]) -> Result<()> {
    if map
        .keys()
        .any(|key| !keys.contains(&key.as_str()) && key != "_meta")
    {
        return Err(invalid());
    }
    if map.get("_meta").is_some_and(|v| !v.is_object()) {
        return Err(invalid());
    }
    Ok(())
}
fn required_string<'a>(map: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    map.get(key).and_then(Value::as_str).ok_or_else(invalid)
}

fn descriptors() -> Value {
    json!([
        {"name":"studio_knowledge_search","description":"Read name/alias matches in snapshot order. not_provided means 제공 안 됨; unverified means 미검증. Never infer command semantics.",
         "inputSchema":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}},
        {"name":"studio_knowledge_command","description":"Read complete supplied knowledge by exact name/alias or snapshot index. Ambiguous names return candidates; no winner is chosen.",
         "inputSchema":{"type":"object","properties":{"name":{"type":"string"},"index":{"type":"integer","minimum":0}},"oneOf":[{"required":["name"]},{"required":["index"]}],"additionalProperties":false}},
        {"name":"studio_knowledge_versions","description":"Read runner, catalog and KB identifiers with their independent knowledge states. No compatibility inference.",
         "inputSchema":{"type":"object","additionalProperties":false}}
    ])
}
fn summary(m: &CommandMatch<'_>) -> Value {
    json!({"index":m.command_index,"name":m.command.name,"name_evidence":codec::evidence(&m.command.name_evidence)})
}

impl Session {
    fn provenance(&self) -> Value {
        // An unreadable snapshot has no usable provenance, not NotDeclared.
        match &self.snapshot {
            Ok(s) => codec::surrogate(&s.surrogate),
            Err(_) => json!({"status":"unavailable"}),
        }
    }
    fn error(&self, id: &str, fault: Fault) -> String {
        let body = json!({"code":fault.code,"message":fault.message,
            "data":{"surrogate":self.provenance(),"detail":fault.detail}});
        format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{body}}}"#)
    }
    fn request(&mut self, method: &str, p: Map<String, Value>) -> Result<Value> {
        if method == "ping" {
            only(&p, &[])?;
            return Ok(json!({}));
        }
        if method == "initialize" {
            if self.phase != Phase::New {
                return Err(Fault::new(-32010, "Initialization already attempted"));
            }
            self.phase = Phase::Failed;
            let requested = required_string(&p, "protocolVersion")?;
            if !p.get("capabilities").is_some_and(Value::is_object) {
                return Err(invalid());
            }
            let info = p
                .get("clientInfo")
                .and_then(Value::as_object)
                .ok_or_else(invalid)?;
            required_string(info, "name")?;
            required_string(info, "version")?;
            if let Err(error) = &self.snapshot {
                return Err(Fault::new(-32020, "Snapshot unavailable").detail(error.wire()));
            }
            let revision = if REVISIONS.contains(&requested) {
                requested
            } else {
                REVISIONS[0]
            };
            self.phase = Phase::AwaitingInitialized;
            return Ok(
                json!({"protocolVersion":revision,"capabilities":{"tools":{}},
                "serverInfo":{"name":"hbs_knowledge_mcp","version":"0.1.0"},
                "instructions":"Read-only Studio snapshot. not_provided = 제공 안 됨; unverified = 미검증. Surrogate not_declared does not prove a real runner. Actual agent integration: 연동 미검증."}),
            );
        }
        if !matches!(method, "tools/list" | "tools/call") {
            return Err(Fault::new(-32601, "Method not found"));
        }
        if self.phase != Phase::Ready {
            return Err(Fault::new(-32010, "Initialization incomplete"));
        }
        if method == "tools/list" {
            only(&p, &[])?;
            return Ok(json!({"tools":descriptors(),"_meta":{"surrogate":self.provenance()}}));
        }
        only(&p, &["name", "arguments"])?;
        let name = required_string(&p, "name")?;
        let empty = Map::new();
        let args = match p.get("arguments") {
            None => &empty,
            Some(v) => v.as_object().ok_or_else(invalid)?,
        };
        // Tool arguments match the advertised schemas exactly (no _meta here).
        let permitted: &[&str] = match name {
            "studio_knowledge_search" => &["query"],
            "studio_knowledge_command" => &["name", "index"],
            "studio_knowledge_versions" => &[],
            _ => return Err(Fault::new(-32012, "Unknown tool")),
        };
        if args.keys().any(|key| !permitted.contains(&key.as_str())) {
            return Err(invalid());
        }
        let s = self
            .snapshot
            .as_ref()
            .map_err(|e| Fault::new(-32020, "Snapshot unavailable").detail(e.wire()))?;
        let mut payload = json!({"surrogate":self.provenance()});
        let mut is_error = false;
        match name {
            "studio_knowledge_versions" => {
                payload["status"] = json!("ok");
                payload["versions"] = codec::versions(s.catalog.versions());
            }
            "studio_knowledge_search" => {
                let matches = s.catalog.search(required_string(args, "query")?);
                payload["status"] = json!("ok");
                payload["matches"] = Value::Array(
                    matches
                        .iter()
                        .take(MAX_SEARCH_RESULTS)
                        .map(summary)
                        .collect(),
                );
                payload["total"] = json!(matches.len());
                payload["truncated"] = json!(matches.len() > MAX_SEARCH_RESULTS);
                payload["matching_evidence"] = codec::evidence(&s.catalog.matching_evidence());
            }
            "studio_knowledge_command" => {
                if args.len() != 1 {
                    return Err(invalid());
                }
                let mut found = None;
                if let Some(index) = args.get("index") {
                    let index = index.as_u64().ok_or_else(invalid)?;
                    found = usize::try_from(index)
                        .ok()
                        .and_then(|i| s.catalog.commands().get(i).map(|c| (i, c)));
                } else {
                    payload["matching_evidence"] = codec::evidence(&s.catalog.matching_evidence());
                    match s.catalog.lookup(required_string(args, "name")?) {
                        Lookup::Missing => {}
                        Lookup::Unique(m) => found = Some((m.command_index, m.command)),
                        Lookup::Ambiguous(matches) => {
                            payload["status"] = json!("ambiguous");
                            payload["candidates"] = Value::Array(
                                matches
                                    .iter()
                                    .take(MAX_SEARCH_RESULTS)
                                    .map(summary)
                                    .collect(),
                            );
                            payload["total"] = json!(matches.len());
                            payload["truncated"] = json!(matches.len() > MAX_SEARCH_RESULTS);
                        }
                    }
                }
                if let Some((index, command)) = found {
                    payload["status"] = json!("ok");
                    payload["index"] = json!(index);
                    payload["command"] = codec::command(command);
                } else {
                    is_error = true;
                    if payload.get("status").is_none() {
                        payload["status"] = json!("not_found");
                    }
                }
            }
            _ => return Err(Fault::new(-32012, "Unknown tool")),
        }
        // Text content is common to all three supported revisions. It contains
        // the exact same Studio JSON model, including evidence and provenance.
        Ok(json!({"content":[{"type":"text","text":payload.to_string()}],"isError":is_error}))
    }
    fn line(&mut self, bytes: &[u8], diagnostics: &mut impl Write) -> io::Result<Option<String>> {
        let message = match Message::parse(bytes) {
            Ok(message) => message,
            Err(error) => {
                let (code, title) = match error.kind {
                    ErrorKind::DuplicateKey => (-32011, "Duplicate object key"),
                    ErrorKind::InvalidJson | ErrorKind::InvalidUtf8 => (-32700, "Parse error"),
                    _ => (-32600, "Invalid request"),
                };
                return Ok(Some(self.error(
                    "null",
                    Fault::new(code, title).detail(json!({"excerpt":error.excerpt})),
                )));
            }
        };
        match &message.kind {
            MessageKind::Notification { method } => {
                match params(&message) {
                    Ok(p)
                        if method == "notifications/initialized"
                            && self.phase == Phase::AwaitingInitialized
                            && only(&p, &[]).is_ok() =>
                    {
                        self.phase = Phase::Ready
                    }
                    _ => writeln!(diagnostics, "ignored notification: {method}")?,
                }
                Ok(None)
            }
            MessageKind::Response { .. } => {
                writeln!(diagnostics, "unexpected response")?;
                Ok(None)
            }
            MessageKind::Request { id, method } => {
                // Keep integer id lexemes, including values above u64. MCP does
                // not allow null or fractional ids, unlike generic JSON-RPC.
                let valid = match id {
                    Id::String(_) => true,
                    Id::Number(n) => n
                        .strip_prefix('-')
                        .unwrap_or(n)
                        .bytes()
                        .all(|b| b.is_ascii_digit()),
                    Id::Null => false,
                };
                if !valid {
                    return Ok(Some(
                        self.error("null", Fault::new(-32600, "Invalid request id")),
                    ));
                }
                let id = message.field("id").map_or("null", |v| v.get());
                let result = match params(&message) {
                    Ok(p) => self.request(method, p),
                    Err(fault) => {
                        if method == "initialize" && self.phase == Phase::New {
                            self.phase = Phase::Failed;
                        }
                        Err(fault)
                    }
                };
                let reply = match result {
                    Ok(body) => format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{body}}}"#),
                    Err(fault) => self.error(id, fault),
                };
                if reply.len() > hbs_rpc::MAX_LINE_BYTES {
                    return Ok(Some(
                        self.error(id, Fault::new(-32014, "Response exceeds frame limit")),
                    ));
                }
                Ok(Some(reply))
            }
        }
    }
}

enum Frame {
    Line(Vec<u8>),
    Oversized,
    Unterminated,
}
fn frame(input: &mut impl BufRead) -> io::Result<Option<Frame>> {
    let mut bytes = Vec::new();
    let mut oversized = false;
    loop {
        let available = input.fill_buf()?;
        if available.is_empty() {
            return Ok(if oversized {
                Some(Frame::Oversized)
            } else if bytes.is_empty() {
                None
            } else {
                Some(Frame::Unterminated)
            });
        }
        let lf = available.iter().position(|&b| b == b'\n');
        let count = lf.unwrap_or(available.len());
        if !oversized {
            // One extra byte admits CRLF without reducing the payload limit.
            let keep = count.min(MAX_REQUEST_BYTES + 1 - bytes.len());
            bytes.extend_from_slice(&available[..keep]);
            oversized =
                keep < count || (bytes.len() > MAX_REQUEST_BYTES && bytes.last() != Some(&b'\r'));
        }
        input.consume(count + usize::from(lf.is_some()));
        if lf.is_some() {
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            return Ok(Some(if oversized {
                Frame::Oversized
            } else {
                Frame::Line(bytes)
            }));
        }
    }
}

/// Serve one immutable snapshot until stdin EOF. No timers, retries or workers.
/// Errors loading the snapshot are visible in initialize; ping still works.
pub fn serve(
    snapshot: std::result::Result<Snapshot, SnapshotError>,
    mut input: impl BufRead,
    mut output: impl Write,
    mut diagnostics: impl Write,
) -> io::Result<()> {
    let mut session = Session {
        snapshot,
        phase: Phase::New,
    };
    while let Some(frame) = frame(&mut input)? {
        let reply = match frame {
            Frame::Line(bytes) => session.line(&bytes, &mut diagnostics)?,
            Frame::Oversized => {
                Some(session.error("null", Fault::new(-32013, "Input line exceeds limit")))
            }
            Frame::Unterminated => {
                Some(session.error("null", Fault::new(-32600, "EOF before newline")))
            }
        };
        if let Some(reply) = reply {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}
