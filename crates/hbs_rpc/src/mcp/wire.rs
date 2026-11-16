//! The only revision-dependent MCP wire policy. Sources: official
//! schema/{2025-11-25,2025-06-18,2024-11-05}/schema.ts and those revisions'
//! basic/lifecycle, basic/utilities/ping, server/tools, server/utilities/pagination
//! at modelcontextprotocol.io (checked 2026-11-17). See interface documentation.
use super::*;
use crate::{ErrorKind, Id};
use std::collections::BTreeMap;

// Client identity is a code constant, not read from environment or user config.
const CLIENT_NAME: &str = "hbstudio";
const CLIENT_VERSION: &str = "0.1.0";
const OFFERED: &str = "2025-11-25";
const ACCEPTED: &[Revision] = &[
    Revision {
        name: OFFERED,
        structured: true,
    },
    Revision {
        name: "2025-06-18",
        structured: true,
    },
    Revision {
        name: "2024-11-05",
        structured: false,
    },
];
// 2025-03-26 requires batch reception, which the line transport rejects.
// 2026-07-28 has a different lifecycle; no discovery or fall-forward is attempted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Revision {
    name: &'static str,
    structured: bool,
}
impl Revision {
    pub(super) fn name(self) -> &'static str {
        self.name
    }
}

fn encoded(value: serde_json::Value) -> Result<Box<RawValue>, Error> {
    serde_json::value::to_raw_value(&value)
        .map_err(|e| Error::new(ErrorKind::InvalidMessage, "MCP encode", e))
}
pub(super) fn initialize(connection: &mut Connection) -> Result<PendingResponse, Error> {
    let params = encoded(serde_json::json!({
        "protocolVersion": OFFERED, "capabilities": {},
        "clientInfo": {"name": CLIENT_NAME, "version": CLIENT_VERSION}
    }))?;
    connection.request("initialize", Some(&params))
}
pub(super) fn initialized(connection: &Connection) -> Result<Receipt, Error> {
    connection.notify("notifications/initialized", None)
}
pub(super) fn list(
    connection: &mut Connection,
    cursor: Option<&str>,
) -> Result<PendingResponse, Error> {
    let params = cursor
        .map(|cursor| encoded(serde_json::json!({"cursor":cursor})))
        .transpose()?;
    connection.request("tools/list", params.as_deref())
}
pub(super) fn call(
    connection: &mut Connection,
    name: &str,
    arguments: &RawValue,
) -> Result<PendingResponse, McpError> {
    if !arguments.get().starts_with('{') {
        return Err(McpError::InvalidArguments {
            excerpt: arguments
                .get()
                .as_bytes()
                .iter()
                .take(512)
                .copied()
                .collect(),
        });
    }
    // Check before allocating a second copy. Do not deserialize arguments into
    // Value: that would round numbers and collapse duplicate keys.
    if name.len().saturating_add(arguments.get().len()) > crate::MAX_LINE_BYTES {
        return Err(Error::new(
            ErrorKind::LineLimit,
            "MCP arguments",
            "outbound fields exceed frame limit",
        )
        .into());
    }
    let name = serde_json::value::to_raw_value(name)
        .map_err(|e| Error::new(ErrorKind::InvalidMessage, "MCP tool name", e))?;
    let params = serde_json::value::to_raw_value(&BTreeMap::from([
        ("name", &*name),
        ("arguments", arguments),
    ]))
    .map_err(|e| Error::new(ErrorKind::InvalidMessage, "MCP arguments", e))?;
    Ok(connection.request("tools/call", Some(&params))?)
}
pub(super) fn server_reply(
    connection: &Connection,
    id: &Id,
    method: &str,
) -> Result<Receipt, Error> {
    if method == "ping" {
        connection.respond(id, Outcome::Result(&encoded(serde_json::json!({}))?))
    } else {
        connection.respond(
            id,
            Outcome::Error(&encoded(serde_json::json!({
                "code": -32601, "message": "Client method not supported"
            }))?),
        )
    }
}
pub(super) fn invalid_server_message(message: &Message) -> Option<&'static str> {
    if let MessageKind::Request { id, .. } = &message.kind {
        match id {
            Id::Null => return Some("id"),
            Id::Number(number)
                if !number
                    .strip_prefix('-')
                    .unwrap_or(number)
                    .bytes()
                    .all(|b| b.is_ascii_digit()) =>
            {
                return Some("id");
            }
            _ => {}
        }
    }
    if message
        .field("params")
        .is_some_and(|raw| !raw.get().starts_with('{'))
    {
        return Some("params");
    }
    None
}

