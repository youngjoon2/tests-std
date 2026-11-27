//! The MCP bodies of the operation server (contract 59, 6.5 and 6.6): the handshake's result,
//! the tool list of the operation table, the reading of `tools/call`, the tool result that
//! carries the app's result object, the server's own `channel_closed`, and the errors whose
//! spellings are this contract's. The envelope, the version negotiation, `ping` and the frame
//! bounds are contract 41's (`crate::knowledge::mcp`).

use super::channel::{ChannelFault, result_text, write_words};
use super::{MCP_ID_BYTES, OPERATIONS, OperateError, Operation, OutcomeKind, Words, arguments};
use crate::json::{self, Fields};
use crate::knowledge::mcp::{self as knowledge_mcp, Fault, Params};
use crate::{RawJson, WireError};
use serde_json::{Value, json};

/// The server's name in `serverInfo` and in its greeting (6.4, 6.5).
pub const SERVER_NAME: &str = "hbs_control_mcp";

/// The `instructions` of the handshake (6.5): the English text of the hand references.
pub const INSTRUCTIONS: &str = "Operates the running hbstudio app for this conversation, the same way the person does. Change, run and bench operations wait for the person's approval unless the person turned approval off. The person confirms every bench run; arming, accepting reviewed changes and creating a project stay with the person.";

/// The reason of the server's `channel_closed` result (6.5), both languages.
fn channel_closed_reason() -> Words {
    Words {
        en: "The operation channel of this conversation is closed".to_owned(),
        ko: "이 대화의 조작 통로가 닫힘".to_owned(),
    }
}

/// The result of `initialize` (6.5): contract 41's negotiation and checks of the params, with
/// this server's `serverInfo` (`version` is the server's) and `instructions`.
pub fn initialize(params: &Params, server_version: &str) -> Result<Value, Fault> {
    let mut result = knowledge_mcp::initialize(params)?;
    if let Value::Object(members) = &mut result {
        members.insert(
            "serverInfo".to_owned(),
            json!({"name": SERVER_NAME, "version": server_version}),
        );
        members.insert("instructions".to_owned(), json!(INSTRUCTIONS));
    }
    Ok(result)
}

/// The MCP `tools/list` result (6.5): the table in its order, each tool with its name, its
/// English sentence and its closed input schema.
pub fn tool_list() -> Result<RawJson, OperateError> {
    let text = json::object(|out| {
        out.array("tools", |tools| {
            for (index, spec) in OPERATIONS.iter().enumerate() {
                tools.object(|tool| {
                    tool.string("name", spec.name);
                    tool.string("description", spec.description);
                    tool.object("inputSchema", |schema| {
                        arguments::write_schema(index, schema)
                    })
                })?;
            }
            Ok(())
        })
    })?;
    super::channel::raw(text)
}

/// Reads the `params` of an MCP `tools/call` (6.5): `name`, `arguments` (an absent `arguments`
/// is the empty object, as MCP has it) and contract 41's `_meta`, nothing else. A name the table
/// does not hold is `UnknownTool` before the arguments are looked at; arguments the tool's
/// schema refuses are `Wire` (the field named) or `UnknownMember`.
pub fn operation_of_tool_call(params: &str) -> Result<Operation, OperateError> {
    let node = json::read(params)?;
    let mut fields = Fields::root(&node)?;
    let name = fields.string("name")?;
    let arguments = fields.opt("arguments");
    if let Some(meta) = fields.opt("_meta")
        && !matches!(meta.kind, json::Kind::Object(_))
    {
        return Err(WireError::WrongType { field: "_meta" }.into());
    }
    if let Some(unknown) = fields.finish().into_iter().next() {
        return Err(OperateError::UnknownMember(unknown));
    }
    let index = OPERATIONS
        .iter()
        .position(|spec| spec.name == name)
        .ok_or(OperateError::UnknownTool(name))?;
    match arguments {
        Some(arguments) => arguments::read(index, arguments),
        None => arguments::read(index, &json::read("{}")?),
    }
}

/// The MCP `tools/call` result of an outcome (6.5): the outcome's result object, the bytes the
/// app writes as its reply's `result`, as the one text content; `isError` when it is not
/// `performed`.
pub fn tool_result(outcome: &super::Outcome) -> Result<RawJson, OperateError> {
    let text = result_text(outcome)?;
    content(&text, outcome.is_error())
}

