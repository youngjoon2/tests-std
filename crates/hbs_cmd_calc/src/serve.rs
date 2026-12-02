//! Bundle D on this process's stdin and stdout (`hbs_wire.md` 32 and "P2-C"; `hbs_catalog.md`,
//! "계산 코드 명령 팩 `calc`"): `initialize`, then `command.run` after `command.run`, each answered
//! in the order it came, until stdin ends.
//!
//! The program sends no request of its own: a computed command has no callback (ADR 0059 2).
//! Events are taken one at a time and every answer is written before the next request is taken,
//! so when the end of stdin is seen every request before it has its answer; then the output is
//! closed and the process ends with exit code 0 by itself (CALC-N2 acceptance 4). Exit code 1:
//! the connection broke (an answer could not be written or encoded, the input failed). There is
//! no other end, no setting and no environment variable.
//!
//! The waits have no limit (`block_on`, as `hbs-sim.exe` waits): the host bounds a command
//! process by its own real-time limit and ends its tree.

use std::io::Write;
use std::process::ExitCode;

use futures::StreamExt;
use futures::executor::block_on;
use hbs_rpc::{
    DevicePolicy, EndReason, Event, Events, Intake, Message, MessageKind, Outcome, RawValue, Server,
};
use hbs_wire::command::{CommandOutput, ComputedValue, Finished, Method, Run};
use hbs_wire::device::{
    self, Body, ErrorData, ErrorKind, ErrorObject, Initialize, Initialized, PeerInfo, value_to_wire,
};
use hbs_wire::{Known, PROTOCOL, WireError};

use crate::calc::{self, Refusal, Stop};

/// `adapter.name` of the answer to `initialize` (the hand transcript `fixtures/s11/calc/`).
const PROGRAM_NAME: &str = "hbs-cmd-calc";

/// `adapter.version`: the package version of this build. The reference transcripts mask it.
const PROGRAM_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The one output every calc command declares.
const OUTPUT: &str = "value";

/// Every request is normal; a notification may be dropped (the host sends none to a command
/// program); a response pairs with nothing, since this program sends no request.
fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Notification { .. } => Intake::Lossy,
        MessageKind::Request { .. } | MessageKind::Response { .. } => Intake::Normal,
    }
}

/// Serves stdin and stdout until stdin ends (0) or the connection breaks (1).
pub fn run() -> ExitCode {
    let policy = DevicePolicy {
        classify,
        reserve: 0,
    };
    let (server, events) = match hbs_rpc::serve_stdio(policy) {
        Ok(served) => served,
        Err(error) => {
            note(&format!("stdin and stdout cannot be served: {error}"));
            return ExitCode::from(1);
        }
    };
    let ended = serve(&server, events);
    // The answers already accepted are written, then the output closes.
    server.close_output();
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            note(&why);
            ExitCode::from(1)
        }
    }
}

/// Answers the requests in the order they come until the end of stdin (`Ok`), or until the
/// connection breaks (`Err`, with why).
fn serve(server: &Server, mut events: Events) -> Result<(), String> {
    let mut session = Session::default();
    loop {
        let Some(event) = block_on(events.next()) else {
            return Err("the event stream ended without an end reason".to_owned());
        };
        match event {
            Event::Message(message) => match &message.kind {
                MessageKind::Request { id, method } => {
                    let body = match session.answer(method, message.field("params")) {
                        Ok(result) => Ok(result),
                        Err(refusal) => Err(error_body(&refusal).map_err(|error| {
                            format!("the error answer to {method} cannot be encoded: {error:?}")
                        })?),
                    };
                    let outcome = match &body {
                        Ok(result) => Outcome::Result(result),
                        Err(error) => Outcome::Error(error),
                    };
                    let receipt = server
                        .respond(id, outcome)
                        .map_err(|error| format!("the answer cannot be queued: {error}"))?;
                    block_on(receipt)
                        .map_err(|error| format!("the answer cannot be written: {error}"))?;
                }
                MessageKind::Notification { method } => {
                    note(&format!("a notification {method} is not answered"));
                }
                MessageKind::Response { id, .. } => {
                    note(&format!(
                        "a response {id:?} pairs with no request of this program"
                    ));
                }
            },
            Event::Fault(error) => note(&format!("a line is not taken: {error}")),
            Event::Dropped(count) => note(&format!(
                "dropped {} notifications and {} malformed lines",
                count.messages, count.faults
            )),
            Event::Stderr(_) | Event::StderrDropped(_) => {
                note("an event of a launched child's stderr is not expected here");
            }
            Event::Ended(EndReason::InputClosed) => return Ok(()),
            Event::Ended(reason) => return Err(format!("the connection ended: {reason:?}")),
        }
    }
}

