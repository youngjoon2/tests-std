//! The link to the simulator host (`hbs_cli.md` section 9, I12, HB-11).
//!
//! This module is the only one that holds the `hbs_rpc` connection of a run, and its entry
//! for a device call is the only one: it takes a `hbs_engine::CheckedCall` by value, opens
//! it with `into_parts` and sends it once as `device.invoke`. No other module of this crate
//! names the connection, the launch of the simulator or the invoke method; the test
//! `link` of `tests/hbs_cli.rs` checks that from the sources.
//!
//! Every request waits for its reply up to the host limit `sim_reply` (`hbs_cli.md` 5), on the
//! calling thread (`hbs_rpc::wait_until`), and the events of the connection are drained while
//! it waits: the simulator's stderr goes to the error stream as received, and what is no reply
//! (a message of its own, a line `hbs_rpc` could not read, dropped items) is said there with
//! the messages of `hbs_cli.md` 8.5. None of that goes into the record or changes a result. The
//! events are said at most [`EVENTS_AT_ONCE`] at a time: a simulator that writes without pause
//! cannot keep the host from its reply or from the limit (`hbs_cli.md` 6.4, `hbs_rpc.md`: the
//! engine host does not wait without a limit). The host writes one request and waits for its
//! answer before the next (the simulator takes at most `EVENT_CAPACITY` requests ahead of their
//! answers; decision 15 of package S1-C, S1-14 2). A request that got no reply within the limit
//! stays outstanding, and nothing more is written to that connection ([`Link::stalled`]).
//! Nothing is sent twice (I7). The simulator is launched `Cooperative` and never killed (I8,
//! HB-1).

use std::ffi::OsString;
use std::future::Future;
use std::io::Write;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use futures::Stream;
use hbs_engine::{CallParts, CheckedCall};
use hbs_record::SafePlanLine;
#[cfg(test)]
use hbs_rpc::TerminationSignal;
use hbs_rpc::{
    Connection, DevicePolicy, EVENT_CAPACITY, Elapsed, EndReason, Environment, Event, Events,
    Intake, Lane, LaunchSpec, Message, RawValue, Reaped, RequestError, Termination, connect_device,
    wait_until,
};
use hbs_schema::Name;
use hbs_wire::device::{
    ArgValue, Body, Close, DeviceOpen, Empty, Initialize, Invoke, MessageClass, Method, OpenMode,
    PeerInfo, Safe, SafePlan, SafePlanEntry, SimAdvance, value_to_wire,
};
use hbs_wire::{Known, PROTOCOL, RawJson, WireError};

use crate::limits::CALL_DEADLINE_MS;
use crate::reply::Opened;
use crate::text::{self, say};
use crate::why::Why;

/// `host.name` of `initialize` (`hbs_wire.md` 7, OD-40).
const HOST_NAME: &str = "hbs";

/// `driver` of every `device.open` of a simulation session (`hbs_wire.md` 7).
const SIM_DRIVER: &str = "sim";

/// The most events said in one go: in one poll of a waiting reply, and at the end of the
/// session. A receive queue that nothing writes to any more holds at most `EVENT_CAPACITY` + 1
/// events, each with up to two reports of what was dropped ahead of it, then two reports and
/// the last event (`hbs_rpc.md`, contract 20): fewer than this. So one batch says all that is
/// left once the simulator exited, and a simulator that keeps writing holds the host for one
/// batch at most before it looks at the reply and at the limit again.
const EVENTS_AT_ONCE: usize = 4 * EVENT_CAPACITY;

const _: () = assert!(3 * (EVENT_CAPACITY + 1) + 3 <= EVENTS_AT_ONCE);

/// How one request ended.
pub(crate) enum Answer {
    /// The reply, as received.
    Reply(Message),
    /// The request was refused before it was written: why (`hbs_cli.md` 6.5).
    NotWritten(Why),
    /// The connection ended before the reply: its end reason.
    Lost(Why),
    /// No reply within `sim_reply`.
    Elapsed,
}

/// The connection to a running simulator, the roles it opened and the host's limit for one
/// reply.
pub(crate) struct Link {
    connection: Connection,
    /// `None` once the stream ended.
    events: Option<Events>,
    sim_reply: Duration,
    /// The opened roles, in the order they were opened.
    opened: Vec<(Name, Opened)>,
    /// A request got no reply within `sim_reply`, or a refused request no end reason of the
    /// connection within it.
    stalled: bool,
}

/// Every message the simulator sends is classified as lossy: bundle A has no message from the
/// adapter to the host, so a flood of them cannot starve the replies (`hbs_cli.md` 6.4).
fn lossy(_: &Message) -> Intake {
    Intake::Lossy
}