type Object = BTreeMap<String, Box<RawValue>>;
struct Check<'a> {
    operation: Operation,
    response: &'a Message,
}
impl Check<'_> {
    fn fail(&self, field: &str, kind: InvalidKind) -> McpError {
        McpError::InvalidResult {
            operation: self.operation,
            kind,
            field: field.into(),
            response: Box::new(self.response.clone()),
        }
    }
    fn object(&self, raw: &RawValue, path: &str) -> Result<Object, McpError> {
        crate::object_fields(raw)
            .map(|fields| {
                fields
                    .into_iter()
                    .map(|(key, value)| (key, value.to_owned()))
                    .collect()
            })
            .map_err(|error| {
                self.fail(
                    path,
                    match error {
                        crate::ObjectError::DuplicateKey { key } => {
                            InvalidKind::DuplicateKey { key }
                        }
                        crate::ObjectError::ExpectedObject => InvalidKind::WrongType,
                    },
                )
            })
    }
    fn object_shape(&self, raw: &RawValue, path: &str) -> Result<(), McpError> {
        if raw.get().starts_with('{') {
            Ok(())
        } else {
            Err(self.fail(path, InvalidKind::WrongType))
        }
    }
    fn required<'a>(
        &self,
        object: &'a Object,
        key: &str,
        path: &str,
    ) -> Result<&'a RawValue, McpError> {
        object
            .get(key)
            .map(|r| &**r)
            .ok_or_else(|| self.fail(path, InvalidKind::MissingField))
    }
    fn string(&self, raw: &RawValue, path: &str) -> Result<String, McpError> {
        serde_json::from_str(raw.get()).map_err(|_| self.fail(path, InvalidKind::WrongType))
    }
    fn boolean(&self, raw: &RawValue, path: &str) -> Result<(), McpError> {
        serde_json::from_str::<bool>(raw.get())
            .map(|_| ())
            .map_err(|_| self.fail(path, InvalidKind::WrongType))
    }
    fn array(&self, raw: &RawValue, path: &str) -> Result<Vec<Box<RawValue>>, McpError> {
        serde_json::from_str(raw.get()).map_err(|_| self.fail(path, InvalidKind::WrongType))
    }
    fn result(&self) -> Result<Object, McpError> {
        if matches!(
            self.response.kind,
            MessageKind::Response { is_error: true, .. }
        ) {
            return Err(McpError::Rejected {
                operation: self.operation,
                response: Box::new(self.response.clone()),
            });
        }
        let result = self
            .response
            .field("result")
            .ok_or_else(|| self.fail("result", InvalidKind::MissingField))?;
        let object = self.object(result, "result")?;
        if let Some(meta) = object.get("_meta") {
            self.object_shape(meta, "result._meta")?;
        }
        Ok(object)
    }
    fn schema(&self, raw: &RawValue, path: &str) -> Result<(), McpError> {
        // Check the MCP Tool descriptor's shape, not JSON Schema semantics or
        // any instance against it. Unknown dialects/keywords remain untouched.
        let object = self.object(raw, path)?;
        let field = format!("{path}.type");
        let kind = self.string(self.required(&object, "type", &field)?, &field)?;
        if kind != "object" {
            return Err(self.fail(&field, InvalidKind::InvalidValue));
        }
        if let Some(properties) = object.get("properties") {
            self.object_shape(properties, &format!("{path}.properties"))?;
        }
        if let Some(required) = object.get("required") {
            let field = format!("{path}.required");
            for value in self.array(required, &field)? {
                self.string(&value, &field)?;
            }
        }
        Ok(())
    }
}

