//! The stdio MCP server (contract 59, 6.3 to 6.5): joins the conversation's pipe, greets the app,
//! answers the MCP handshake and `tools/list` from the operation table, and carries each
//! `tools/call` to the app.
//!
//! The server judges nothing. It reads a call's name and the form of its arguments
//! (`hbs_wire::operate::Operation`) and passes the call on as one `operate.request`, one at a
//! time: a call that comes while another waits for the app's answer waits in order behind it.
//! The app's answer goes back as the tool result, its bytes as the app wrote them. What the
//! server writes of its own is the contract's: the handshake's errors, the errors of a call it
//! does not pass on, and `channel_closed` once the pipe has ended. A call the agent cancels is
//! withdrawn on the pipe and never answered.
//!
//! Two threads read: one the agent's input, one the pipe. This thread does everything else, in
//! the order the reads arrived. There are no timers and no retries; the pipe is joined once.

mod link;
mod stdin;

use crate::TicketError;
use hbs_rpc::{ErrorKind, Id, Message, MessageKind, RawValue};
use hbs_wire::RawJson;
use hbs_wire::knowledge::mcp::{self, Fault, names};
use hbs_wire::operate::{
    CHANNEL_PROTOCOL, ChannelMessage, ChannelReply, Hello, MCP_LINE_BYTES, Operation, RequestId,
    SERVER_NAME, ServerFault, Ticket, channel_closed_result, check_mcp_id, decode_reply_line,
    encode_channel_message, encode_request, initialize, operation_of_tool_call, tool_call_fault,
    tool_list, tool_result,
};
use link::{AppLine, Client};
use serde_json::Value;
use std::collections::VecDeque;
use std::io::{BufRead, Write};
use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::mpsc;
use stdin::{Admission, Frame};

/// The server's version in `serverInfo` and in its greeting.
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The MCP notification by which the agent cancels one of its requests (6.5).
const CANCELLED: &str = "notifications/cancelled";
/// The member of its params that names the request.
const REQUEST_ID: &str = "requestId";
/// How many reads may wait for this thread.
const INPUT_QUEUE: usize = 16;
/// How many calls may wait behind the one the app has; the agent's input is not read while
/// they are this many.
const QUEUED_CALLS: usize = 16;

/// Why the server stopped other than at the end of its input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServeError {
    /// Reading the MCP input or writing the output failed: the system's text.
    Io(String),
}

