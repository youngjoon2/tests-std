use hbs_rpc::{ErrorKind, Id, Message, MessageKind};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

use hbs_wire::knowledge::Snapshot;
use hbs_wire::knowledge::mcp::{self, Fault, ToolCall};

/// The MCP transport admits one contract-10 frame per request.
pub const MAX_REQUEST_BYTES: usize = hbs_rpc::MAX_LINE_BYTES;

#[derive(PartialEq, Eq)]
enum Phase {
    New,
    AwaitingInitialized,
    Ready,
    Failed,
}
struct Session {
    snapshot: io::Result<Snapshot>,
    phase: Phase,
    bindings: std::cell::OnceCell<Result<hbs_wire::knowledge::Bindings, String>>,
}
impl Session {
    fn request(&mut self, method: &str, p: mcp::Params) -> Result<Value, Fault> {
        if method == mcp::names::PING {
            mcp::empty(&p)?;
            return Ok(json!({}));
        }
        if method == mcp::names::INITIALIZE {
            if self.phase != Phase::New {
                return Err(Fault::new(-32010, "Initialization already attempted"));
            }
            self.phase = Phase::Failed;
            let reply = mcp::initialize(&p)?;
            self.available()?;
            self.phase = Phase::AwaitingInitialized;
            return Ok(reply);
        }
        if !matches!(method, mcp::names::TOOLS_LIST | mcp::names::TOOLS_CALL) {
            return Err(Fault::new(-32601, "Method not found"));
        }
        if self.phase != Phase::Ready {
            return Err(Fault::new(-32010, "Initialization incomplete"));
        }
        if method == mcp::names::TOOLS_LIST {
            mcp::empty(&p)?;
            return Ok(mcp::tool_list());
        }
        let payload = match mcp::tool_call(&p)? {
            ToolCall::Page(offset) => {
                let page = self
                    .available()?
                    .page(offset)
                    .map_err(|e| Fault::invalid().detail(json!(e.to_string())))?;
                serde_json::to_string(&page)
                    .map_err(|_| Fault::new(-32603, "Page encoding failed"))?
            }
            call @ (ToolCall::Check(text) | ToolCall::Plan(text)) => {
                let snapshot = self.available()?;
                let bindings = self
                    .bindings
                    .get_or_init(|| snapshot.bindings())
                    .as_ref()
                    .map_err(|why| {
                        Fault::new(-32020, "Static declarations unavailable").detail(json!(why))
                    })?;
                super::calculate::query(
                    snapshot,
                    bindings,
                    text,
                    matches!(call, ToolCall::Plan(_)),
                )?
            }
        };
        Ok(mcp::content(payload))
    }
    fn available(&self) -> Result<&Snapshot, Fault> {
        self.snapshot.as_ref().map_err(|error| {
            Fault::new(-32020, "Snapshot unavailable").detail(json!(error.to_string()))
        })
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
                return Ok(Some(mcp::failure(
                    None,
                    Fault::new(code, title).detail(json!({"excerpt":error.excerpt})),
                )));
            }
        };
        match &message.kind {
            MessageKind::Notification { method } => {
                match mcp::params(message.field(mcp::names::PARAMS)) {
                    Ok(p)
                        if method == mcp::names::NOTIFICATIONS_INITIALIZED
                            && self.phase == Phase::AwaitingInitialized
                            && mcp::empty(&p).is_ok() =>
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
                    return Ok(Some(mcp::failure(
                        None,
                        Fault::new(-32600, "Invalid request id"),
                    )));
                }
                let Some(id) = message.field("id") else {
                    return Ok(Some(mcp::failure(
                        None,
                        Fault::new(-32600, "Missing request id"),
                    )));
                };
                let result = match mcp::params(message.field(mcp::names::PARAMS)) {
                    Ok(p) => self.request(method, p),
                    Err(fault) => {
                        if method == mcp::names::INITIALIZE && self.phase == Phase::New {
                            self.phase = Phase::Failed;
                        }
                        Err(fault)
                    }
                };
                let reply = match result {
                    Ok(body) => mcp::success(id, &body),
                    Err(fault) => mcp::failure(Some(id), fault),
                };
                if reply.len() > hbs_rpc::MAX_LINE_BYTES {
                    return Ok(Some(mcp::failure(
                        Some(id),
                        Fault::new(-32014, "Response exceeds frame limit"),
                    )));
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
    snapshot: io::Result<Snapshot>,
    mut input: impl BufRead,
    mut output: impl Write,
    mut diagnostics: impl Write,
) -> io::Result<()> {
    let mut session = Session {
        snapshot,
        phase: Phase::New,
        bindings: std::cell::OnceCell::new(),
    };
    while let Some(frame) = frame(&mut input)? {
        let reply = match frame {
            Frame::Line(bytes) => session.line(&bytes, &mut diagnostics)?,
            Frame::Oversized => Some(mcp::failure(
                None,
                Fault::new(-32013, "Input line exceeds limit"),
            )),
            Frame::Unterminated => {
                Some(mcp::failure(None, Fault::new(-32600, "EOF before newline")))
            }
        };
        if let Some(reply) = reply {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}
