//! Serving protocol bundle A on this process's stdin and stdout (`hbs_sim.md` sections 20 and
//! 23).
//!
//! Events are taken one at a time, in the order they arrive. A request gets exactly one answer,
//! and the next event is taken only after that answer is written (its `Receipt`): so the
//! answers follow the requests, and when the end of stdin is seen every request before it has
//! been answered. Events and receipts are awaited without a limit (`block_on`, OD-38): the
//! twins never wait, and `hbs.exe` bounds the simulator with its own real-time limit.

use futures::StreamExt;
use futures::executor::block_on;
use hbs_rpc::{
    DevicePolicy, EndReason, Event, Events, Intake, Message, MessageKind, Outcome, Server,
};
use hbs_wire::device::{MessageClass, Method};
use std::io::Write;

use crate::session::{Answer, Session};
use crate::text;

/// Why serving ended other than cleanly (`hbs_sim.md` section 23, exit code 1).
#[derive(Debug)]
pub struct TransportFailure(pub String);

/// The intake class of a received message (`hbs_sim.md` section 20): `device.safe` is urgent,
/// every other request is normal (also a method outside bundle A, which still gets an
/// answer), and a notification may be dropped.
fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Request { method, .. } => {
            match Method::parse(method).map(|method| method.class()) {
                Some(MessageClass::Urgent) => Intake::Urgent,
                _ => Intake::Normal,
            }
        }
        MessageKind::Notification { .. } => Intake::Lossy,
        // The served side sends no request, so a response pairs with nothing; it arrives as
        // an `UnknownId` fault, as the other events about parsed messages, which are normal.
        MessageKind::Response { .. } => Intake::Normal,
    }
}

/// The receive classes of this host's connection.
pub fn policy() -> DevicePolicy {
    DevicePolicy { classify }
}

/// Serves `session` until `shutdown` has been answered or stdin has ended. `Ok` is the clean
/// end of the session (exit code 0); the output is closed in both cases.
pub fn serve(
    server: &Server,
    mut events: Events,
    mut session: Session,
) -> Result<(), TransportFailure> {
    loop {
        let Some(event) = block_on(events.next()) else {
            return Err(TransportFailure(
                "the event stream ended without an end reason (the receive queue overflowed)"
                    .to_owned(),
            ));
        };
        match event {
            Event::Message(message) => match &message.kind {
                MessageKind::Request { id, method } => {
                    let reply =
                        session
                            .answer(method, message.field("params"))
                            .map_err(|error| {
                                TransportFailure(format!(
                                    "no answer to request {id:?} can be written: {}",
                                    text::wire_error(&error)
                                ))
                            })?;
                    let outcome = match &reply.answer {
                        Answer::Result(body) => Outcome::Result(body),
                        Answer::Error(body) => Outcome::Error(body),
                    };
                    let receipt = server.respond(id, outcome).map_err(|error| {
                        TransportFailure(format!("the answer cannot be queued: {error}"))
                    })?;
                    block_on(receipt).map_err(|error| {
                        TransportFailure(format!("the answer cannot be written: {error}"))
                    })?;
                    if reply.ends_session {
                        server.close_output();
                        return Ok(());
                    }
                }
                MessageKind::Notification { method } => {
                    // JSON-RPC answers no notification.
                    note(&format!("a notification {method} is not answered"));
                }
                MessageKind::Response { id, .. } => {
                    note(&format!(
                        "a response {id:?} pairs with no request of this host"
                    ));
                }
            },
            Event::Fault(error) => note(&format!("a line is not taken: {error}")),
            Event::Dropped(count) => note(&format!(
                "dropped {} notifications and {} malformed lines{}",
                count.messages,
                count.faults,
                if count.overflowed {
                    " (lower bounds)"
                } else {
                    ""
                }
            )),
            // A launched child's stderr; the served side has none.
            Event::Stderr(_) | Event::StderrDropped(_) => {
                note("an event of a launched child's stderr is not expected here");
            }
            Event::Ended(EndReason::InputClosed) => {
                server.close_output();
                return Ok(());
            }
            Event::Ended(reason) => {
                return Err(TransportFailure(format!(
                    "the connection ended: {}",
                    end_reason(&reason)
                )));
            }
        }
    }
}

fn end_reason(reason: &EndReason) -> String {
    match reason {
        EndReason::Fault(error) => error.to_string(),
        other => format!("{other:?}"),
    }
}

/// One line on stderr. The texts come from elsewhere and may hold line breaks; each is written
/// as its control picture ([`text::one_line`]), so the line stays one line (section 24). A
/// failed write to stderr leaves no other place to report to; serving goes on.
pub fn note(text: &str) {
    let _ = writeln!(
        std::io::stderr().lock(),
        "hbs-sim: {}",
        text::one_line(text)
    );
}