impl std::fmt::Display for ServeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServeError::Io(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for ServeError {}

fn io_error(error: std::io::Error) -> ServeError {
    ServeError::Io(error.to_string())
}

/// What the loop reads, from the agent or from the app.
#[derive(Debug)]
enum Input {
    Agent(Frame),
    App(AppLine),
}

/// Serves one conversation's operation tools on `input` and `output` until `input` ends.
/// `diagnostics` takes the server's own lines (stderr). A ticket that could not be read makes
/// the MCP handshake fail with its cause.
///
/// `input` is read on a thread of its own (a cancellation must be read while a call waits for
/// the app), so it is `Send + 'static`: the binary passes a buffered `stdin()`.
pub fn serve(
    ticket: Result<Ticket, TicketError>,
    input: impl BufRead + Send + 'static,
    mut output: impl Write,
    mut diagnostics: impl Write,
) -> Result<(), ServeError> {
    let (events, inputs) = mpsc::sync_channel(INPUT_QUEUE);
    let admission = Arc::new(Admission::new());
    stdin::start(input, events.clone(), Arc::clone(&admission)).map_err(io_error)?;
    let mut session = Session {
        phase: Phase::New,
        channel: join(ticket, events),
        initialize: None,
        calling: None,
        queued: VecDeque::new(),
        next: NonZeroU64::new(2),
        admission,
    };
    let mut out = Out {
        output: &mut output,
        diagnostics: &mut diagnostics,
    };
    let ended = loop {
        let Ok(input) = inputs.recv() else {
            break Ok(());
        };
        let step = match input {
            Input::Agent(Frame::End) => break Ok(()),
            Input::Agent(Frame::Failed(text)) => break Err(ServeError::Io(text)),
            Input::Agent(frame) => session.agent(frame, &mut out),
            Input::App(line) => session.app(line, &mut out),
        };
        if let Err(error) = step {
            break Err(error);
        }
    };
    session.close_channel();
    ended
}

/// The pipe's state.
enum Channel {
    /// The greeting is written; its answer has not come.
    Greeting(Client),
    Open(Client),
    /// The handshake fails with this cause; the pipe was never open.
    Unavailable(ServerFault),
    /// The pipe was open and has ended; the server does not join it again.
    Closed,
}

/// Reads the ticket's pipe, joins it and writes the greeting `op:1` (6.3, 6.4).
fn join(ticket: Result<Ticket, TicketError>, events: mpsc::SyncSender<Input>) -> Channel {
    let unavailable =
        |detail: String| Channel::Unavailable(ServerFault::ChannelUnavailable { detail });
    let ticket = match ticket {
        Ok(ticket) => ticket,
        Err(error) => {
            return Channel::Unavailable(ServerFault::TicketUnavailable {
                detail: error.to_string(),
            });
        }
    };
    let client = match Client::open(&ticket.pipe) {
        Ok(client) => client,
        Err(error) => return unavailable(error.to_string()),
    };
    let hello = ChannelMessage::Hello {
        id: RequestId::nth(NonZeroU64::MIN),
        hello: Hello {
            protocol: CHANNEL_PROTOCOL,
            secret: ticket.secret,
            server_name: SERVER_NAME.to_owned(),
            server_version: VERSION.to_owned(),
        },
    };
    let written = encode_channel_message(&hello)
        .map_err(|error| error.to_string())
        .and_then(|line| client.write_line(&line).map_err(|error| error.to_string()))
        .and_then(|()| client.read_into(events).map_err(|error| error.to_string()));
    match written {
        Ok(()) => Channel::Greeting(client),
        Err(detail) => {
            // The handshake fails with `detail`. A reader that did not start stops nothing; the
            // handle closes with `client` either way.
            let _ = client.stop();
            unavailable(detail)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    New,
    AwaitingInitialized,
    Ready,
    /// `initialize` failed or is waiting for the greeting's answer.
    Failed,
}

/// A `tools/call` the server passes on: its MCP id (as parsed and as received) and the
/// operation read from it.
struct Call {
    id: Id,
    raw_id: Box<RawValue>,
    operation: Operation,
}

/// The call the app has: its pipe id, and whether the agent cancelled it (its answer is then
/// dropped).
struct Calling {
    call: Call,
    pipe: RequestId,
    cancelled: bool,
}

struct Session {
    phase: Phase,
    channel: Channel,
    /// An `initialize` that waits for the greeting's answer: its id and result.
    initialize: Option<(Box<RawValue>, Value)>,
    calling: Option<Calling>,
    queued: VecDeque<Call>,
    /// The number of the next pipe request (`op:<n>`; the greeting was 1). `None` once the
    /// numbers are used up.
    next: Option<NonZeroU64>,
    admission: Arc<Admission>,
}

struct Out<'a, O, D> {
    output: &'a mut O,
    diagnostics: &'a mut D,
}

impl<O: Write, D: Write> Out<'_, O, D> {
    /// Writes one MCP line. A line over the frame bound is not written: in its place goes
    /// contract 41's answer for a reply that cannot be made within the bound (-32014, no id).
    fn line(&mut self, line: String) -> Result<(), ServeError> {
        let line = if line.len() > MCP_LINE_BYTES {
            mcp::failure(None, too_long())
        } else {
            line
        };
        writeln!(self.output, "{line}").map_err(io_error)?;
        self.output.flush().map_err(io_error)
    }

    fn note(&mut self, text: std::fmt::Arguments<'_>) -> Result<(), ServeError> {
        writeln!(self.diagnostics, "{text}").map_err(io_error)
    }
}

/// Contract 41's error of a reply that cannot be written within the frame bound.
fn too_long() -> Fault {
    Fault::new(-32014, "response_id_limit")
}

/// The JSON of a body the codec wrote, for contract 41's reply line (a body of strings, flags,
/// arrays and objects: its bytes come back as they were).
fn value(body: &RawJson) -> Result<Value, String> {
    serde_json::from_str(body.get()).map_err(|error| error.to_string())
}

impl Session {
    fn agent<O: Write, D: Write>(
        &mut self,
        frame: Frame,
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        match frame {
            Frame::Line(bytes) => self.message(&bytes, out),
            Frame::Oversized => out.line(mcp::failure(
                None,
                Fault::new(-32013, "request_frame_limit"),
            )),
            Frame::Unterminated => {
                out.line(mcp::failure(None, Fault::new(-32600, "unterminated_frame")))
            }
            // The loop ends at these before they come here.
            Frame::End | Frame::Failed(_) => Ok(()),
        }
    }

    /// One MCP line of the agent, read as contract 41 reads it.
    fn message<O: Write, D: Write>(
        &mut self,
        bytes: &[u8],
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        let message = match Message::parse(bytes) {
            Ok(message) => message,
            Err(error) => {
                let (code, title) = match error.kind {
                    ErrorKind::DuplicateKey => (-32011, "duplicate_key"),
                    ErrorKind::InvalidJson | ErrorKind::InvalidUtf8 => (-32700, "parse_error"),
                    _ => (-32600, "invalid_request"),
                };
                return out.line(mcp::failure(
                    None,
                    Fault::new(code, title).with_excerpt(&error.excerpt),
                ));
            }
        };
        match &message.kind {
            MessageKind::Notification { method } => self.notification(&message, method, out),
            MessageKind::Response { .. } => out.note(format_args!("ignored response")),
            MessageKind::Request { id, method } => {
                // MCP takes no null or fractional ids (contract 41).
                let valid = match id {
                    Id::String(_) => true,
                    Id::Number(number) => number
                        .strip_prefix('-')
                        .unwrap_or(number)
                        .bytes()
                        .all(|byte| byte.is_ascii_digit()),
                    Id::Null => false,
                };
                if !valid {
                    return out.line(mcp::failure(None, Fault::new(-32600, "invalid_id")));
                }
                let Some(raw_id) = message.field("id") else {
                    return out.line(mcp::failure(None, Fault::new(-32600, "missing_id")));
                };
                self.request(id.clone(), raw_id.to_owned(), method, &message, out)
            }
        }
    }

    fn notification<O: Write, D: Write>(
        &mut self,
        message: &Message,
        method: &str,
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        let params = message.field(names::PARAMS);
        if method == names::NOTIFICATIONS_INITIALIZED
            && self.phase == Phase::AwaitingInitialized
            && mcp::params(params).is_ok_and(|params| mcp::empty(&params).is_ok())
        {
            self.phase = Phase::Ready;
            return Ok(());
        }
        if method == CANCELLED {
            return match params.and_then(cancelled_id) {
                Some(id) => self.cancel(&id, out),
                None => out.note(format_args!("ignored cancellation without a request id")),
            };
        }
        out.note(format_args!("ignored notification: {method}"))
    }

    /// One request of the agent, `id` as parsed and `owned_id` as received.
    fn request<O: Write, D: Write>(
        &mut self,
        id: Id,
        owned_id: Box<RawValue>,
        method: &str,
        message: &Message,
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        let raw_id = owned_id.as_ref();
        let raw_params = message.field(names::PARAMS);
        let params = match mcp::params(raw_params) {
            Ok(params) => params,
            Err(fault) => {
                if method == names::INITIALIZE && self.phase == Phase::New {
                    self.phase = Phase::Failed;
                }
                return out.line(mcp::failure(Some(raw_id), fault));
            }
        };
        if method == names::PING {
            return out.line(match mcp::empty(&params) {
                Ok(()) => mcp::success(raw_id, &Value::Object(serde_json::Map::new())),
                Err(fault) => mcp::failure(Some(raw_id), fault),
            });
        }
        if method == names::INITIALIZE {
            if self.phase != Phase::New {
                return out.line(mcp::failure(
                    Some(raw_id),
                    Fault::new(-32010, "initialize_repeated"),
                ));
            }
            self.phase = Phase::Failed;
            let result = match initialize(&params, VERSION) {
                Ok(result) => result,
                Err(fault) => return out.line(mcp::failure(Some(raw_id), fault)),
            };
            return match &self.channel {
                Channel::Greeting(_) => {
                    self.initialize = Some((owned_id, result));
                    Ok(())
                }
                Channel::Unavailable(fault) => out.line(mcp::failure(Some(raw_id), fault.fault())),
                Channel::Open(_) | Channel::Closed => {
                    self.phase = Phase::AwaitingInitialized;
                    out.line(mcp::success(raw_id, &result))
                }
            };
        }
        if method != names::TOOLS_LIST && method != names::TOOLS_CALL {
            return out.line(mcp::failure(
                Some(raw_id),
                Fault::new(-32601, "method_not_found"),
            ));
        }
        if self.phase != Phase::Ready {
            return out.line(mcp::failure(
                Some(raw_id),
                Fault::new(-32010, "initialize_incomplete"),
            ));
        }
        if method == names::TOOLS_LIST {
            if let Err(fault) = mcp::empty(&params) {
                return out.line(mcp::failure(Some(raw_id), fault));
            }
            let list = tool_list()
                .map_err(|error| error.to_string())
                .and_then(|list| value(&list));
            return match list {
                Ok(list) => out.line(mcp::success(raw_id, &list)),
                Err(text) => {
                    out.note(format_args!("the tool list was not written: {text}"))?;
                    out.line(mcp::failure(None, too_long()))
                }
            };
        }
        // tools/call: the id's length first (6.5), then the name and the arguments' form.
        if let Err(fault) = check_mcp_id(raw_id.get()) {
            return out.line(mcp::failure(None, fault.fault()));
        }
        let operation = match operation_of_tool_call(raw_params.map_or("{}", RawValue::get)) {
            Ok(operation) => operation,
            Err(error) => return out.line(mcp::failure(Some(raw_id), tool_call_fault(&error))),
        };
        let call = Call {
            id,
            raw_id: owned_id,
            operation,
        };
        if matches!(self.channel, Channel::Closed) {
            return answer_closed(&call, out);
        }
        self.queued.push_back(call);
        self.admit();
        self.send_next(out)
    }

    /// The agent cancelled `id`: the call the app has is withdrawn and its answer dropped; a
    /// call that waits behind it is dropped before it reaches the app. Neither is answered
    /// (6.5). A cancellation of an answered or unknown request is dropped.
    fn cancel<O: Write, D: Write>(
        &mut self,
        id: &Id,
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        if let Some(at) = self.queued.iter().position(|call| call.id == *id) {
            self.queued.remove(at);
            self.admit();
            return Ok(());
        }
        let calling = self
            .calling
            .as_mut()
            .filter(|calling| calling.call.id == *id && !calling.cancelled);
        let Some(calling) = calling else {
            return out.note(format_args!(
                "ignored cancellation of a request that is not waiting"
            ));
        };
        calling.cancelled = true;
        let withdraw = ChannelMessage::Withdraw {
            request: calling.pipe.clone(),
        };
        let written = match &self.channel {
            Channel::Open(client) => encode_channel_message(&withdraw)
                .map_err(|error| error.to_string())
                .and_then(|line| client.write_line(&line).map_err(|error| error.to_string())),
            _ => Ok(()),
        };
        match written {
            Ok(()) => Ok(()),
            Err(text) => self.channel_ended(&text, out),
        }
    }

    /// Opens or closes the agent's input as the queue of waiting calls has room.
    fn admit(&self) {
        self.admission.set(self.queued.len() < QUEUED_CALLS);
    }

    /// Passes the next waiting call on, when the app has none.
    fn send_next<O: Write, D: Write>(&mut self, out: &mut Out<'_, O, D>) -> Result<(), ServeError> {
        while self.calling.is_none() {
            let Some(call) = self.queued.pop_front() else {
                return Ok(());
            };
            self.admit();
            let Channel::Open(client) = &self.channel else {
                // Closed: every waiting call is answered by the server.
                answer_closed(&call, out)?;
                continue;
            };
            let Some(number) = self.next else {
                answer_closed(&call, out)?;
                return self.channel_ended("the request ids of the channel are used up", out);
            };
            let pipe = RequestId::nth(number);
            let line = match encode_request(&pipe, &call.operation) {
                Ok(line) => line,
                // The request would be over the channel's line bound (6.3): the call does not
                // reach the app.
                Err(error) => {
                    out.note(format_args!("a call was not passed on: {error}"))?;
                    out.line(mcp::failure(
                        Some(&call.raw_id),
                        Fault::new(-32013, "request_frame_limit"),
                    ))?;
                    continue;
                }
            };
            self.next = number.checked_add(1);
            let written = client.write_line(&line);
            self.calling = Some(Calling {
                call,
                pipe,
                cancelled: false,
            });
            if let Err(error) = written {
                return self.channel_ended(&error.to_string(), out);
            }
        }
        Ok(())
    }

    fn app<O: Write, D: Write>(
        &mut self,
        line: AppLine,
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        match line {
            AppLine::Line(bytes) => self.reply(&bytes, out),
            AppLine::Unreadable(excerpt) => {
                out.note(format_args!("unreadable line of the app: {excerpt}"))?;
                self.channel_ended("the app wrote a line the server does not read", out)
            }
            AppLine::End(text) => self.channel_ended(&text, out),
        }
    }

    /// One line of the app: the greeting's answer, or the answer to the call it has.
    fn reply<O: Write, D: Write>(
        &mut self,
        bytes: &[u8],
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        let reply = decode_reply_line(bytes);
        if let Channel::Greeting(_) = self.channel {
            let refused = match reply {
                Ok(ChannelReply::Greeted { id, protocol })
                    if id == RequestId::nth(NonZeroU64::MIN) && protocol == CHANNEL_PROTOCOL =>
                {
                    None
                }
                Ok(ChannelReply::Refused { fault, .. }) => {
                    Some(ServerFault::GreetingRefused(fault))
                }
                Ok(other) => Some(ServerFault::ChannelUnavailable {
                    detail: format!("the app answered the greeting with {other:?}"),
                }),
                Err(error) => Some(ServerFault::ChannelUnavailable {
                    detail: error.to_string(),
                }),
            };
            match refused {
                None => {
                    if let Channel::Greeting(client) =
                        std::mem::replace(&mut self.channel, Channel::Closed)
                    {
                        self.channel = Channel::Open(client);
                    }
                }
                Some(fault) => {
                    self.close_channel();
                    self.channel = Channel::Unavailable(fault);
                }
            }
            return self.greeted(out);
        }
        if !matches!(self.channel, Channel::Open(_)) {
            return out.note(format_args!("ignored line of a closed channel"));
        }
        let (id, outcome) = match reply {
            Ok(ChannelReply::Answered { id, outcome }) => (id, outcome),
            Ok(other) => return out.note(format_args!("ignored line of the app: {other:?}")),
            Err(error) => {
                out.note(format_args!("unreadable answer of the app: {error}"))?;
                return self.channel_ended("the app wrote an answer the server does not read", out);
            }
        };
        let Some(calling) = self.calling.take_if(|calling| calling.pipe == id) else {
            return out.note(format_args!(
                "ignored answer to no waiting request: {}",
                id.0
            ));
        };
        if !calling.cancelled {
            let line = tool_result(&outcome)
                .map_err(|error| error.to_string())
                .and_then(|result| value(&result))
                .map(|result| mcp::success(&calling.call.raw_id, &result));
            match line {
                Ok(line) => out.line(line)?,
                Err(text) => {
                    out.note(format_args!("the answer was not carried: {text}"))?;
                    out.line(mcp::failure(None, too_long()))?;
                }
            }
        }
        self.send_next(out)
    }

    /// Answers the `initialize` that waited for the greeting's answer.
    fn greeted<O: Write, D: Write>(&mut self, out: &mut Out<'_, O, D>) -> Result<(), ServeError> {
        let Some((raw_id, result)) = self.initialize.take() else {
            return Ok(());
        };
        match &self.channel {
            Channel::Unavailable(fault) => out.line(mcp::failure(Some(&raw_id), fault.fault())),
            _ => {
                self.phase = Phase::AwaitingInitialized;
                out.line(mcp::success(&raw_id, &result))
            }
        }
    }

    /// The pipe ended (its end, a failed write, a line the server does not read): it is closed
    /// and not joined again. The call the app had and every waiting call are answered
    /// `channel_closed`, but a cancelled one. Before the greeting's answer the handshake fails
    /// with the cause.
    fn channel_ended<O: Write, D: Write>(
        &mut self,
        cause: &str,
        out: &mut Out<'_, O, D>,
    ) -> Result<(), ServeError> {
        match self.channel {
            Channel::Greeting(_) => {
                self.close_channel();
                self.channel = Channel::Unavailable(ServerFault::ChannelUnavailable {
                    detail: cause.to_owned(),
                });
                return self.greeted(out);
            }
            Channel::Open(_) => {
                out.note(format_args!("the operation channel ended: {cause}"))?;
                self.close_channel();
            }
            Channel::Unavailable(_) | Channel::Closed => return Ok(()),
        }
        if let Some(calling) = self.calling.take()
            && !calling.cancelled
        {
            answer_closed(&calling.call, out)?;
        }
        while let Some(call) = self.queued.pop_front() {
            answer_closed(&call, out)?;
        }
        self.admit();
        Ok(())
    }

    /// Stops the pipe's reader and closes the server's end (once the reader has stopped). The
    /// state becomes `Closed`; an unavailable channel stays as it is.
    fn close_channel(&mut self) {
        match std::mem::replace(&mut self.channel, Channel::Closed) {
            Channel::Greeting(client) | Channel::Open(client) => {
                // When the stop cannot be signalled, the reader ends at the pipe's end or when
                // this process ends; nothing waits for it.
                let _ = client.stop();
            }
            other => self.channel = other,
        }
    }
}

/// The server's own result for a call that reaches no app (6.5).
fn answer_closed<O: Write, D: Write>(
    call: &Call,
    out: &mut Out<'_, O, D>,
) -> Result<(), ServeError> {
    let result = channel_closed_result()
        .map_err(|error| error.to_string())
        .and_then(|result| value(&result));
    match result {
        Ok(result) => out.line(mcp::success(&call.raw_id, &result)),
        Err(text) => {
            out.note(format_args!("the closed result was not written: {text}"))?;
            out.line(mcp::failure(None, too_long()))
        }
    }
}

/// The id a cancellation names (`requestId`), read as JSON-RPC ids are read: a string by its
/// text, a number by its token.
fn cancelled_id(params: &RawValue) -> Option<Id> {
    let fields = hbs_rpc::object_fields(params).ok()?;
    let raw = fields.get(REQUEST_ID)?.get();
    if raw.starts_with('"') {
        return serde_json::from_str(raw).ok().map(Id::String);
    }
    if raw.starts_with(|c: char| c == '-' || c.is_ascii_digit()) {
        return Some(Id::Number(raw.to_owned()));
    }
    None
}