/// The server's own tool result once the channel has ended (6.5, `channel-closed.operate`):
/// `{"outcome":"channel_closed","reason":…}` as the text, an error.
pub fn channel_closed_result() -> Result<RawJson, OperateError> {
    let text = json::object(|out| {
        out.string("outcome", OutcomeKind::ChannelClosed.as_str());
        write_words(out, "reason", &channel_closed_reason())
    })?;
    content(&text, true)
}

/// The head and the member name of an MCP reply line, as contract 41's `success` writes it:
/// `{"jsonrpc":"2.0","id":<id>,"result":<body>}`.
const REPLY_HEAD: &str = "{\"jsonrpc\":\"2.0\",\"id\":";
const REPLY_RESULT: &str = ",\"result\":";

/// The length of the MCP reply line that carries `outcome`'s tool result to a request whose id
/// is the longest the server takes (`MCP_ID_BYTES`).
pub(super) fn widest_mcp_reply(outcome: &super::Outcome) -> Result<usize, OperateError> {
    let body = tool_result(outcome)?;
    Ok(REPLY_HEAD.len() + MCP_ID_BYTES + REPLY_RESULT.len() + body.get().len() + 1)
}

/// Whether the server takes an MCP request id (6.5): its JSON text as received is at most
/// `MCP_ID_BYTES` long. A longer one is `RequestIdTooLong`, refused before the app: the reply
/// line of its tool result could pass `MCP_LINE_BYTES`.
pub fn check_mcp_id(id: &str) -> Result<(), ServerFault> {
    if id.len() > MCP_ID_BYTES {
        return Err(ServerFault::RequestIdTooLong { bytes: id.len() });
    }
    Ok(())
}

fn content(text: &str, is_error: bool) -> Result<RawJson, OperateError> {
    let body = json::object(|out| {
        out.array("content", |items| {
            items.object(|item| {
                item.string("type", "text");
                item.string("text", text);
                Ok(())
            })
        })?;
        out.bool("isError", is_error);
        Ok(())
    })?;
    super::channel::raw(body)
}

/// Why the operation server refused the handshake or a request (6.5, 6.6). The error bodies
/// are contract 41's (`knowledge::mcp::failure` writes the line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerFault {
    /// -32020 `ticket_unavailable`: the ticket could not be read; `detail` is the cause (the
    /// system's text, or the codec's refusal).
    TicketUnavailable { detail: String },
    /// -32021 `channel_unavailable`: the app refused the greeting (`detail` is the refusal's
    /// spelling: `ticket_refused`, `protocol_unsupported`, `hello_required`).
    GreetingRefused(ChannelFault),
    /// -32021 `channel_unavailable`: the pipe could not be joined or the greeting not carried;
    /// `detail` is the system's text.
    ChannelUnavailable { detail: String },
    /// -32600 `request_id_limit`: a request whose id is `bytes` long as JSON, over
    /// `MCP_ID_BYTES` ([`check_mcp_id`]). Its line answers no id (`"id":null`, as contract 41
    /// answers an id it does not take): the server writes it with `failure(None, …)`.
    RequestIdTooLong { bytes: usize },
}

impl ServerFault {
    /// The MCP error of this fault: code, message, `data` `{"detail":…}`.
    pub fn fault(&self) -> Fault {
        let (code, message, detail) = match self {
            ServerFault::TicketUnavailable { detail } => {
                (-32020, "ticket_unavailable", detail.clone())
            }
            ServerFault::GreetingRefused(refusal) => {
                (-32021, "channel_unavailable", refusal.message().to_owned())
            }
            ServerFault::ChannelUnavailable { detail } => {
                (-32021, "channel_unavailable", detail.clone())
            }
            ServerFault::RequestIdTooLong { bytes } => (
                -32600,
                "request_id_limit",
                format!(
                    "The request id is {bytes} bytes of JSON; the bound is {MCP_ID_BYTES} bytes"
                ),
            ),
        };
        Fault::new(code, message).detail(json!({ "detail": detail }))
    }
}

/// The MCP error of a `tools/call` the server does not pass on (6.5): `-32602 unknown_tool`
/// with the name as `data`, `-32602 invalid_params` for every other refusal.
pub fn tool_call_fault(error: &OperateError) -> Fault {
    match error {
        OperateError::UnknownTool(name) => Fault::new(-32602, "unknown_tool").detail(json!(name)),
        _ => Fault::invalid(),
    }
}
