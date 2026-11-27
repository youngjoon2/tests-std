//! The line JSON-RPC messages of the channel between the operation server and the app (contract
//! 59, 6.3 and 6.4), both ways. The server writes the greeting, the requests and the withdrawals
//! and reads the app's replies; the app reads the first and writes the second. Every line is one
//! UTF-8 JSON object of at most `CHANNEL_LINE_BYTES` bytes without its LF, written with the
//! envelope members `jsonrpc`, `id`, then `method` and `params`, or `result`, or `error`.

use super::{
    Approval, CHANNEL_LINE_BYTES, CHANNEL_PROTOCOL, ChannelMessage, Hello, METHOD_HELLO,
    METHOD_REQUEST, METHOD_WITHDRAW, OperateError, Operation, Outcome, OutcomeKind, Refusal,
    RequestId, Words, arguments,
};
use crate::json::{self, Fields, Kind, Node, Object};
use crate::{RawJson, WireError};

/// The JSON-RPC version every line carries.
const JSONRPC: &str = "2.0";

/// A refusal of the app's first message (6.3), answered as a JSON-RPC error before the app
/// closes the pipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelFault {
    /// -32030 `ticket_refused`: the greeting's secret is not the ticket's.
    TicketRefused,
    /// -32031 `protocol_unsupported`: the secret is right and the protocol is not one the app
    /// speaks; `supported` is what it speaks (this version: `[CHANNEL_PROTOCOL]`).
    ProtocolUnsupported { supported: Vec<u32> },
    /// -32032 `hello_required`: the first message is not a greeting.
    HelloRequired,
}

impl ChannelFault {
    /// The refusal of a protocol this version does not speak, naming the one it speaks.
    pub fn protocol_unsupported() -> ChannelFault {
        ChannelFault::ProtocolUnsupported {
            supported: vec![CHANNEL_PROTOCOL],
        }
    }

    /// The JSON-RPC error code (6.6).
    pub fn code(&self) -> i64 {
        match self {
            ChannelFault::TicketRefused => -32030,
            ChannelFault::ProtocolUnsupported { .. } => -32031,
            ChannelFault::HelloRequired => -32032,
        }
    }

    /// The error's `message`, the refusal's spelling (6.6). The app shows it in
    /// `통로 규약 오류 {이름}`; the server puts it into `data.detail` of `channel_unavailable`.
    pub fn message(&self) -> &'static str {
        match self {
            ChannelFault::TicketRefused => "ticket_refused",
            ChannelFault::ProtocolUnsupported { .. } => "protocol_unsupported",
            ChannelFault::HelloRequired => "hello_required",
        }
    }
}

/// One line the server reads from the channel: the app's reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelReply {
    /// The app took the greeting: `{"protocol":1}`.
    Greeted { id: RequestId, protocol: u32 },
    /// The app's answer to an `operate.request`.
    Answered { id: RequestId, outcome: Outcome },
    /// The app refused its first message and closes the pipe. `id` is `None` when the app
    /// could not read one (`"id":null`).
    Refused {
        id: Option<RequestId>,
        fault: ChannelFault,
    },
}

/// The line's text: not longer than the bound, UTF-8.
fn line_text(line: &[u8]) -> Result<&str, OperateError> {
    if line.len() > CHANNEL_LINE_BYTES {
        return Err(OperateError::LineTooLong { bytes: line.len() });
    }
    std::str::from_utf8(line).map_err(|_| WireError::NotObject.into())
}

/// A finished line: refused when it is longer than the bound (6.3: no longer line is written).
fn bounded(line: String) -> Result<String, OperateError> {
    if line.len() > CHANNEL_LINE_BYTES {
        return Err(OperateError::LineTooLong { bytes: line.len() });
    }
    Ok(line)
}

/// The first unknown member of an object read with `fields`, if any.
fn closed(fields: Fields<'_, '_>) -> Result<(), OperateError> {
    match fields.finish().into_iter().next() {
        Some(unknown) => Err(OperateError::UnknownMember(unknown)),
        None => Ok(()),
    }
}