impl Link {
    /// Launches the simulator `executable` with `args` in `cwd` (`hbs_cli.md` 6.4): an empty
    /// environment, cooperative termination, and the launch awaited up to `sim_reply`. `Err` is
    /// the detail of `launch_failed`: the text of the launch error, or the deadline. After the
    /// deadline the launch is not awaited any longer and nothing is killed.
    pub(crate) fn launch(
        executable: &Path,
        args: Vec<OsString>,
        cwd: &Path,
        sim_reply: Duration,
    ) -> Result<Link, Why> {
        let spec = LaunchSpec {
            executable: executable.to_path_buf(),
            args,
            cwd: cwd.to_path_buf(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::Cooperative,
        };
        let policy = DevicePolicy { classify: lossy };
        let mut launching = Box::pin(connect_device(spec, policy));
        match wait_until(&mut launching, sim_reply) {
            Ok(Ok((connection, events))) => Ok(Link {
                connection,
                events: Some(events),
                sim_reply,
                opened: Vec::new(),
                stalled: false,
            }),
            Ok(Err(error)) => Err(Why::Launch(error.to_string())),
            Err(Elapsed) => Err(Why::Deadline),
        }
    }

    /// The opened roles, in the order they were opened.
    pub(crate) fn opened(&self) -> &[(Name, Opened)] {
        &self.opened
    }

    /// Keeps what `role` was opened as.
    pub(crate) fn keep(&mut self, role: Name, opened: Opened) {
        self.opened.push((role, opened));
    }

    /// A request of this connection got no reply within `sim_reply`. It stays outstanding, and
    /// the host writes nothing more to the connection, not even `device.close` or `shutdown`
    /// (`hbs_cli.md` 6.6 3, and the lead's decision 1 on the review of S1-15): the simulator
    /// is ended by its input's end alone. Also after a request refused on a closed input whose
    /// end reason did not come within `sim_reply` ([`refusal`]): nothing can be written then.
    pub(crate) fn stalled(&self) -> bool {
        self.stalled
    }

    /// What `role` was opened as. The engine calls only the roles of its plan, and the host
    /// opens every role of the plan before it starts the engine (`hbs_engine.md` 4.4).
    fn device(&self, role: &Name) -> Opened {
        match self.opened.iter().find(|(opened, _)| opened == role) {
            Some((_, device)) => device.clone(),
            None => unreachable!(
                "the engine called role {} that the host did not open",
                role.as_str()
            ),
        }
    }

    /// `initialize` with the version of this build and the registry digest's 64 hex digits.
    pub(crate) fn initialize(
        &mut self,
        manifest: &str,
        version: &str,
        err: &mut dyn Write,
    ) -> Answer {
        let body = Initialize {
            protocol: PROTOCOL,
            host: PeerInfo {
                name: HOST_NAME.to_owned(),
                version: version.to_owned(),
            },
            manifest_sha256: manifest.to_owned(),
        };
        self.exchange(Method::Initialize, body.encode(), err)
    }

    /// `device.open` of `role` in the shape of a simulation session (`hbs_wire.md` 7).
    pub(crate) fn open(&mut self, role: &Name, err: &mut dyn Write) -> Answer {
        let body = RawValue::from_string("{}".to_owned())
            .map_err(|error| WireError::Unencodable {
                detail: error.to_string(),
            })
            .and_then(|settings| {
                DeviceOpen {
                    instance: role.as_str().to_owned(),
                    driver: SIM_DRIVER.to_owned(),
                    address: format!("{SIM_DRIVER}:{}", role.as_str()),
                    unit: None,
                    settings: RawJson::new(settings),
                    target: None,
                    mode: Known::Known(OpenMode::Normal),
                    deadline_ms: CALL_DEADLINE_MS,
                }
                .encode()
            });
        self.exchange(Method::DeviceOpen, body, err)
    }

    /// `device.safe_plan` of the device of `role`: one entry per line of the engine's plan, on
    /// the role's endpoint.
    pub(crate) fn safe_plan(
        &mut self,
        role: &Name,
        revision: u64,
        entries: &[SafePlanLine],
        err: &mut dyn Write,
    ) -> Answer {
        let device = self.device(role);
        let body = SafePlan {
            device: device.device,
            revision,
            plan: entries
                .iter()
                .map(|entry| SafePlanEntry {
                    endpoint: device.endpoint.clone(),
                    channel: entry.channel.clone(),
                    target: entry.target.as_str().to_owned(),
                    delay_ms: entry.delay_ms,
                    grace_ms: entry.grace_ms,
                })
                .collect(),
        };
        self.exchange(Method::DeviceSafePlan, body.encode(), err)
    }

    /// The one entry of a device call. The call the guard let through is opened and sent once
    /// as `device.invoke` on the role's endpoint and channel; its parts come back with how the
    /// request ended. An argument `hbs_wire` cannot encode leaves the request unwritten.
    pub(crate) fn invoke(
        &mut self,
        call: CheckedCall,
        deadline_ms: u64,
        err: &mut dyn Write,
    ) -> (CallParts, Answer) {
        let parts = call.into_parts();
        let device = self.device(&parts.role);
        let args: Result<Vec<(String, ArgValue)>, WireError> = parts
            .args
            .iter()
            .map(|(name, value)| value_to_wire(value).map(|arg| (name.as_str().to_owned(), arg)))
            .collect();
        let body = args.and_then(|args| {
            Invoke {
                device: device.device,
                endpoint: device.endpoint,
                call: parts.serial.as_text(),
                verb: parts.member.as_str().to_owned(),
                channel: Some(device.channel),
                args,
                deadline_ms,
            }
            .encode()
        });
        let answer = self.exchange(Method::DeviceInvoke, body, err);
        (parts, answer)
    }

    /// `device.safe` of the device of `role`, on the lane its method's class names, with what
    /// the role was opened as (its reply is read against that endpoint and channel).
    pub(crate) fn safe(&mut self, role: &Name, err: &mut dyn Write) -> (Opened, Answer) {
        let device = self.device(role);
        let body = Safe {
            device: device.device.clone(),
            deadline_ms: CALL_DEADLINE_MS,
        };
        let answer = self.exchange(Method::DeviceSafe, body.encode(), err);
        (device, answer)
    }

    /// `sim.advance { to_ns }`.
    pub(crate) fn advance(&mut self, to_ns: u64, err: &mut dyn Write) -> Answer {
        self.exchange(Method::SimAdvance, SimAdvance { to_ns }.encode(), err)
    }

    /// `device.close` of the device of `role`.
    pub(crate) fn close(&mut self, role: &Name, err: &mut dyn Write) -> Answer {
        let device = self.device(role);
        let body = Close {
            device: device.device,
        };
        self.exchange(Method::DeviceClose, body.encode(), err)
    }

    /// `shutdown`.
    pub(crate) fn shutdown(&mut self, err: &mut dyn Write) -> Answer {
        self.exchange(Method::Shutdown, Empty {}.encode(), err)
    }

    /// Writes one request and waits for its reply up to `sim_reply`, draining the events
    /// meanwhile. Nothing is sent again: after the limit the request stays outstanding, is not
    /// awaited any longer, and the link is [`Link::stalled`].
    fn exchange(
        &mut self,
        method: Method,
        params: Result<Box<RawValue>, WireError>,
        err: &mut dyn Write,
    ) -> Answer {
        let params = match params {
            Ok(params) => params,
            Err(error) => return Answer::NotWritten(Why::unencodable(&error)),
        };
        let lane = if matches!(method.class(), MessageClass::Urgent) {
            Lane::Urgent
        } else {
            Lane::Normal
        };
        let mut pending = match self
            .connection
            .request_in(lane, method.as_str(), Some(&params))
        {
            Ok(pending) => pending,
            Err(error) => {
                let why = refusal(&error, self.connection.termination(), self.sim_reply);
                if why == Why::Deadline {
                    // The input is closed and no end reason came within the limit: nothing can
                    // be written any more, and no further request waits for that reason again.
                    self.stalled = true;
                }
                return Answer::NotWritten(why);
            }
        };
        let mut waiting = Waiting {
            reply: &mut pending,
            events: &mut self.events,
            err,
        };
        match wait_until(&mut waiting, self.sim_reply) {
            Ok(Ok(message)) => Answer::Reply(message),
            Ok(Err(RequestError::NoResponse(reason))) => Answer::Lost(Why::ended(&reason)),
            Err(Elapsed) => {
                self.stalled = true;
                Answer::Elapsed
            }
        }
    }

    /// The termination signal of the connection: a test waits on it for the end of the
    /// simulator's output without taking any of its events.
    #[cfg(test)]
    pub(crate) fn termination(&self) -> TerminationSignal {
        self.connection.termination()
    }

    /// Closes the simulator's stdin and waits up to `reap` for it to exit (`hbs_cli.md` 6.6, 4),
    /// then says what is left of its events, one batch at most: all of them once the
    /// simulator exited (nothing writes to the queue then), and no more than a batch of a
    /// simulator that is still running. A simulator that is still running is not killed: the
    /// connection is dropped (`Cooperative`).
    pub(crate) fn finish(mut self, reap: Duration, err: &mut dyn Write) -> Reaped {
        self.connection.close_stdin();
        let reaped = self.connection.reap_within(reap);
        let mut context = Context::from_waker(Waker::noop());
        drain(&mut self.events, err, &mut context);
        reaped
    }
}

/// Why `hbs_rpc` refused a request before writing it (`hbs_cli.md` 6.5, `hbs_record.md` 5.4):
/// the actual reason at that moment. A refusal other than `Closed` comes while the connection
/// is alive: `transport` with the error's text. `Closed` means the connection's input is closed
/// because its transport ended, and the word is that of its end reason. The input can close
/// before that reason is stored (the simulator exited and its output is still being read to its
/// end), so the reason is awaited on the connection's termination signal `ended`, up to `limit`;
/// none within it is the host's limit passing without an answer, `deadline`. `transport` is
/// never said of a connection that has ended.
fn refusal<T>(error: &hbs_rpc::Error, mut ended: T, limit: Duration) -> Why
where
    T: Future<Output = EndReason> + Unpin,
{
    if error.kind != hbs_rpc::ErrorKind::Closed {
        return Why::Transport(error.to_string());
    }
    match wait_until(&mut ended, limit) {
        Ok(reason) => Why::ended(&reason),
        Err(Elapsed) => Why::Deadline,
    }
}

/// A request's reply, awaited while the events of its connection are drained (`hbs_rpc.md`:
/// the caller keeps consuming `Events` while it waits for a response). Each poll says one
/// batch of events at most and then looks at the reply; when the batch was cut short, the poll
/// wakes its own thread, so `wait_until` looks at the limit and polls again at once.
struct Waiting<'a, 'b, R, E> {
    reply: &'a mut R,
    events: &'a mut Option<E>,
    err: &'a mut (dyn Write + 'b),
}