/// What the connection has agreed so far.
#[derive(Default)]
struct Session {
    /// Whether an `initialize` was answered.
    greeted: bool,
}

impl Session {
    /// The result body of one request, or the refusal its error answer says.
    fn answer(
        &mut self,
        method: &str,
        params: Option<&RawValue>,
    ) -> Result<Box<RawValue>, Refusal> {
        if method == device::Method::Initialize.as_str() {
            return self.initialize(params);
        }
        if method == Method::Run.as_str() {
            if !self.greeted {
                return Err(rejected("command.run before initialize".to_owned()));
            }
            return command(params);
        }
        Err(Refusal {
            kind: ErrorKind::Unsupported,
            detail: format!("{method} is not a method of a code command program"),
        })
    }

    /// `initialize`: protocol 1, once. The answer echoes the pack digest the host greets with:
    /// this program does not read its pack's files.
    fn initialize(&mut self, params: Option<&RawValue>) -> Result<Box<RawValue>, Refusal> {
        let request: Initialize = read(params)?;
        if request.protocol != PROTOCOL {
            return Err(rejected(format!(
                "protocol {} is not protocol {PROTOCOL}",
                request.protocol
            )));
        }
        if self.greeted {
            return Err(rejected("initialize after initialize".to_owned()));
        }
        let body = Initialized {
            protocol: PROTOCOL,
            adapter: PeerInfo {
                name: PROGRAM_NAME.to_owned(),
                version: PROGRAM_VERSION.to_owned(),
            },
            manifest_sha256: request.manifest_sha256,
            eof_deadline_ms: None,
            latency_bound_ms: None,
        }
        .encode()
        .map_err(|error| rejected(format!("the answer cannot be encoded: {error:?}")))?;
        self.greeted = true;
        Ok(body)
    }
}

/// `command.run`: the result of the calculation (`done` with its one output, or `failed` with
/// the reason's word in `detail`), or the refusal of the call.
fn command(params: Option<&RawValue>) -> Result<Box<RawValue>, Refusal> {
    let run: Run = read(params)?;
    if !run.roles.is_empty() {
        return Err(rejected("a calc command takes no role".to_owned()));
    }
    let finished = match calc::run(&run.command, &run.args) {
        Ok(value) => {
            let spelled = value_to_wire(&value)
                .map_err(|error| rejected(format!("the value cannot be encoded: {error:?}")))?;
            Finished {
                outcome: Known::Known(device::Outcome::Done),
                outputs: vec![(
                    OUTPUT.to_owned(),
                    CommandOutput::Computed(ComputedValue {
                        value: spelled.value,
                        unit: spelled.unit,
                        kind: spelled.kind,
                    }),
                )],
                detail: None,
            }
        }
        Err(Stop::Failed(failure)) => Finished {
            outcome: Known::Known(device::Outcome::Failed),
            outputs: Vec::new(),
            detail: Some(failure.word().to_owned()),
        },
        Err(Stop::Refused(refusal)) => return Err(refusal),
    };
    finished
        .encode()
        .map_err(|error| rejected(format!("the result cannot be encoded: {error:?}")))
}

fn rejected(detail: String) -> Refusal {
    Refusal {
        kind: ErrorKind::Rejected,
        detail,
    }
}

/// The params of a request as `T`: present, of its shape, with no member this version does not
/// know.
fn read<T: Body>(params: Option<&RawValue>) -> Result<T, Refusal> {
    let params = params.ok_or_else(|| rejected("the request has no params".to_owned()))?;
    let received = T::decode(params)
        .map_err(|error| rejected(format!("the params are not understood: {error:?}")))?;
    if !received.unknown_fields.is_empty() {
        return Err(rejected(format!(
            "the params hold members this program does not know: {}",
            received.unknown_fields.join(", ")
        )));
    }
    Ok(received.value)
}

/// The error body of a refusal: its kind's code and spelling, and its text as `detail`.
fn error_body(refusal: &Refusal) -> Result<Box<RawValue>, WireError> {
    ErrorObject {
        code: refusal.kind.code(),
        message: refusal.kind.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(refusal.kind),
            detail: Some(refusal.detail.clone()),
        },
    }
    .encode()
}

/// One line on stderr, `hbs-cmd-calc: <text>`; a control character is written as its control
/// picture, so the line stays one line. A failed write to stderr leaves no place to report to.
fn note(text: &str) {
    let line: String = text
        .chars()
        .map(|letter| match u32::from(letter) {
            code @ 0..=0x1f => char::from_u32(0x2400 + code).unwrap_or(letter),
            0x7f => '\u{2421}',
            _ => letter,
        })
        .collect();
    let _ = writeln!(std::io::stderr().lock(), "{PROGRAM_NAME}: {line}");
}