/// A request id of the form the server writes (`field` names the member that holds it).
fn request_id(node: &Node<'_>, field: &'static str) -> Result<RequestId, WireError> {
    let id = RequestId(node.string(field)?);
    if !id.is_well_formed() {
        return Err(WireError::WrongType { field });
    }
    Ok(id)
}

fn check_id(id: &RequestId) -> Result<(), OperateError> {
    if id.is_well_formed() {
        Ok(())
    } else {
        Err(WireError::Unencodable {
            detail: format!("the request id {} is not op:<n>", id.0),
        }
        .into())
    }
}

/// Reads one channel line the server (or another pipe client) wrote (6.4): a greeting, a
/// request or a withdrawal. The greeting is read whatever its protocol and secret: the app
/// judges them (6.3). A request names its operation and its arguments as the table holds them:
/// an operation the table does not hold is `UnknownTool`, a wrong argument `Wire` or
/// `UnknownMember`. The id is `op:<n>`; a withdrawal has none.
pub fn decode_channel_line(line: &[u8]) -> Result<ChannelMessage, OperateError> {
    let text = line_text(line)?;
    let node = json::read(text)?;
    let mut fields = Fields::root(&node)?;
    if fields.string("jsonrpc")? != JSONRPC {
        return Err(WireError::WrongType { field: "jsonrpc" }.into());
    }
    let method = fields.string("method")?;
    let message = match method.as_str() {
        METHOD_HELLO => {
            let id = request_id(fields.req("id")?, "id")?;
            let hello = fields.object("params", |params| {
                let protocol = params.u32("protocol")?;
                let secret = params.string("secret")?;
                let (server_name, server_version) = params.object("server", |server| {
                    Ok((server.string("name")?, server.string("version")?))
                })?;
                Ok(Hello {
                    protocol,
                    secret,
                    server_name,
                    server_version,
                })
            })?;
            ChannelMessage::Hello { id, hello }
        }
        METHOD_REQUEST => {
            let id = request_id(fields.req("id")?, "id")?;
            let params = fields.req("params")?;
            let operation = read_request(params)?;
            ChannelMessage::Request { id, operation }
        }
        METHOD_WITHDRAW => {
            if fields.opt("id").is_some() {
                // A notification has no id (6.4).
                return Err(OperateError::UnknownMember("id".to_owned()));
            }
            let request = fields.object("params", |params| {
                request_id(params.req("request")?, "request")
            })?;
            ChannelMessage::Withdraw { request }
        }
        _ => return Err(OperateError::UnknownMethod(method)),
    };
    closed(fields)?;
    Ok(message)
}

/// The `params` of an `operate.request`: `operation` and `arguments`, nothing else. An unknown
/// member is named by its path from the line's object (`params.arguments.extra`).
fn read_request(params: &Node<'_>) -> Result<Operation, OperateError> {
    let read = || {
        let mut fields = Fields::of(params, "params")?;
        let name = fields.string("operation")?;
        let arguments = fields.req("arguments")?;
        closed(fields)?;
        let index = super::OPERATIONS
            .iter()
            .position(|row| row.name == name)
            .ok_or(OperateError::UnknownTool(name))?;
        arguments::read(index, arguments)
    };
    read().map_err(|error| match error {
        OperateError::UnknownMember(path) => OperateError::UnknownMember(format!("params.{path}")),
        other => other,
    })
}