pub(super) fn initialization(response: Message) -> Result<ServerInfo, McpError> {
    let check = Check {
        operation: Operation::Initialize,
        response: &response,
    };
    let result = check.result()?;
    let version = check.string(
        check.required(&result, "protocolVersion", "result.protocolVersion")?,
        "result.protocolVersion",
    )?;
    let Some(revision) = ACCEPTED
        .iter()
        .find(|revision| revision.name == version)
        .copied()
    else {
        return Err(McpError::UnsupportedVersion {
            version,
            response: Box::new(response),
        });
    };
    let capabilities = check.required(&result, "capabilities", "result.capabilities")?;
    let caps = check.object(capabilities, "result.capabilities")?;
    if let Some(tools) = caps.get("tools") {
        let tools = check.object(tools, "result.capabilities.tools")?;
        if let Some(changed) = tools.get("listChanged") {
            check.boolean(changed, "result.capabilities.tools.listChanged")?;
        }
    }
    let implementation = check.required(&result, "serverInfo", "result.serverInfo")?;
    let info = check.object(implementation, "result.serverInfo")?;
    for key in ["name", "version"] {
        let field = format!("result.serverInfo.{key}");
        check.string(check.required(&info, key, &field)?, &field)?;
    }
    if let Some(instructions) = result.get("instructions") {
        check.string(instructions, "result.instructions")?;
    }
    Ok(ServerInfo {
        capabilities: capabilities.to_owned(),
        implementation: implementation.to_owned(),
        instructions: result.get("instructions").cloned(),
        tools: caps.contains_key("tools"),
        revision,
        response,
    })
}
pub(super) struct Page {
    pub tools: Vec<Box<RawValue>>,
    pub cursor: Option<String>,
}
pub(super) fn tool_page(revision: Revision, response: &Message) -> Result<Page, McpError> {
    let check = Check {
        operation: Operation::ListTools,
        response,
    };
    let result = check.result()?;
    let tools = check.array(
        check.required(&result, "tools", "result.tools")?,
        "result.tools",
    )?;
    for (index, raw) in tools.iter().enumerate() {
        let path = format!("result.tools[{index}]");
        let tool = check.object(raw, &path)?;
        let field = format!("{path}.name");
        check.string(check.required(&tool, "name", &field)?, &field)?;
        let field = format!("{path}.inputSchema");
        check.schema(check.required(&tool, "inputSchema", &field)?, &field)?;
        if let Some(description) = tool.get("description") {
            check.string(description, &format!("{path}.description"))?;
        }
        if revision.structured
            && let Some(schema) = tool.get("outputSchema")
        {
            check.schema(schema, &format!("{path}.outputSchema"))?;
        }
    }
    let cursor = result
        .get("nextCursor")
        .map(|raw| check.string(raw, "result.nextCursor"))
        .transpose()?;
    Ok(Page { tools, cursor })
}
pub(super) fn tool_result(revision: Revision, response: &Message) -> Result<(), McpError> {
    let check = Check {
        operation: Operation::CallTool,
        response,
    };
    let result = check.result()?;
    let content = check.array(
        check.required(&result, "content", "result.content")?,
        "result.content",
    )?;
    for (index, item) in content.iter().enumerate() {
        // Only inspect object keys; content types/values remain the caller's
        // contract, including previously accepted non-object extensions.
        if item.get().starts_with('{') {
            check.object(item, &format!("result.content[{index}]"))?;
        }
    }
    if let Some(error) = result.get("isError") {
        check.boolean(error, "result.isError")?;
    }
    if revision.structured
        && let Some(structured) = result.get("structuredContent")
    {
        check.object_shape(structured, "result.structuredContent")?;
    }
    Ok(())
}