impl<R, E> Future for Waiting<'_, '_, R, E>
where
    R: Future + Unpin,
    E: Stream<Item = Event> + Unpin,
{
    type Output = R::Output;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<R::Output> {
        let this = self.get_mut();
        let drained = drain(this.events, this.err, context);
        let polled = Pin::new(&mut *this.reply).poll(context);
        if polled.is_pending() && drained == Drained::Cut {
            // More events may be ready, and nothing wakes the thread for events that were
            // ready when the stream was polled.
            context.waker().wake_by_ref();
        }
        polled
    }
}

/// How a drain stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drained {
    /// No event was ready, or the stream has ended.
    Idle,
    /// [`EVENTS_AT_ONCE`] events were said; more may be ready.
    Cut,
}

/// Says the events that are ready, [`EVENTS_AT_ONCE`] at most.
fn drain<E: Stream<Item = Event> + Unpin>(
    events: &mut Option<E>,
    err: &mut dyn Write,
    context: &mut Context<'_>,
) -> Drained {
    for _ in 0..EVENTS_AT_ONCE {
        let Some(stream) = events.as_mut() else {
            return Drained::Idle;
        };
        match Pin::new(stream).poll_next(context) {
            Poll::Ready(Some(event)) => report(event, err),
            Poll::Ready(None) => {
                *events = None;
                return Drained::Idle;
            }
            Poll::Pending => return Drained::Idle,
        }
    }
    Drained::Cut
}

/// One event of the connection on the error stream (`hbs_cli.md` 6.4, 7.4). The end of the
/// connection is not said here: a request that was waiting gets it as its answer.
fn report(event: Event, err: &mut dyn Write) {
    match event {
        Event::Stderr(bytes) => {
            // As received: no prefix, nothing changed. A failure to write is not reported, as
            // for every message (`text::say`).
            let _unreported = err.write_all(&bytes);
        }
        Event::Message(message) => say(err, &text::message_received(message.raw())),
        Event::Fault(error) => say(err, &text::line_unread(&error.to_string())),
        Event::Dropped(count) => say(err, &text::dropped(count.messages, count.faults)),
        Event::StderrDropped(loss) => say(err, &text::stderr_dropped(loss.bytes)),
        Event::Ended(_) => {}
    }
}

#[cfg(test)]
mod tests {
    //! The response table of `hbs_cli.md` 11 (`hbs_cli.md` 16, "표 시험"): every reply line of
    //! `peer_faults.transcript` and of the bundle-A `variants.lines` is put through the mapping
    //! of `crate::reply`, and what comes out is held against the expectation written here by
    //! hand from the table. The tests are in this module because they name the invoke method
    //! and decode its request body, which only `src/link.rs` may (`hbs_cli.md` 9).
    //!
    //! The declaration a reply is read against is `supply@1` of the std pack for the session, and
    //! for the variants a hand-made reading whose fields are the ones the lines carry. The slips
    //! these catch: a reply mapped to another kind of result, a detail with another kind or text,
    //! a value, origin, time or clock of a done reading that differs from what was received, an
    //! unknown spelling, member, value or origin taken as understood, and an empty `detail`
    //! taken as a text.

