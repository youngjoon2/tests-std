//! Serving protocol bundles A and B on this process's stdin and stdout (`hbs_sim.md` sections
//! 20, 20.1 and 23).
//!
//! Events are taken one at a time, in the order they arrive. A request gets exactly one answer,
//! after the `device.event` messages it produced (V2), and the next request is taken only after
//! that answer is written (its `Receipt`): so the answers follow the requests, and when the end
//! of stdin is seen every request before it has been answered. A message is sent only with a
//! credit of its subscription (B6). When one has none, the host waits for `device.credit` and
//! keeps taking events meanwhile (V4): a credit is added, a request is held and answered after
//! the one in progress, in arrival order, and the end of stdin ends the session without the
//! answers that wait behind the message (section 23). Events and receipts are awaited without a
//! limit (`block_on`, OD-38): the twins never wait, and `hbs.exe` bounds the simulator with its
//! own real-time limit. The fault executable changes answer delivery only as declared in
//! section 28.8: a reply may be dropped, held for the next request, or superseded by exit.

use futures::StreamExt;
use futures::executor::block_on;
use hbs_rpc::{
    DevicePolicy, EVENT_CAPACITY, EndReason, Event, Events, Id, Intake, Message, MessageKind,
    Outcome, RawValue, Server,
};
use hbs_wire::device::{MessageClass, Method};
use std::collections::VecDeque;
use std::io::Write;

use crate::safety::Journal;
use crate::session::{Answer, Broken, HostFault, Reply, Session};
use crate::stream::Outgoing;
use crate::text;

/// The most requests held while a message waits for credit (`hbs_sim.md` 20.1, H28). One
/// more ends the session as a broken transport (exit code 1).
///
/// Why this number: a held request is a request written ahead of its answer, as one in the
/// receive queue of `hbs_rpc` is, and that queue holds `EVENT_CAPACITY` (section 20, H14).
/// Without a bound the memory of the host would grow with what the parent writes (AGENTS 11).
/// `hbs.exe` keeps one exchange outstanding, so it writes no request while it waits.
const HELD_MAX: usize = EVENT_CAPACITY;

/// Why serving ended other than cleanly (`hbs_sim.md` section 23, exit code 1).
#[derive(Debug)]
pub struct TransportFailure(pub String);

/// The intake class of a received message (`hbs_sim.md` 20, 20.1): the request `device.safe`
/// is urgent and every other request is normal (also a method outside bundles A and B, which
/// still gets an answer); the notification `device.credit` is normal, since dropping it would
/// stall its stream for ever (V4), and every other notification may be dropped.
fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Request { method, .. } => {
            match Method::parse(method).map(|method| method.class()) {
                Some(MessageClass::Urgent) => Intake::Urgent,
                _ => Intake::Normal,
            }
        }
        MessageKind::Notification { method } => match Method::parse(method) {
            Some(Method::DeviceCredit | Method::DeviceCancel) => Intake::Normal,
            _ => Intake::Lossy,
        },
        // The served side sends no request, so a response pairs with nothing; it arrives as
        // an `UnknownId` fault, as the other events about parsed messages, which are normal.
        MessageKind::Response { .. } => Intake::Normal,
    }
}

/// The receive classes of this host's connection.
pub fn policy() -> DevicePolicy {
    DevicePolicy {
        classify,
        reserve: 0,
    }
}

/// A request taken from the connection, to answer now or after the one in progress.
struct Request {
    id: Id,
    method: String,
    params: Option<Box<RawValue>>,
}

/// What one event of the connection is for the loop.
enum Taken {
    /// A request, to answer.
    Request(Request),
    /// Something that was handled here: a notification, a fault, a count of dropped lines.
    Handled,
    /// The end of stdin.
    InputEnd,
}

/// How the answer to one request left the session.
enum After {
    Serving,
    /// `shutdown` was answered.
    Shutdown,
    /// Stdin ended while a message waited for credit.
    InputEnd,
}

/// How serving ended cleanly (exit code 0); the output is closed in both cases.
///
/// Serving ends without `shutdown` on two ways, and the stored safe plans of the session are
/// due on both, the same (`hbs_sim.md` 29.1): [`Ended::InputEnd`] and a [`TransportFailure`].
/// Losing the engine shows as either, after the moment it died: the end of stdin when it died
/// after reading an answer, a failed write when it died right after writing a request.
pub enum Ended {
    /// An injected exit: no EOF safety is due.
    FaultExit(u8),
    /// `shutdown` was answered: no safe plan is due (29.1).
    Shutdown,
    /// Stdin ended, also while a message waited for credit, after the answers before it
    /// (section 23).
    InputEnd,
}