/// Writes one channel message (6.4): the greeting and the requests with their ids, a
/// withdrawal without one. The line is read back before it is given: a message that would not
/// read back as itself (an id that is not `op:<n>`, an argument the table refuses) or a line
/// over the bound is not written.
pub fn encode_channel_message(message: &ChannelMessage) -> Result<String, OperateError> {
    let line = match message {
        ChannelMessage::Hello { id, hello } => {
            check_id(id)?;
            envelope(Some(id), |out| {
                out.string("method", METHOD_HELLO);
                out.object("params", |params| {
                    params.number("protocol", hello.protocol);
                    params.string("secret", &hello.secret);
                    params.object("server", |server| {
                        server.string("name", &hello.server_name);
                        server.string("version", &hello.server_version);
                        Ok(())
                    })
                })
            })?
        }
        ChannelMessage::Request { id, operation } => {
            check_id(id)?;
            let arguments = arguments::write(operation)?;
            envelope(Some(id), |out| {
                out.string("method", METHOD_REQUEST);
                out.object("params", |params| {
                    params.string("operation", operation.name());
                    params.raw("arguments", &arguments);
                    Ok(())
                })
            })?
        }
        ChannelMessage::Withdraw { request } => {
            check_id(request)?;
            envelope(None, |out| {
                out.string("method", METHOD_WITHDRAW);
                out.object("params", |params| {
                    params.string("request", &request.0);
                    Ok(())
                })
            })?
        }
    };
    let line = bounded(line)?;
    if decode_channel_line(line.as_bytes()).as_ref() != Ok(message) {
        return Err(WireError::Unencodable {
            detail: "the channel message does not read back as itself".to_owned(),
        }
        .into());
    }
    Ok(line)
}

/// The server's request line for an operation read from `tools/call` (6.5): the arguments in
/// the table's order, no optional member that is absent, `debug` only when it is true.
pub fn encode_request(id: &RequestId, operation: &Operation) -> Result<String, OperateError> {
    encode_channel_message(&ChannelMessage::Request {
        id: id.clone(),
        operation: operation.clone(),
    })
}