    use hbs_catalog::{DeviceType, Reading, ReadingClass, ReadingField, Registry, decode_type};
    use hbs_engine::{
        CallKind, CallReply, ExchangeOutcome, Observed, SafeChannelResult, UnknownCause,
    };
    use hbs_files::parse_toml;
    use hbs_rpc::{Message, MessageKind};
    use hbs_schema::{
        ClockName, Decimal, Detail, Dimension, Name, Nanos, Origin, Quantity, TimeInterval, TypeId,
        UnitTable, Value, ValueType,
    };
    use hbs_wire::device::{Body, ErrorKind, Invoke, Method, SimAdvance};

    use crate::reply::{
        Closing, Opened, advanced, closed, initialized, invoked, opened, safe_done, stored,
    };
    use crate::why::Why;

    const SESSION: &str = include_str!("../../../fixtures/s1/transcripts/peer_faults.transcript");
    const VARIANTS: &str = include_str!("../../../fixtures/s1/transcripts/variants.lines");
    const RAW_RESULTS: &str = include_str!("../../../fixtures/s1/runs/peer_faults_results.lines");
    const SUPPLY: &str = include_str!("../../../packs/std/types/supply.type.toml");

    /// One request line and the reply lines under it, with the line number of each reply.
    struct Exchange {
        request: Message,
        replies: Vec<(usize, Message)>,
    }

    impl Exchange {
        fn method(&self) -> Method {
            let MessageKind::Request { method, .. } = &self.request.kind else {
                panic!("not a request: {}", self.request.raw());
            };
            Method::parse(method).unwrap()
        }

        /// The params of an invoke request, read with the codec.
        fn invoke(&self) -> Invoke {
            assert_eq!(self.method(), Method::DeviceInvoke);
            Invoke::decode(self.request.field("params").unwrap())
                .unwrap()
                .value
        }
    }

    /// The exchanges of a file of `> ` and `< ` lines after its format line: each reply answers
    /// the nearest request above it.
    fn exchanges(text: &str, format: &str) -> Vec<Exchange> {
        let mut lines = text.lines().enumerate();
        assert_eq!(lines.next().map(|(_, line)| line), Some(format));
        let mut all: Vec<Exchange> = Vec::new();
        for (index, line) in lines {
            if let Some(request) = line.strip_prefix("> ") {
                all.push(Exchange {
                    request: Message::parse(request.as_bytes()).unwrap(),
                    replies: Vec::new(),
                });
            } else if let Some(reply) = line.strip_prefix("< ") {
                all.last_mut()
                    .unwrap()
                    .replies
                    .push((index + 1, Message::parse(reply.as_bytes()).unwrap()));
            } else {
                panic!("line {}: {line}", index + 1);
            }
        }
        all
    }