/// Serves `session` until `shutdown` has been answered or stdin has ended (`Ok`, the clean
/// end of the session), or until the transport breaks (`Err`, exit code 1).
pub fn serve(
    server: &Server,
    mut events: Events,
    session: &mut Session,
    journal: &mut Journal,
) -> Result<Ended, TransportFailure> {
    let mut held = VecDeque::new();
    let mut late: Option<(Id, Reply)> = None;
    loop {
        let request = match held.pop_front() {
            Some(request) => request,
            None => match take(&mut events, session, journal)? {
                Taken::Request(request) => request,
                Taken::Handled => continue,
                Taken::InputEnd => {
                    return Ok(Ended::InputEnd);
                }
            },
        };
        if let Some((id, reply)) = late.take() {
            match send_reply(server, &mut events, session, journal, &mut held, &id, reply)? {
                After::Serving => {}
                After::InputEnd => return Ok(Ended::InputEnd),
                After::Shutdown => return Ok(Ended::Shutdown),
            }
        }
        let reply = session
            .answer(&request.method, request.params.as_deref())
            .map_err(|Broken(detail)| {
                TransportFailure(format!(
                    "no answer to request {:?} can be written: {detail}",
                    request.id
                ))
            })?;
        journal.fault(&request.id, &request.method, reply.fault);
        match reply.fault {
            HostFault::Exit(code) => return Ok(Ended::FaultExit(code)),
            HostFault::NoReply => continue,
            HostFault::LateReply => {
                late = Some((request.id, reply));
                continue;
            }
            HostFault::None => {}
        }
        match send_reply(
            server,
            &mut events,
            session,
            journal,
            &mut held,
            &request.id,
            reply,
        )? {
            After::Serving => {}
            After::Shutdown => {
                return Ok(Ended::Shutdown);
            }
            After::InputEnd => {
                return Ok(Ended::InputEnd);
            }
        }
    }
}

/// Answers one request: its messages first, each with a credit of its subscription, waiting
/// for credit where there is none (V4), then its answer.
fn send_reply(
    server: &Server,
    events: &mut Events,
    session: &mut Session,
    journal: &mut Journal,
    held: &mut VecDeque<Request>,
    id: &Id,
    reply: Reply,
) -> Result<After, TransportFailure> {
    for message in &reply.messages {
        if !wait_for_credit(events, session, journal, held, message)? {
            return Ok(After::InputEnd);
        }
        let receipt = server
            .notify(Method::DeviceEvent.as_str(), Some(&message.params))
            .map_err(|error| {
                TransportFailure(format!("a stream message cannot be queued: {error}"))
            })?;
        block_on(receipt).map_err(|error| {
            TransportFailure(format!("a stream message cannot be written: {error}"))
        })?;
    }
    let outcome = match &reply.answer {
        Answer::Result(body) => Outcome::Result(body),
        Answer::Error(body) => Outcome::Error(body),
    };
    let receipt = server
        .respond(id, outcome)
        .map_err(|error| TransportFailure(format!("the answer cannot be queued: {error}")))?;
    block_on(receipt)
        .map_err(|error| TransportFailure(format!("the answer cannot be written: {error}")))?;
    Ok(if reply.ends_session {
        After::Shutdown
    } else {
        After::Serving
    })
}

/// Takes a credit of the message's subscription, waiting for one while there is none (V4):
/// meanwhile a `device.credit` is added, a request is held, and the rest is handled as
/// section 20 says. False when stdin ended first: the message and the answers behind it are
/// not written (section 23).
fn wait_for_credit(
    events: &mut Events,
    session: &mut Session,
    journal: &mut Journal,
    held: &mut VecDeque<Request>,
    message: &Outgoing,
) -> Result<bool, TransportFailure> {
    while !session.take_credit(message.subscription) {
        match take(events, session, journal)? {
            Taken::Request(request) => {
                if held.len() == HELD_MAX {
                    return Err(TransportFailure(format!(
                        "more than {HELD_MAX} requests came while a stream message waited for \
                         credit; request {:?} is not taken",
                        request.id
                    )));
                }
                held.push_back(request);
            }
            Taken::Handled => {}
            Taken::InputEnd => return Ok(false),
        }
    }
    Ok(true)
}

/// Takes the next event of the connection. A request comes back to be answered; a
/// notification (`device.credit` is taken by the session), a fault and a count of dropped lines
/// are handled with a line on stderr where section 20 says so.
fn take(
    events: &mut Events,
    session: &mut Session,
    journal: &mut Journal,
) -> Result<Taken, TransportFailure> {
    let Some(event) = block_on(events.next()) else {
        return Err(TransportFailure(
            "the event stream ended without an end reason (the receive queue overflowed)"
                .to_owned(),
        ));
    };
    match event {
        Event::Message(message) => match &message.kind {
            MessageKind::Request { id, method } => {
                journal.received(message.raw());
                return Ok(Taken::Request(Request {
                    id: id.clone(),
                    method: method.clone(),
                    params: message.field("params").map(ToOwned::to_owned),
                }));
            }
            MessageKind::Notification { method } => match Method::parse(method) {
                Some(Method::DeviceCredit) => {
                    if let Err(why) = session.credit(message.field("params")) {
                        note(&format!("a device.credit is not taken: {why}"));
                    }
                }
                Some(Method::DeviceCancel) => {
                    if let Err(why) = session.cancel(message.field("params")) {
                        note(&format!("a device.cancel is not taken: {why}"));
                    }
                }
                // JSON-RPC answers no notification.
                _ => note(&format!("a notification {method} is not answered")),
            },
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
        Event::Ended(EndReason::InputClosed) => return Ok(Taken::InputEnd),
        Event::Ended(reason) => {
            return Err(TransportFailure(format!(
                "the connection ended: {}",
                end_reason(&reason)
            )));
        }
    }
    Ok(Taken::Handled)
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