/// `{"jsonrpc":"2.0","id":…,` then what `fill` writes. `None` writes no id (a notification).
fn envelope(
    id: Option<&RequestId>,
    fill: impl FnOnce(&mut Object<'_>) -> Result<(), WireError>,
) -> Result<String, WireError> {
    json::object(|out| {
        out.string("jsonrpc", JSONRPC);
        if let Some(id) = id {
            out.string("id", &id.0);
        }
        fill(out)
    })
}

/// The app's reply line to an `operate.request` (6.4): `result` is the result object of
/// `outcome`. A card number 0, an empty reason, facts that are not one JSON object, or a line
/// over the bound (6.3) is not written.
pub fn encode_outcome(id: &RequestId, outcome: &Outcome) -> Result<String, OperateError> {
    check_id(id)?;
    let result = result_text(outcome)?;
    bounded(envelope(Some(id), |out| {
        out.raw("result", &result);
        Ok(())
    })?)
}

/// The app's reply to a greeting it took (6.4): `{"protocol":1}`.
pub fn encode_hello_reply(id: &RequestId) -> Result<String, OperateError> {
    check_id(id)?;
    bounded(envelope(Some(id), |out| {
        out.object("result", |result| {
            result.number("protocol", CHANNEL_PROTOCOL);
            Ok(())
        })
    })?)
}

/// The app's error reply to a first message it refuses (6.3, 6.6): `code`, `message` and
/// `data` (`null`, or `{"supported":[…]}` for another protocol). `id` is the message's id;
/// `None` when the line had none the app could read (`"id":null`).
pub fn encode_channel_fault(
    id: Option<&RequestId>,
    fault: &ChannelFault,
) -> Result<String, OperateError> {
    if let Some(id) = id {
        check_id(id)?;
    }
    let line = json::object(|out| {
        out.string("jsonrpc", JSONRPC);
        match id {
            Some(id) => out.string("id", &id.0),
            None => out.null("id"),
        }
        out.object("error", |error| {
            error.number("code", fault.code());
            error.string("message", fault.message());
            match fault {
                ChannelFault::ProtocolUnsupported { supported } => {
                    error.object("data", |data| {
                        data.array("supported", |items| {
                            for protocol in supported {
                                items.number(protocol);
                            }
                            Ok(())
                        })
                    })?;
                }
                ChannelFault::TicketRefused | ChannelFault::HelloRequired => error.null("data"),
            }
            Ok(())
        })
    })?;
    bounded(line)
}

/// Reads one reply line of the app (6.4), on the server's side: the greeting's reply, an
/// answer, or the refusal of the first message. An answer's result must be in the one form
/// [`encode_outcome`] writes, so that its text is the app's bytes when the server carries it
/// on (6.5, [`super::tool_result`]).
pub fn decode_reply_line(line: &[u8]) -> Result<ChannelReply, OperateError> {
    let text = line_text(line)?;
    let node = json::read(text)?;
    let mut fields = Fields::root(&node)?;
    if fields.string("jsonrpc")? != JSONRPC {
        return Err(WireError::WrongType { field: "jsonrpc" }.into());
    }
    let id = fields.req("id")?;
    let result = fields.opt("result");
    let error = fields.opt("error");
    let reply = match (result, error) {
        (Some(result), None) => {
            let id = request_id(id, "id")?;
            if result_holds(result, "protocol") {
                let protocol = Fields::of(result, "result").and_then(|mut greeted| {
                    let protocol = greeted.u32("protocol")?;
                    Ok((protocol, greeted.finish()))
                })?;
                if let Some(unknown) = protocol.1.into_iter().next() {
                    return Err(OperateError::UnknownMember(format!("result.{unknown}")));
                }
                ChannelReply::Greeted {
                    id,
                    protocol: protocol.0,
                }
            } else {
                let outcome = decode_outcome(result.text())?;
                ChannelReply::Answered { id, outcome }
            }
        }
        (None, Some(error)) => {
            let id = if id.is_null() {
                None
            } else {
                Some(request_id(id, "id")?)
            };
            let fault = fields_fault(error)?;
            ChannelReply::Refused { id, fault }
        }
        (Some(_), Some(_)) => return Err(OperateError::UnknownMember("error".to_owned())),
        (None, None) => return Err(WireError::Missing { field: "result" }.into()),
    };
    closed(fields)?;
    Ok(reply)
}

/// Whether the object `node` has the member `key`.
fn result_holds(node: &Node<'_>, key: &str) -> bool {
    matches!(&node.kind, Kind::Object(members) if members.iter().any(|m| m.key == key))
}

/// The refusal an error reply holds: one of the three of 6.3 with its own `data`.
fn fields_fault(error: &Node<'_>) -> Result<ChannelFault, OperateError> {
    let mut fields = Fields::of(error, "error")?;
    let code = fields.req("code")?.i64("code")?;
    let message = fields.string("message")?;
    let data = fields.req("data")?;
    let fault = match code {
        -32030 => ChannelFault::TicketRefused,
        -32031 => {
            let mut inner = Fields::of(data, "data")?;
            let supported = inner
                .req("supported")?
                .items("supported")?
                .iter()
                .map(|item| item.u32("supported"))
                .collect::<Result<Vec<u32>, WireError>>()?;
            if let Some(unknown) = inner.finish().into_iter().next() {
                return Err(OperateError::UnknownMember(format!("error.data.{unknown}")));
            }
            ChannelFault::ProtocolUnsupported { supported }
        }
        -32032 => ChannelFault::HelloRequired,
        _ => return Err(WireError::WrongType { field: "code" }.into()),
    };
    if fault.message() != message {
        return Err(WireError::WrongType { field: "message" }.into());
    }
    if !matches!(fault, ChannelFault::ProtocolUnsupported { .. }) && !data.is_null() {
        return Err(WireError::WrongType { field: "data" }.into());
    }
    closed(fields)?;
    Ok(fault)
}

/// The result object of an outcome (6.4), the members in the order of its row. The same text is
/// the `result` of the app's reply line and the text of the MCP tool result.
pub(super) fn result_text(outcome: &Outcome) -> Result<String, OperateError> {
    let card = outcome.card();
    if card == 0 {
        return Err(WireError::Unencodable {
            detail: "card 0: the cards of a conversation are numbered from 1".to_owned(),
        }
        .into());
    }
    if let Outcome::Performed { facts, .. } = outcome {
        let node = json::read_value(facts.get())?;
        if !matches!(node.kind, Kind::Object(_)) {
            return Err(WireError::Unencodable {
                detail: "the facts are not one JSON object".to_owned(),
            }
            .into());
        }
    }
    if let Outcome::Unavailable { reason, .. } | Outcome::CouldNotPerform { reason, .. } = outcome {
        check_words(reason)?;
    }
    Ok(json::object(|out| {
        out.string("outcome", outcome.kind().as_str());
        out.number("card", card);
        match outcome {
            Outcome::Performed {
                approval, facts, ..
            } => {
                out.string("approval", approval.as_str());
                out.raw("facts", facts.get());
            }
            Outcome::Unavailable { reason, .. } => write_words(out, "reason", reason)?,
            Outcome::Refused { by, .. } => out.string("by", by.as_str()),
            Outcome::CouldNotPerform {
                approval, reason, ..
            } => {
                out.string("approval", approval.as_str());
                write_words(out, "reason", reason)?;
            }
            Outcome::Withdrawn { .. } => {}
        }
        Ok(())
    })?)
}

/// A pair of the screen's words: both texts there (7: no empty text in place of a word).
pub(super) fn check_words(words: &Words) -> Result<(), WireError> {
    if words.en.is_empty() || words.ko.is_empty() {
        return Err(WireError::Unencodable {
            detail: "a pair of words with an empty text".to_owned(),
        });
    }
    Ok(())
}

/// `{"en":…,"ko":…}` as the member `key`.
pub(super) fn write_words(out: &mut Object<'_>, key: &str, words: &Words) -> Result<(), WireError> {
    out.object(key, |pair| {
        pair.string("en", &words.en);
        pair.string("ko", &words.ko);
        Ok(())
    })
}

fn read_words(fields: &mut Fields<'_, '_>, key: &'static str) -> Result<Words, WireError> {
    fields.object(key, |pair| {
        let en = pair.string("en")?;
        let ko = pair.string("ko")?;
        if en.is_empty() {
            return Err(WireError::WrongType { field: "en" });
        }
        if ko.is_empty() {
            return Err(WireError::WrongType { field: "ko" });
        }
        Ok(Words { en, ko })
    })
}

/// Reads a result object of the app (6.4) as the server receives it: the outcome's members and
/// no other, the facts kept as their text. The result must be the one text [`encode_outcome`]
/// writes for the outcome read (`NotCanonical` otherwise), so that the server's tool result
/// carries the app's bytes (6.5). `channel_closed` is the server's own and is not read here.
pub fn decode_outcome(result: &str) -> Result<Outcome, OperateError> {
    let node = json::read(result)?;
    let mut fields = Fields::root(&node)?;
    let kind = fields.parsed("outcome", OutcomeKind::parse)?;
    let card = fields.u64("card")?;
    if card == 0 {
        return Err(WireError::WrongType { field: "card" }.into());
    }
    let outcome = match kind {
        OutcomeKind::Performed => {
            let approval = fields.parsed("approval", Approval::parse)?;
            let facts = fields.req("facts")?;
            if !matches!(facts.kind, Kind::Object(_)) {
                return Err(WireError::WrongType { field: "facts" }.into());
            }
            Outcome::Performed {
                card,
                approval,
                facts: facts.raw_json(),
            }
        }
        OutcomeKind::Unavailable => Outcome::Unavailable {
            card,
            reason: read_words(&mut fields, "reason")?,
        },
        OutcomeKind::Refused => Outcome::Refused {
            card,
            by: fields.parsed("by", Refusal::parse)?,
        },
        OutcomeKind::CouldNotPerform => Outcome::CouldNotPerform {
            card,
            approval: fields.parsed("approval", Approval::parse)?,
            reason: read_words(&mut fields, "reason")?,
        },
        OutcomeKind::Withdrawn => Outcome::Withdrawn { card },
        OutcomeKind::ChannelClosed => return Err(WireError::WrongType { field: "outcome" }.into()),
    };
    closed(fields)?;
    if result_text(&outcome)? != result {
        return Err(OperateError::NotCanonical);
    }
    Ok(outcome)
}

/// The facts of a result as opaque JSON (`RawJson`), for the facts builders.
pub(super) fn raw(text: String) -> Result<RawJson, OperateError> {
    Ok(RawJson::new(json::raw_value(text)?))
}