    fn supply() -> DeviceType {
        let tree = parse_toml(SUPPLY.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    fn detail(kind: &str, text: Option<&str>) -> Detail {
        Detail {
            kind: kind.to_owned(),
            text: text.map(str::to_owned),
        }
    }

    fn unknown(cause: UnknownCause, kind: &str, text: Option<&str>) -> CallReply {
        CallReply::Unknown {
            cause,
            detail: detail(kind, text),
        }
    }

    /// Not understood, with the received `result` or `error` member as its text.
    fn not_understood(text: &str) -> CallReply {
        unknown(UnknownCause::NotUnderstood, "not_understood", Some(text))
    }

    fn quantity(text: &str, units: &UnitTable) -> Value {
        Value::Quantity(Quantity::parse(text, units).unwrap())
    }

    fn at(earliest: Option<u64>, latest: u64) -> TimeInterval {
        TimeInterval {
            earliest: earliest.map(Nanos),
            latest: Nanos(latest),
        }
    }

    /// The `result` member of a reply line as `hbs_rpc` reads it from the line: what a record
    /// keeps of a reply it does not understand.
    fn result_member(line: &Message) -> &str {
        line.field("result").unwrap().get()
    }

    /// The `error` member of a reply line as `hbs_rpc` reads it from the line.
    fn error_member(line: &Message) -> &str {
        line.field("error").unwrap().get()
    }

    /// The only reply to the first request of `method` in `text`.
    fn first_reply(text: &str, method: Method) -> (Message, Message) {
        let exchange = exchanges(text, "hbs-transcript 1 bundle A")
            .into_iter()
            .find(|exchange| exchange.method() == method)
            .unwrap();
        let [(_, reply)] = exchange.replies.as_slice() else {
            panic!("one reply per request in a session");
        };
        let reply = reply.clone();
        (exchange.request, reply)
    }

    #[test]
    fn every_reply_of_the_peer_faults_session_maps_as_the_table_says() {
        let supply = supply();
        let registry = Registry::new(vec![supply.clone()], UnitTable::product()).unwrap();
        let units = registry.units();
        let manifest = "a60433e3347ce4fee2059f929633e67f12cc5e14430a53bc8d89d44357e2901f";
        let raw: Vec<&str> = RAW_RESULTS.lines().skip(1).collect();
        let readback = |field: &str, value: &str| Observed {
            name: name(field),
            value: quantity(value, units),
            origin: Origin::SetpointReadback,
            t: at(Some(0), 0),
            clock: ClockName::Virtual,
        };
        let output = |earliest: Option<u64>| Observed {
            name: name("output"),
            value: Value::Word(name("on")),
            origin: Origin::SetpointReadback,
            t: at(earliest, 0),
            clock: ClockName::Virtual,
        };
        // The invoke replies of the session in order, each with the verb or reading it answers.
        let calls = [
            ("set", CallReply::Done { values: vec![] }),
            (
                "setpoint",
                CallReply::Done {
                    values: vec![readback("voltage", "12 V"), readback("limit", "2 A")],
                },
            ),
            ("on", CallReply::Done { values: vec![] }),
            (
                "set",
                CallReply::DeviceRejected {
                    detail: detail("rejected", None),
                },
            ),
            (
                "set",
                CallReply::Failed {
                    detail: detail("failed", None),
                },
            ),
            (
                "set",
                CallReply::NotSent {
                    detail: detail("not_sent", Some("port closed")),
                },
            ),
            (
                "set",
                CallReply::AdapterRejected {
                    detail: detail("rejected", Some("channel 1 is locked")),
                },
            ),
            (
                "off",
                unknown(
                    UnknownCause::AdapterSaidUnknown,
                    "outcome_unknown",
                    Some("no answer from the device"),
                ),
            ),
            ("off", unknown(UnknownCause::Io, "io", Some("read failed"))),
            ("output", not_understood(raw[0])),
            ("output", not_understood(raw[1])),
            (
                "output",
                CallReply::Done {
                    values: vec![output(None)],
                },
            ),
            (
                "output",
                CallReply::Done {
                    values: vec![output(Some(0))],
                },
            ),
        ];
        let mut calls = calls.into_iter();
        // The stage-1 simulator reports no group and no rating (`"groups":[]`,
        // `"ratings":{}`): both are empty.
        let twin = Opened {
            device: "d1".to_owned(),
            endpoint: "twin".to_owned(),
            channel: "1".to_owned(),
            ratings: Vec::new(),
            groups: Vec::new(),
        };
        let mut seen = 0;
        for exchange in exchanges(SESSION, "hbs-transcript 1 bundle A") {
            let [(_, reply)] = exchange.replies.as_slice() else {
                panic!("one reply per request in a session");
            };
            seen += 1;
            match exchange.method() {
                Method::Initialize => assert_eq!(initialized(reply, manifest), Ok(())),
                Method::DeviceOpen => {
                    assert_eq!(opened(reply, &supply, units), Ok(twin.clone()));
                }
                Method::DeviceSafePlan => assert_eq!(stored(reply, 1), ExchangeOutcome::Done),
                Method::DeviceInvoke => {
                    let request = exchange.invoke();
                    let (member, expected) = calls.next().unwrap();
                    assert_eq!(request.verb, member, "{}", exchange.request.raw());
                    let reading = supply
                        .readings
                        .iter()
                        .find(|reading| reading.name.as_str() == member);
                    let kind = match reading {
                        Some(_) => CallKind::Reading,
                        None => CallKind::Verb,
                    };
                    assert_eq!(
                        invoked(reply, kind, reading, units),
                        expected,
                        "{}",
                        reply.raw()
                    );
                }
                Method::DeviceSafe => assert_eq!(
                    safe_done(reply, "twin", "1"),
                    (
                        ExchangeOutcome::Done,
                        vec![SafeChannelResult {
                            channel: "1".to_owned(),
                            commanded: Some(false),
                        }]
                    )
                ),
                Method::DeviceClose | Method::Shutdown => assert_eq!(closed(reply), Closing::Done),
                Method::SimAdvance => panic!("the replay session has no sim.advance"),
                // Bundle B (contract 29b): a stage-1 session holds none of its methods.
                Method::DeviceSubscribe
                | Method::DeviceMark
                | Method::DeviceCredit
                | Method::DeviceEvent
                | Method::Log => panic!("a bundle-A session has no bundle-B method"),
            }
        }
        assert!(calls.next().is_none(), "every invoke reply was seen");
        assert_eq!(seen, 19);
    }

    /// A reading declared by hand with the fields of the done line of `variants.lines`.
    fn level(origin: Origin) -> Reading {
        let field = |field: &str, value_type: ValueType, unit: Option<&str>| ReadingField {
            name: name(field),
            value_type,
            unit: unit.map(|symbol| UnitTable::product().lookup(symbol).unwrap().clone()),
            limit: None,
            not_known: Vec::new(),
        };
        Reading {
            name: name("level"),
            group: None,
            class: ReadingClass::Level,
            origin,
            fields: vec![
                field("level", ValueType::Quantity(Dimension::Voltage), Some("V")),
                field(
                    "level_mv",
                    ValueType::Quantity(Dimension::Voltage),
                    Some("mV"),
                ),
                field("enabled", ValueType::Bool, None),
                field("count", ValueType::Int, None),
            ],
            default_field: None,
            params: Vec::new(),
            poll_period: Some(Nanos(100_000_000)),
            derived: None,
            title: None,
            help: None,
        }
    }

    #[test]
    fn every_reply_of_the_variants_maps_as_the_table_says() {
        let units = UnitTable::product();
        let supply = supply();
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let replies = |method: Method| -> Vec<(usize, Message)> {
            all.iter()
                .filter(|exchange| exchange.method() == method)
                .flat_map(|exchange| exchange.replies.iter().cloned())
                .collect()
        };
        let line = |method: Method, number: usize| -> Message {
            replies(method)
                .into_iter()
                .find(|(at, _)| *at == number)
                .map(|(_, message)| message)
                .unwrap_or_else(|| panic!("no reply at line {number}"))
        };

        // `initialize`: another protocol; an unknown member.
        let manifest = "1".repeat(64);
        assert_eq!(
            initialized(&line(Method::Initialize, 3), &manifest),
            Err(Why::Protocol("2".to_owned()))
        );
        let features = line(Method::Initialize, 4);
        assert_eq!(
            initialized(&features, &manifest),
            Err(Why::NotUnderstood(result_member(&features).to_owned()))
        );
        // The session's reply against another registry: another digest, by its text; and the
        // same reply with an empty digest, which no record can hold as a text.
        let (_, session) = first_reply(SESSION, Method::Initialize);
        let cited = "a60433e3347ce4fee2059f929633e67f12cc5e14430a53bc8d89d44357e2901f";
        assert_eq!(
            initialized(&session, &manifest),
            Err(Why::Manifest(cited.to_owned()))
        );
        let empty = reply_like(session.raw(), cited, "");
        assert_eq!(
            initialized(&empty, &manifest),
            Err(Why::NotUnderstood(result_member(&empty).to_owned()))
        );

        // `device.open`: two channels is not a stage-1 answer.
        let two = line(Method::DeviceOpen, 6);
        assert_eq!(
            opened(&two, &supply, &UnitTable::product()),
            Err(Why::NotUnderstood(result_member(&two).to_owned()))
        );

        // `device.safe_plan`: the revision sent, and another one.
        let stored_two = line(Method::DeviceSafePlan, 9);
        assert_eq!(stored(&stored_two, 2), ExchangeOutcome::Done);
        assert_eq!(
            stored(&stored_two, 1),
            ExchangeOutcome::Unknown {
                cause: UnknownCause::NotUnderstood,
                detail: detail("not_understood", Some(result_member(&stored_two))),
            }
        );

        // `device.invoke` replies as the reply to a verb and to a reading.
        let invoke = |number: usize| line(Method::DeviceInvoke, number);
        let as_verb = |number: usize| invoked(&invoke(number), CallKind::Verb, None, &units);
        let measured = level(Origin::Acknowledged);
        let as_reading = |number: usize, reading: &Reading| {
            invoked(&invoke(number), CallKind::Reading, Some(reading), &units)
        };
        let unknown_result = |number: usize| not_understood(result_member(&invoke(number)));
        let unknown_error = |number: usize| not_understood(error_member(&invoke(number)));

        assert_eq!(as_verb(11), CallReply::Done { values: vec![] });
        assert_eq!(
            as_reading(11, &measured),
            unknown_result(11),
            "fields missing"
        );
        assert_eq!(
            as_verb(12),
            CallReply::DeviceRejected {
                detail: detail("rejected", None)
            }
        );
        assert_eq!(
            as_verb(13),
            CallReply::Failed {
                detail: detail("failed", None)
            }
        );
        assert_eq!(as_verb(14), unknown_result(14), "unknown outcome `partial`");
        assert_eq!(as_verb(15), unknown_result(15), "values in a verb's reply");
        let observed = |field: &str, value: Value, origin, t, clock| Observed {
            name: name(field),
            value,
            origin,
            t,
            clock,
        };
        assert_eq!(
            as_reading(15, &measured),
            CallReply::Done {
                values: vec![
                    observed(
                        "level",
                        Value::Quantity(Quantity {
                            value: Decimal::from_parts(150, 2).unwrap(),
                            unit: units.lookup("V").unwrap().clone(),
                        }),
                        Origin::Commanded,
                        at(Some(10), 20),
                        ClockName::Engine
                    ),
                    observed(
                        "level_mv",
                        quantity("1500 mV", &units),
                        Origin::Acknowledged,
                        at(None, 20),
                        ClockName::Adapter
                    ),
                    observed(
                        "enabled",
                        Value::Bool(true),
                        Origin::CommandedUnconfirmed,
                        at(Some(30), 40),
                        ClockName::Device
                    ),
                    observed(
                        "count",
                        Value::Int(-7),
                        Origin::Unknown,
                        at(Some(50), 50),
                        ClockName::Virtual
                    ),
                ]
            }
        );
        assert_eq!(
            as_reading(15, &level(Origin::Commanded)),
            unknown_result(15),
            "an origin above the declared one"
        );
        assert_eq!(
            as_reading(16, &measured),
            unknown_result(16),
            "an unknown origin and clock"
        );
        assert_eq!(
            as_reading(17, &measured),
            unknown_result(17),
            "an unknown member"
        );
        assert_eq!(as_verb(18), unknown_result(18), "an unknown member");
        assert_eq!(
            as_verb(19),
            CallReply::NotSent {
                detail: detail("not_sent", None)
            }
        );
        assert_eq!(
            as_verb(20),
            CallReply::AdapterRejected {
                detail: detail("rejected", None)
            }
        );
        assert_eq!(
            as_verb(21),
            unknown(UnknownCause::AdapterSaidUnknown, "outcome_unknown", None)
        );
        assert_eq!(as_verb(22), unknown(UnknownCause::Io, "io", None));
        assert_eq!(
            as_verb(23),
            CallReply::AdapterRejected {
                detail: detail("unsupported", Some("no member select"))
            }
        );
        assert_eq!(
            as_verb(24),
            CallReply::AdapterRejected {
                detail: detail("out_of_range", Some("count above 2"))
            }
        );
        assert_eq!(as_verb(25), unknown_error(25), "an unknown kind `busy`");
        assert_eq!(as_verb(26), unknown_error(26), "an unknown member");
        // The mapping does not depend on why the engine asked: an error reply maps the same for
        // a reading.
        assert_eq!(as_reading(23, &measured), as_verb(23));

        // `device.safe`: no channel; two channels where the role opened one.
        assert_eq!(
            safe_done(&line(Method::DeviceSafe, 28), "out1", "1"),
            (ExchangeOutcome::Done, vec![])
        );
        let both = line(Method::DeviceSafe, 29);
        assert_eq!(
            safe_done(&both, "out1", "1"),
            (
                ExchangeOutcome::Unknown {
                    cause: UnknownCause::NotUnderstood,
                    detail: detail("not_understood", Some(result_member(&both))),
                },
                vec![]
            )
        );
    }

    #[test]
    fn a_safe_reply_that_names_the_opened_channel_twice_is_not_understood() {
        // The session's reply to `device.safe` with its one entry twice: as it came, and with
        // the second entry saying the opposite, in both orders (FB-8: what the reply says of
        // the channel must not depend on which entry is taken).
        let (_, reply) = first_reply(SESSION, Method::DeviceSafe);
        let raw = result_member(&reply).to_owned();
        let entry = &raw[raw.find('[').unwrap() + 1..raw.rfind(']').unwrap()];
        assert_eq!(entry.matches("false").count(), 1, "{entry}");
        let opposite = entry.replace("false", "true");
        let one = format!("[{entry}]");
        for (first, second) in [(entry, entry), (entry, &*opposite), (&*opposite, entry)] {
            let twice = reply_like(reply.raw(), &one, &format!("[{first},{second}]"));
            assert_eq!(
                safe_done(&twice, "twin", "1"),
                (
                    ExchangeOutcome::Unknown {
                        cause: UnknownCause::NotUnderstood,
                        detail: detail("not_understood", Some(result_member(&twice))),
                    },
                    vec![]
                ),
                "{}",
                twice.raw()
            );
        }
        // Each entry alone is understood.
        let alone = reply_like(reply.raw(), &one, &format!("[{opposite}]"));
        assert_eq!(
            safe_done(&alone, "twin", "1"),
            (
                ExchangeOutcome::Done,
                vec![SafeChannelResult {
                    channel: "1".to_owned(),
                    commanded: Some(true),
                }]
            )
        );
    }

    /// A reply line of a request, built from the session's text with one member changed by
    /// hand.
    fn reply_like(line: &str, from: &str, to: &str) -> Message {
        assert_eq!(line.matches(from).count(), 1, "{from} once in {line}");
        Message::parse(line.replacen(from, to, 1).as_bytes()).unwrap()
    }

    #[test]
    fn an_error_reply_with_an_empty_detail_is_not_understood() {
        // Decision 12 of package S1-C (S1-12 2): a record cannot hold an empty text.
        let units = UnitTable::product();
        let session = exchanges(SESSION, "hbs-transcript 1 bundle A");
        let refusal = session
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .map(|(_, reply)| reply.raw())
            .find(|raw| raw.contains("channel 1 is locked"))
            .unwrap();
        let empty = reply_like(refusal, "channel 1 is locked", "");
        assert_eq!(
            invoked(&empty, CallKind::Verb, None, &units),
            not_understood(error_member(&empty))
        );
        assert_eq!(
            stored(&empty, 1),
            ExchangeOutcome::Unknown {
                cause: UnknownCause::NotUnderstood,
                detail: detail("not_understood", Some(error_member(&empty))),
            }
        );
        assert_eq!(
            closed(&empty),
            Closing::NotUnderstood(error_member(&empty).to_owned())
        );
        assert_eq!(
            closed(&reply_like(refusal, "channel 1 is locked", "busy")),
            Closing::Answered {
                kind: "rejected",
                detail: Some("busy".to_owned())
            }
        );
    }

    const PASS: &str = include_str!("../../../fixtures/s1/transcripts/pass.transcript");

    #[test]
    fn a_time_reply_counts_only_when_it_delivered_the_time_asked_for() {
        // The reply to the first advance of the `pass` session, for the time it was asked for
        // and for another one; and an error reply.
        let (request, reply) = first_reply(PASS, Method::SimAdvance);
        let to_ns = SimAdvance::decode(request.field("params").unwrap())
            .unwrap()
            .value
            .to_ns;
        assert_eq!(advanced(&reply, to_ns), Ok(()));
        assert_eq!(
            advanced(&reply, to_ns + 1),
            Err(Why::NotUnderstood(result_member(&reply).to_owned()))
        );
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let refusal = all
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .find(|(number, _)| *number == 24)
            .map(|(_, reply)| reply.clone())
            .unwrap();
        assert_eq!(
            advanced(&refusal, to_ns),
            Err(Why::NotUnderstood(error_member(&refusal).to_owned()))
        );
    }

    #[test]
    fn the_open_reply_must_be_one_endpoint_of_the_role_type_with_one_channel() {
        let (_, message) = first_reply(SESSION, Method::DeviceOpen);
        let units = UnitTable::product();
        let mut other = supply();
        other.id = TypeId::parse("supply@2").unwrap();
        assert_eq!(
            opened(&message, &other, &units),
            Err(Why::NotUnderstood(result_member(&message).to_owned()))
        );
        let none = reply_like(message.raw(), "[\"1\"]", "[]");
        assert_eq!(
            opened(&none, &supply(), &units),
            Err(Why::NotUnderstood(result_member(&none).to_owned()))
        );
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let refusal = all
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .find(|(number, _)| *number == 23)
            .map(|(_, reply)| reply.clone())
            .unwrap();
        assert_eq!(
            opened(&refusal, &supply(), &units),
            Err(Why::Answered {
                kind: ErrorKind::Unsupported,
                text: Some("no member select".to_owned())
            })
        );
    }
}

#[cfg(test)]
mod refused {
    //! Why a request `hbs_rpc` refused before writing it was refused (`hbs_cli.md` 6.5,
    //! `hbs_record.md` 5.4). The termination signal of the connection is a future the test
    //! makes, so nothing here takes real time or depends on the order of threads.
    //!
    //! The slips these catch: the end reason looked at once when the refusal comes, before the
    //! connection stored it (the input of a simulator that exited closes before its output is
    //! read to its end), so that an ended connection is said to be alive (`transport`); the
    //! end reason's word replaced by another; a wait for it without a limit; and a refusal of a
    //! connection that is alive waiting for an end.

    use std::future::{Future, pending, ready};
    use std::pin::Pin;
    use std::task::{Context, Poll};
    use std::time::Duration;

    use hbs_rpc::{EndReason, Error, ErrorKind};

    use super::refusal;
    use crate::why::Why;

    /// A limit no test waits out: the futures here are ready at their second look, and the
    /// first look wakes the thread before it parks.
    const LONG: Duration = Duration::from_secs(3600);

    fn error(kind: ErrorKind, detail: &str) -> Error {
        Error {
            kind,
            operation: "queue write".to_owned(),
            detail: detail.to_owned(),
            path: None,
            excerpt: Vec::new(),
        }
    }

    /// An end reason stored after the refusal: not there at the first look, which wakes the
    /// thread; there at the next.
    struct Later {
        reason: EndReason,
        looked: bool,
    }

    impl Later {
        fn new(reason: EndReason) -> Later {
            Later {
                reason,
                looked: false,
            }
        }
    }

    impl Future for Later {
        type Output = EndReason;

        fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<EndReason> {
            let this = self.get_mut();
            if this.looked {
                return Poll::Ready(this.reason.clone());
            }
            this.looked = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }

    /// The signal of a connection that is alive: it is never to be looked at.
    struct Alive;

    impl Future for Alive {
        type Output = EndReason;

        fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<EndReason> {
            panic!("a refusal of a connection that is alive waited for its end")
        }
    }

    #[test]
    fn a_closed_input_is_the_end_reason_that_comes_after_it() {
        let closed = error(ErrorKind::Closed, "stdin closed");
        assert_eq!(
            refusal(&closed, Later::new(EndReason::StdoutClosed), LONG),
            Why::StdoutClosed
        );
        let write = error(ErrorKind::Write, "the pipe is being closed");
        assert_eq!(
            refusal(&closed, Later::new(EndReason::Fault(write.clone())), LONG),
            Why::PipeWriteFailed(write.to_string())
        );
        // A reason stored before the refusal is the same word.
        assert_eq!(
            refusal(&closed, ready(EndReason::StdoutClosed), LONG),
            Why::StdoutClosed
        );
    }

    #[test]
    fn a_closed_input_whose_end_reason_does_not_come_within_the_limit_is_the_deadline() {
        let closed = error(ErrorKind::Closed, "stdin closed");
        assert_eq!(
            refusal(&closed, pending::<EndReason>(), Duration::ZERO),
            Why::Deadline
        );
    }

    #[test]
    fn a_refusal_while_the_connection_is_alive_is_transport() {
        for kind in [ErrorKind::QueueFull, ErrorKind::PendingLimit] {
            let full = error(kind, "outbound queue is full");
            assert_eq!(
                refusal(&full, Alive, LONG),
                Why::Transport(full.to_string()),
                "{kind:?}"
            );
        }
    }
}

#[cfg(test)]
mod waiting {
    //! The wait for a reply while the events of the connection are said (`hbs_cli.md` 5, 6.4):
    //! a stream that always has another event ready stands for a simulator that writes without
    //! pause, and the reply is a future whose looks are counted. Nothing here takes real time.
    //!
    //! The slips these catch: events drained until the stream runs dry before the reply is
    //! looked at (the stream fails the test after one batch without a look), a reply that came
    //! and is not taken, a limit that is not looked at while events keep coming, a batch cut
    //! short that does not wake its thread (the wait would sleep out the limit instead of saying
    //! the events), and stderr bytes not passed on as received.

    use std::cell::Cell;
    use std::future::Future;
    use std::pin::Pin;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::Duration;

    use futures::Stream;
    use futures::future::{pending, ready};
    use hbs_rpc::{Elapsed, Event, wait_until};

    use super::{Drained, EVENTS_AT_ONCE, Waiting, drain};

    /// Counts shared by the stream and the reply: the events taken in all, and since the reply
    /// was last looked at.
    #[derive(Clone, Default)]
    struct Counts {
        taken: Rc<Cell<usize>>,
        since_look: Rc<Cell<usize>>,
        looks: Rc<Cell<usize>>,
    }

    /// A stream with `left` events ready (`None`: without end), each one stderr byte `e`; then
    /// it has none ready. More than one batch without a look at the reply fails the test.
    struct Flood {
        counts: Counts,
        left: Option<usize>,
    }

    impl Stream for Flood {
        type Item = Event;

        fn poll_next(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<Event>> {
            if self.left == Some(0) {
                return Poll::Pending;
            }
            self.left = self.left.map(|left| left - 1);
            let since = self.counts.since_look.get() + 1;
            assert!(
                since <= EVENTS_AT_ONCE,
                "{since} events said without a look at the reply"
            );
            self.counts.since_look.set(since);
            self.counts.taken.set(self.counts.taken.get() + 1);
            Poll::Ready(Some(Event::Stderr(b"e".to_vec())))
        }
    }

    /// A reply whose looks are counted.
    struct Looked<F> {
        counts: Counts,
        reply: F,
    }

    impl<F: Future + Unpin> Future for Looked<F> {
        type Output = F::Output;

        fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<F::Output> {
            self.counts.since_look.set(0);
            self.counts.looks.set(self.counts.looks.get() + 1);
            Pin::new(&mut self.reply).poll(context)
        }
    }

    /// A waker that notes that it was woken.
    struct Noted(AtomicBool);

    impl Wake for Noted {
        fn wake(self: Arc<Self>) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn a_reply_that_came_is_taken_however_many_events_keep_coming() {
        let counts = Counts::default();
        let mut events = Some(Flood {
            counts: counts.clone(),
            left: None,
        });
        let mut reply = Looked {
            counts: counts.clone(),
            reply: ready(7),
        };
        let mut err = Vec::new();
        let mut waiting = Waiting {
            reply: &mut reply,
            events: &mut events,
            err: &mut err,
        };
        assert_eq!(wait_until(&mut waiting, Duration::ZERO), Ok(7));
        // One batch was said, as received, and then the reply was looked at.
        assert_eq!(counts.taken.get(), EVENTS_AT_ONCE);
        assert_eq!(counts.looks.get(), 1);
        assert_eq!(err, vec![b'e'; EVENTS_AT_ONCE]);
    }

    #[test]
    fn without_a_reply_the_limit_is_looked_at_after_one_batch() {
        let counts = Counts::default();
        let mut events = Some(Flood {
            counts: counts.clone(),
            left: None,
        });
        let mut reply = Looked {
            counts: counts.clone(),
            reply: pending::<()>(),
        };
        let mut err = Vec::new();
        let mut waiting = Waiting {
            reply: &mut reply,
            events: &mut events,
            err: &mut err,
        };
        assert_eq!(wait_until(&mut waiting, Duration::ZERO), Err(Elapsed));
        assert_eq!(counts.taken.get(), EVENTS_AT_ONCE);
        assert_eq!(counts.looks.get(), 1);
    }

    #[test]
    fn a_batch_cut_short_wakes_its_thread_and_a_dry_stream_does_not() {
        for (left, cut) in [(None, true), (Some(3), false)] {
            let counts = Counts::default();
            let mut events = Some(Flood {
                counts: counts.clone(),
                left,
            });
            let mut reply = Looked {
                counts: counts.clone(),
                reply: pending::<()>(),
            };
            let mut err = Vec::new();
            let mut waiting = Waiting {
                reply: &mut reply,
                events: &mut events,
                err: &mut err,
            };
            let noted = Arc::new(Noted(AtomicBool::new(false)));
            let waker = Waker::from(noted.clone());
            let polled = Pin::new(&mut waiting).poll(&mut Context::from_waker(&waker));
            assert!(polled.is_pending());
            // A dry stream wakes the thread itself when an event comes; a cut batch must.
            assert_eq!(noted.0.load(Ordering::SeqCst), cut, "{left:?}");
            assert_eq!(counts.taken.get(), left.unwrap_or(EVENTS_AT_ONCE));
        }
    }

    #[test]
    fn the_end_says_one_batch_at_most_and_all_of_a_stream_that_ended() {
        let waker = Waker::noop();
        let mut context = Context::from_waker(waker);
        let counts = Counts::default();
        let mut endless = Some(Flood {
            counts: counts.clone(),
            left: None,
        });
        let mut err = Vec::new();
        assert_eq!(drain(&mut endless, &mut err, &mut context), Drained::Cut);
        assert_eq!(err.len(), EVENTS_AT_ONCE);
        assert!(endless.is_some());
        // A stream that ends: every event said, and the stream gone.
        let mut ended = Some(futures::stream::iter([
            Event::Stderr(b"a\x00\xff".to_vec()),
            Event::Stderr(b"\r\n".to_vec()),
        ]));
        let mut err = Vec::new();
        assert_eq!(drain(&mut ended, &mut err, &mut context), Drained::Idle);
        assert_eq!(err, b"a\x00\xff\r\n");
        assert!(ended.is_none());
    }
}
