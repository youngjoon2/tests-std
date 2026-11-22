//! The link to the simulator host (`hbs_cli.md` section 9, I12, HB-11).
//!
//! This module is the only one that holds the `hbs_rpc` connection of a run, and its entry
//! for a device call is the only one: it takes a `hbs_engine::CheckedCall` by value, opens
//! it with `into_parts` and sends it once as `device.invoke`. No other module of this crate
//! names the connection, the launch of the simulator or the invoke method; the test
//! `link` of `tests/hbs_cli.rs` checks that from the sources.
//!
//! A request is written once ([`Exchange`]) and its reply is awaited up to the host limit
//! `sim_reply` (`hbs_cli.md` 5) from the moment it was written, on the calling thread
//! (`hbs_rpc::wait_until`), the events of the connection served meanwhile in the order they
//! came ([`Link::next`]). A `device.event` goes to the caller, which hands it to the engine
//! (`hbs_cli.md` 21.3); when the reply's future is ready, the events read before the reply are
//! served first (contract 29a's receive order). The rest is said here: the simulator's stderr
//! goes to the error stream as received, a `log` and any other message of its own are said with
//! the lines of `hbs_cli.md` 21.5 and 8.5 up to `LOG_LINES_MAX` lines of a run, a request of the
//! adapter is answered `unsupported` (21.3), and a line `hbs_rpc` could not read and what was
//! dropped are said with the messages of 8.5. None of that goes into the record or changes a
//! result. An answer `unsupported` refused before it was written while the connection is alive
//! is counted, and the count said at the end of the session (S2-C decisions 51, C12). The events
//! are taken at most [`EVENTS_AT_ONCE`] between two looks at the reply and at the limit, the
//! messages handed to the caller among them, whichever calls of [`Link::next`] took them: a
//! simulator that writes without pause, stderr or messages, cannot keep the host from its reply
//! or from the limit (`hbs_cli.md` 6.4, 21.9 item 8; `hbs_rpc.md`: the engine host does not wait
//! without a limit; S2-C decisions 51, C10). The host writes one request
//! and waits for its answer before the next (the simulator takes at most `EVENT_CAPACITY`
//! requests ahead of their answers; decision 15 of package S1-C, S1-14 2); a `device.credit` is
//! a notification and is not answered. A request that got no reply within the limit stays
//! outstanding, and nothing more is written to that connection ([`Link::stalled`]). Nothing is
//! sent twice (I7). The simulator is launched `Cooperative` and never killed (I8, HB-1).

use std::ffi::OsString;
use std::future::Future;
use std::io::Write;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use futures::Stream;
use hbs_engine::{CallParts, CheckedCall};
use hbs_record::SafePlanLine;
#[cfg(test)]
use hbs_rpc::TerminationSignal;
use hbs_rpc::{
    Connection, DevicePolicy, EVENT_CAPACITY, Elapsed, EndReason, Environment, Event, Events, Id,
    Lane, LaunchSpec, Message, Outcome, PendingResponse, RawValue, Reaped, RequestError,
    Termination, connect_device, wait_until,
};
use hbs_schema::Name;
use hbs_wire::device::{
    ArgValue, Body, Close, Credit, DeviceOpen, Empty, ErrorData, ErrorKind, ErrorObject,
    Initialize, Invoke, Mark, MessageClass, Method, OpenMode, PeerInfo, Safe, SafePlan,
    SafePlanEntry, SimAdvance, Subscribe, value_to_wire,
};
use hbs_wire::{Known, PROTOCOL, RawJson, WireError};

use crate::intake::{self, Received, Subscriptions, Unpassed, Unserved};
use crate::limits::{CALL_DEADLINE_MS, LOG_LINES_MAX, STREAM_CREDIT};
use crate::reply::Opened;
use crate::text::{self, say};
use crate::why::Why;

/// `host.name` of `initialize` (`hbs_wire.md` 7, OD-40).
const HOST_NAME: &str = "hbs";

/// `driver` of every `device.open` of a simulation session (`hbs_wire.md` 7).
const SIM_DRIVER: &str = "sim";

/// The most events taken in one go: between two looks at a waiting reply and at its limit
/// (said, or handed to the caller as messages, over as many calls of [`Link::next`] as it takes),
/// after a reply came, and at the end of the session. A receive queue that nothing writes to any
/// more holds at most `EVENT_CAPACITY` + 1 events, each with up to two reports of what was
/// dropped ahead of it, then two reports and the last event (`hbs_rpc.md`, contract 20): fewer
/// than this. So one batch takes all that is left once the simulator exited, and all a simulator
/// wrote before a reply once that reply came; and a simulator that keeps writing, stderr or
/// messages, holds the host for one batch at most before it looks at the reply and at the limit
/// again (S2-C decisions 51, C10).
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

/// One request written, whose answer has not been taken yet. `R` is the future of its reply:
/// that of `hbs_rpc`, or one a unit test makes.
pub(crate) struct Exchange<R: Future = PendingResponse> {
    reply: R,
    /// When it was written: `sim_reply` counts from here, however many events come meanwhile.
    written: Instant,
    /// The events taken since the reply and the limit were last looked at, said or handed to
    /// the caller: [`EVENTS_AT_ONCE`] at most before they are looked at again.
    unlooked: usize,
    /// The reply, once its future was ready; the events read before it are served first.
    ready: Option<R::Output>,
    /// The events taken since the reply was ready: one batch at most before it is handed over.
    after: usize,
}

impl<R: Future + Unpin> Exchange<R> {
    /// The exchange of a request written now.
    fn new(reply: R) -> Exchange<R> {
        Exchange {
            reply,
            written: Instant::now(),
            unlooked: 0,
            ready: None,
            after: 0,
        }
    }

    /// The next thing the exchange gives ([`Link::next`]): a message `serve` gives back, the
    /// reply's output, or the limit `limit` passing since the request was written. The events
    /// of `events` are taken meanwhile, one batch at most between two looks at the reply and at
    /// the limit, those `serve` acts on (a request of the adapter, answered there) and those it
    /// gives back included, over as many calls as it takes. Once the reply's future is ready,
    /// the events that are there are served first, one batch at most.
    fn step<E: Stream<Item = Event> + Unpin>(
        &mut self,
        events: &mut Option<E>,
        said: &mut Said,
        err: &mut dyn Write,
        limit: Duration,
        serve: &mut dyn FnMut(Message) -> Option<Message>,
    ) -> Step<R::Output> {
        loop {
            if self.ready.is_none() {
                let left = limit.saturating_sub(self.written.elapsed());
                let mut waiting = Waiting {
                    reply: &mut self.reply,
                    unlooked: &mut self.unlooked,
                    events: &mut *events,
                    said: &mut *said,
                    err: &mut *err,
                };
                match wait_until(&mut waiting, left) {
                    Ok(Got::Message(message)) => match serve(message) {
                        Some(stream) => return Step::Message(stream),
                        None => continue,
                    },
                    Ok(Got::Reply(reply)) => self.ready = Some(reply),
                    Err(Elapsed) => return Step::Elapsed,
                }
            }
            let mut context = Context::from_waker(Waker::noop());
            while self.after < EVENTS_AT_ONCE {
                self.after += 1;
                match take(events, said, err, &mut context) {
                    Took::Message(message) => {
                        if let Some(stream) = serve(message) {
                            return Step::Message(stream);
                        }
                    }
                    Took::Said => {}
                    Took::Idle => break,
                }
            }
            return match self.ready.take() {
                Some(reply) => Step::Reply(reply),
                None => unreachable!("the answer of an exchange is taken once"),
            };
        }
    }
}

/// What one step of the wait for an exchange gives ([`Exchange::step`]).
enum Step<O> {
    /// A message the caller is to serve, which came before the answer.
    Message(Message),
    /// The reply's future gave this.
    Reply(O),
    /// The limit passed without a reply.
    Elapsed,
}

/// What [`Link::next`] gives.
pub(crate) enum Next {
    /// A `device.event` that came while the request was outstanding, before its answer: for
    /// the caller to serve (`hbs_cli.md` 21.3). The answer is still to be taken.
    Stream(Message),
    /// How the request ended.
    Answer(Answer),
}

/// The lines said of the simulator's own messages in a run (`hbs_cli.md` 21.5).
#[derive(Clone, Copy, Debug, Default)]
struct Said {
    /// Lines written, up to `LOG_LINES_MAX`.
    shown: usize,
    /// Messages received past that bound and not written.
    unshown: u64,
}

impl Said {
    /// Writes `text`, or counts it once [`LOG_LINES_MAX`] lines were written.
    fn line(&mut self, err: &mut dyn Write, text: &str) {
        if self.shown < LOG_LINES_MAX {
            self.shown += 1;
            say(err, text);
        } else {
            self.unshown = self.unshown.saturating_add(1);
        }
    }
}

/// The connection to a running simulator, the roles it opened, its subscriptions and the
/// host's limit for one reply.
pub(crate) struct Link {
    connection: Connection,
    /// `None` once the stream ended.
    events: Option<Events>,
    sim_reply: Duration,
    /// The opened roles, in the order they were opened.
    opened: Vec<(Name, Opened)>,
    /// The subscriptions of the connection (`hbs_cli.md` 21.3).
    pub(crate) streams: Subscriptions,
    /// A request got no reply within `sim_reply`, or a refused request no end reason of the
    /// connection within it.
    stalled: bool,
    said: Said,
    /// The `device.event` messages that came while the engine did not run and did not pass the
    /// checks 1 to 3 of `hbs_cli.md` 21.3 (S2-C decisions 51, C7).
    unserved: Unserved,
    /// The answers `unsupported` refused before they were written while the connection was
    /// alive (S2-C decisions 51, C12).
    unanswered: u64,
}

/// What the end of a session gives: how the simulator ended, and what is said of the session
/// after that wait (`hbs_cli.md` 21.5, 21.9 items 5 and 6): the messages of it that were
/// received past `LOG_LINES_MAX` lines and not written, the `device.event` messages no engine
/// took that did not pass the checks 1 to 3, and the answers `unsupported` refused while the
/// connection was alive.
pub(crate) struct Ended {
    pub reaped: Reaped,
    pub unsaid: u64,
    pub unserved: Unserved,
    pub unanswered: u64,
}

/// The lane a request or notification of `method` is written on: the one its class names.
fn lane(method: Method) -> Lane {
    match method.class() {
        MessageClass::Urgent => Lane::Urgent,
        MessageClass::Flow => Lane::Flow,
        _ => Lane::Normal,
    }
}

impl Link {
    /// Launches the simulator `executable` with `args` in `cwd` (`hbs_cli.md` 6.4): an empty
    /// environment, cooperative termination, the receive classification of 21.3, and the
    /// launch awaited up to `sim_reply`. `Err` is the detail of `launch_failed`: the text of the
    /// launch error, or the deadline. After the deadline the launch is not awaited any longer
    /// and nothing is killed.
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
        let policy = DevicePolicy {
            classify: intake::classify,
            reserve: 0,
        };
        let mut launching = Box::pin(connect_device(spec, policy));
        match wait_until(&mut launching, sim_reply) {
            Ok(Ok((connection, events))) => Ok(Link {
                connection,
                events: Some(events),
                sim_reply,
                opened: Vec::new(),
                streams: Subscriptions::default(),
                stalled: false,
                said: Said::default(),
                unserved: Unserved::default(),
                unanswered: 0,
            }),
            Ok(Err(error)) => Err(Why::Launch(error.to_string())),
            Err(Elapsed) => Err(Why::Deadline),
        }
    }

    /// The opened roles, in the order they were opened.
    pub(crate) fn opened(&self) -> &[(Name, Opened)] {
        &self.opened
    }

    /// Counts a `device.event` that came while the engine did not run and did not pass the
    /// checks 1 to 3 of `hbs_cli.md` 21.3: it goes to no engine and no record, and the count is
    /// said at the end of the session (S2-C decisions 51, C7).
    pub(crate) fn unserved(&mut self, unpassed: &Unpassed) {
        self.unserved.count(unpassed);
    }

    /// Keeps what `role` was opened as.
    pub(crate) fn keep(&mut self, role: Name, opened: Opened) {
        self.opened.push((role, opened));
    }

    /// A request of this connection got no reply within `sim_reply`. It stays outstanding, and
    /// the host writes nothing more to the connection, not even `device.close` or `shutdown`
    /// (`hbs_cli.md` 6.6 3, and the lead's decision 1 on the review of S1-15): the simulator
    /// is ended by its input's end alone. Also after a request or a credit refused on a closed
    /// input whose end reason did not come within `sim_reply` ([`refusal`]): nothing can be
    /// written then.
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
    pub(crate) fn initialize(&mut self, manifest: &str, version: &str) -> Result<Exchange, Answer> {
        let body = Initialize {
            protocol: PROTOCOL,
            host: PeerInfo {
                name: HOST_NAME.to_owned(),
                version: version.to_owned(),
            },
            manifest_sha256: manifest.to_owned(),
        };
        self.send(Method::Initialize, body.encode())
    }

    /// `device.open` of `role` in the shape of a simulation session (`hbs_wire.md` 7).
    pub(crate) fn open(&mut self, role: &Name) -> Result<Exchange, Answer> {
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
        self.send(Method::DeviceOpen, body)
    }

    /// `device.safe_plan` of the device of `role`: one entry per line of the engine's plan, on
    /// the role's endpoint.
    pub(crate) fn safe_plan(
        &mut self,
        role: &Name,
        revision: u64,
        entries: &[SafePlanLine],
    ) -> Result<Exchange, Answer> {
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
        self.send(Method::DeviceSafePlan, body.encode())
    }

    /// The one entry of a device call. The call the guard let through is opened and sent once
    /// as `device.invoke` on the role's endpoint and channel; its parts come back with the
    /// written request. An argument `hbs_wire` cannot encode leaves the request unwritten.
    pub(crate) fn invoke(
        &mut self,
        call: CheckedCall,
        deadline_ms: u64,
    ) -> (CallParts, Result<Exchange, Answer>) {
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
        let exchange = self.send(Method::DeviceInvoke, body);
        (parts, exchange)
    }

    /// `device.safe` of the device of `role`, on the lane its method's class names, with what
    /// the role was opened as (its reply is read against that endpoint and channel).
    pub(crate) fn safe(&mut self, role: &Name) -> (Opened, Result<Exchange, Answer>) {
        let device = self.device(role);
        let body = Safe {
            device: device.device.clone(),
            deadline_ms: CALL_DEADLINE_MS,
        };
        let exchange = self.send(Method::DeviceSafe, body.encode());
        (device, exchange)
    }

    /// `sim.advance { to_ns }`.
    pub(crate) fn advance(&mut self, to_ns: u64) -> Result<Exchange, Answer> {
        self.send(Method::SimAdvance, SimAdvance { to_ns }.encode())
    }

    /// `device.subscribe` of the event reading or stream `stream` of the device of `role`
    /// (`hbs_cli.md` 21.2): on the role's endpoint and opened channel, with the credit
    /// [`STREAM_CREDIT`].
    pub(crate) fn subscribe(&mut self, role: &Name, stream: &Name) -> Result<Exchange, Answer> {
        let device = self.device(role);
        let body = Subscribe {
            device: device.device,
            endpoint: device.endpoint,
            stream: stream.as_str().to_owned(),
            channel: Some(device.channel),
            credit: STREAM_CREDIT,
        };
        self.send(Method::DeviceSubscribe, body.encode())
    }

    /// `device.mark` of the subscription `subscription` (`hbs_cli.md` 21.2).
    pub(crate) fn mark(&mut self, subscription: &str) -> Result<Exchange, Answer> {
        let body = Mark {
            subscription: subscription.to_owned(),
        };
        self.send(Method::DeviceMark, body.encode())
    }

    /// `device.credit { subscription, credit: STREAM_CREDIT }` on the `Flow` lane, a
    /// notification that is not answered (`hbs_cli.md` 21.3 item 7), and the table's credit of
    /// the subscription grows by it. `Err` is why it was refused before it was written: the
    /// stream would stop for good, so the port is lost (21.4), for the actual reason of 6.5.
    pub(crate) fn credit(&mut self, subscription: &str) -> Result<(), Why> {
        let body = Credit {
            subscription: subscription.to_owned(),
            credit: STREAM_CREDIT,
        }
        .encode()
        .map_err(|error| Why::unencodable(&error))?;
        let method = Method::DeviceCredit;
        match self
            .connection
            .notify_in(lane(method), method.as_str(), Some(&body))
        {
            Ok(_written) => {
                self.streams.credited(subscription);
                Ok(())
            }
            Err(error) => Err(self.refused(&error)),
        }
    }

    /// `device.close` of the device of `role`.
    pub(crate) fn close(&mut self, role: &Name) -> Result<Exchange, Answer> {
        let device = self.device(role);
        let body = Close {
            device: device.device,
        };
        self.send(Method::DeviceClose, body.encode())
    }

    /// `shutdown`.
    pub(crate) fn shutdown(&mut self) -> Result<Exchange, Answer> {
        self.send(Method::Shutdown, Empty {}.encode())
    }

    /// Writes one request once. `Err` is a request refused before it was written.
    fn send(
        &mut self,
        method: Method,
        params: Result<Box<RawValue>, WireError>,
    ) -> Result<Exchange, Answer> {
        let params = params.map_err(|error| Answer::NotWritten(Why::unencodable(&error)))?;
        match self
            .connection
            .request_in(lane(method), method.as_str(), Some(&params))
        {
            Ok(reply) => Ok(Exchange::new(reply)),
            Err(error) => Err(Answer::NotWritten(self.refused(&error))),
        }
    }

    /// Why `hbs_rpc` refused to write a request or a notification ([`refusal`]). The limit
    /// passing on a closed input stalls the link: nothing can be written any more, and no
    /// further write waits for that reason again.
    fn refused(&mut self, error: &hbs_rpc::Error) -> Why {
        let why = refusal(error, self.connection.termination(), self.sim_reply);
        if why == Why::Deadline {
            self.stalled = true;
        }
        why
    }

    /// The next thing the outstanding request `exchange` gives: a `device.event` that came
    /// before its answer, or its answer (`hbs_cli.md` 5, 21.2). The reply is awaited up to
    /// `sim_reply` from when the request was written, the events served meanwhile; after one
    /// batch of events ([`EVENTS_AT_ONCE`], the messages given to the caller and the requests of
    /// the adapter answered here among them, over as many calls as it takes) the reply that is
    /// there and the limit are looked at before the next event is taken (6.4, 21.9 item 8). Once
    /// its future is ready, the events that are there (all the simulator wrote before the reply,
    /// contract 29a) are served first, one batch at most. After the limit the request stays
    /// outstanding, is not awaited any longer, and the link is [`Link::stalled`]. Nothing is
    /// sent again.
    pub(crate) fn next(&mut self, exchange: &mut Exchange, err: &mut dyn Write) -> Next {
        let connection = &self.connection;
        let unanswered = &mut self.unanswered;
        let mut serve = |message: Message| {
            served(message, unanswered, |id, outcome| {
                connection.respond(id, outcome).map(drop)
            })
        };
        let step = exchange.step(
            &mut self.events,
            &mut self.said,
            err,
            self.sim_reply,
            &mut serve,
        );
        match step {
            Step::Message(stream) => Next::Stream(stream),
            Step::Reply(Ok(message)) => Next::Answer(Answer::Reply(message)),
            Step::Reply(Err(RequestError::NoResponse(reason))) => {
                Next::Answer(Answer::Lost(Why::ended(&reason)))
            }
            Step::Elapsed => {
                self.stalled = true;
                Next::Answer(Answer::Elapsed)
            }
        }
    }

    /// The termination signal of the connection: a test waits on it for the end of the
    /// simulator's output without taking any of its events.
    #[cfg(test)]
    pub(crate) fn termination(&self) -> TerminationSignal {
        self.connection.termination()
    }

    /// The host's limit for one reply from now on: a test gives the one stall it is about a
    /// limit that has passed, and every step before it a generous one it does not reach, so no
    /// step waits on real time (TS-14; the stage-wide review's tests-5).
    #[cfg(test)]
    pub(crate) fn limit_replies(&mut self, sim_reply: Duration) {
        self.sim_reply = sim_reply;
    }

    /// The answer of `started`, for a test of a session without subscriptions: a stream
    /// message is taken and goes nowhere.
    #[cfg(test)]
    pub(crate) fn wait_for(
        &mut self,
        started: Result<Exchange, Answer>,
        err: &mut dyn Write,
    ) -> Answer {
        let mut exchange = match started {
            Ok(exchange) => exchange,
            Err(answer) => return answer,
        };
        loop {
            if let Next::Answer(answer) = self.next(&mut exchange, err) {
                return answer;
            }
        }
    }

    /// Closes the simulator's stdin and waits up to `reap` for it to exit (`hbs_cli.md` 6.6, 4),
    /// then says what is left of its events, one batch at most: all of them once the
    /// simulator exited (nothing writes to the queue then), and no more than a batch of a
    /// simulator that is still running. A `device.event` left there goes to no engine and is
    /// not said: the run has ended (as on the abort path, 21.3). A simulator that is still
    /// running is not killed: the connection is dropped (`Cooperative`).
    pub(crate) fn finish(mut self, reap: Duration, err: &mut dyn Write) -> Ended {
        self.connection.close_stdin();
        let reaped = self.connection.reap_within(reap);
        let mut context = Context::from_waker(Waker::noop());
        batch(&mut self.events, &mut self.said, err, &mut context);
        Ended {
            reaped,
            unsaid: self.said.unshown,
            unserved: self.unserved,
            unanswered: self.unanswered,
        }
    }
}

/// A message for the link to act on: a `device.event` goes back to the caller; a request of the
/// adapter is answered `unsupported` through `respond` (`hbs_cli.md` 21.3, "어댑터의 요청"; its
/// line was said), and an answer refused while the connection is alive is counted in
/// `unanswered` ([`answer_unsupported`]).
fn served(
    message: Message,
    unanswered: &mut u64,
    respond: impl FnOnce(&Id, Outcome<'_>) -> Result<(), hbs_rpc::Error>,
) -> Option<Message> {
    match intake::received(&message) {
        Received::Stream => Some(message),
        Received::Request(id) => {
            if answer_unsupported(&id, respond) {
                *unanswered = unanswered.saturating_add(1);
            }
            None
        }
        Received::Log { .. } | Received::Other => None,
    }
}

/// Answers the adapter's request `id` with the error object `unsupported` without a `detail`
/// (`hbs_wire.md` 3) through `respond`. The answer is no part of the run. True when it was
/// refused before it was written while the connection is alive (a full send queue, `hbs_rpc`'s
/// refusals other than `Closed`): that is not lost without a word, it is counted and the count
/// said at the end of the session (S2-C decisions 51, C12). A refusal of a closed connection is
/// not counted: the outstanding exchange meets that end in its turn.
fn answer_unsupported(
    id: &Id,
    respond: impl FnOnce(&Id, Outcome<'_>) -> Result<(), hbs_rpc::Error>,
) -> bool {
    let kind = ErrorKind::Unsupported;
    let error = ErrorObject {
        code: kind.code(),
        message: kind.as_str().to_owned(),
        data: ErrorData {
            kind: Known::Known(kind),
            detail: None,
        },
    };
    let raw = match error.encode() {
        Ok(raw) => raw,
        Err(error) => unreachable!("the error object unsupported encodes: {error:?}"),
    };
    match respond(id, Outcome::Error(&raw)) {
        Ok(()) => false,
        Err(error) => error.kind != hbs_rpc::ErrorKind::Closed,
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

/// What a wait on a reply gives.
enum Got<O> {
    /// A message for the link to act on (a `device.event`, a request of the adapter).
    Message(Message),
    /// The reply's future is ready.
    Reply(O),
}

/// A request's reply, awaited while the events of its connection are taken (`hbs_rpc.md`: the
/// caller keeps consuming `Events` while it waits for a response). `unlooked` counts the events
/// taken since the reply was last looked at, over the polls of every `Waiting` of the exchange:
/// a poll takes events until that count is one batch, ends at a message the link acts on (which
/// counts too), and then looks at the reply and starts the count again. When the batch was cut
/// short, the poll wakes its own thread, so `wait_until` looks at the limit and polls again at
/// once. So a simulator that keeps writing, stderr or messages, does not keep the reply that is
/// there or the limit from being looked at (S2-C decisions 51, C10).
struct Waiting<'a, 'b, R, E> {
    reply: &'a mut R,
    unlooked: &'a mut usize,
    events: &'a mut Option<E>,
    said: &'a mut Said,
    err: &'a mut (dyn Write + 'b),
}

impl<R, E> Future for Waiting<'_, '_, R, E>
where
    R: Future + Unpin,
    E: Stream<Item = Event> + Unpin,
{
    type Output = Got<R::Output>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Got<R::Output>> {
        let this = self.get_mut();
        let mut cut = true;
        while *this.unlooked < EVENTS_AT_ONCE {
            match take(this.events, this.said, this.err, context) {
                Took::Message(message) => {
                    *this.unlooked += 1;
                    return Poll::Ready(Got::Message(message));
                }
                Took::Said => *this.unlooked += 1,
                Took::Idle => {
                    cut = false;
                    break;
                }
            }
        }
        *this.unlooked = 0;
        let polled = Pin::new(&mut *this.reply).poll(context);
        if polled.is_pending() && cut {
            // More events may be ready, and nothing wakes the thread for events that were
            // ready when the stream was polled.
            context.waker().wake_by_ref();
        }
        polled.map(Got::Reply)
    }
}

/// What taking one event gave.
enum Took {
    /// No event was ready, or the stream has ended.
    Idle,
    /// An event that was said (or that says nothing).
    Said,
    /// A message for the link to act on.
    Message(Message),
}

/// Takes one batch of the events that are ready, at most, and says them; a message for the link
/// to act on goes nowhere (the end of a session, [`Link::finish`]). True when the batch was
/// cut short: more may be ready.
fn batch<E: Stream<Item = Event> + Unpin>(
    events: &mut Option<E>,
    said: &mut Said,
    err: &mut dyn Write,
    context: &mut Context<'_>,
) -> bool {
    for _ in 0..EVENTS_AT_ONCE {
        match take(events, said, err, context) {
            Took::Message(_) | Took::Said => {}
            Took::Idle => return false,
        }
    }
    true
}

/// Takes one event that is ready and says it ([`report`]).
fn take<E: Stream<Item = Event> + Unpin>(
    events: &mut Option<E>,
    said: &mut Said,
    err: &mut dyn Write,
    context: &mut Context<'_>,
) -> Took {
    let Some(stream) = events.as_mut() else {
        return Took::Idle;
    };
    match Pin::new(stream).poll_next(context) {
        Poll::Ready(Some(event)) => match report(event, said, err) {
            Some(message) => Took::Message(message),
            None => Took::Said,
        },
        Poll::Ready(None) => {
            *events = None;
            Took::Idle
        }
        Poll::Pending => Took::Idle,
    }
}

/// One event of the connection on the error stream (`hbs_cli.md` 6.4, 7.4, 21.3, 21.5). A
/// `device.event` is not said: it is returned for the caller. A request of the adapter is said
/// and returned, to be answered. A `log` and any other message are said up to `LOG_LINES_MAX`
/// lines of the run, the rest counted. The end of the connection is not said here: a request
/// that was waiting gets it as its answer.
fn report(event: Event, said: &mut Said, err: &mut dyn Write) -> Option<Message> {
    match event {
        Event::Stderr(bytes) => {
            // As received: no prefix, nothing changed. A failure to write is not reported, as
            // for every message (`text::say`).
            let _unreported = err.write_all(&bytes);
            None
        }
        Event::Message(message) => match intake::received(&message) {
            Received::Stream => Some(message),
            Received::Log { level, text } => {
                said.line(err, &text::log(&level, &text));
                None
            }
            Received::Request(_) => {
                said.line(err, &text::message_received(message.raw()));
                Some(message)
            }
            Received::Other => {
                said.line(err, &text::message_received(message.raw()));
                None
            }
        },
        Event::Fault(error) => {
            say(err, &text::line_unread(&error.to_string()));
            None
        }
        Event::Dropped(count) => {
            say(err, &text::dropped(count.messages, count.faults));
            None
        }
        Event::StderrDropped(loss) => {
            say(err, &text::stderr_dropped(loss.bytes));
            None
        }
        Event::Ended(_) => None,
    }
}

#[cfg(test)]
mod tests {
    //! The response table of `hbs_cli.md` 11 (`hbs_cli.md` 16, "표 시험"): every reply line of
    //! the session `a_peer_faults.transcript` and of the bundle-A `variants.lines` is put
    //! through the mapping of `crate::reply`, and what comes out is held against the
    //! expectation written here by hand from the table. The tests are in this module because
    //! they name the invoke method and decode its request body, which only `src/link.rs` may
    //! (`hbs_cli.md` 9).
    //!
    //! The sessions are the stage-2 re-issues `a_<id>` (package S2-C3 row j3): from S2-N16b on
    //! `hbs.exe` runs with the stage-2 std pack, and the stage-1 transcripts are retired from
    //! this crate's tests: they stay in place as frozen stage-1 references that other crates
    //! still read (plan W-5, `fixtures/README.md` addendum 5, S2-C decisions 52). The stage-1
    //! `variants.lines` and `peer_faults_results.lines` stay true. A reply is read against the
    //! declaration [`SUPPLY`] written here by hand, or a hand-made reading whose fields are the
    //! ones the line carries. A test under `src/` cannot take the std pack's bytes from their
    //! owner's fixture (the gate's layer rule, `tools/README.md` "Fixture paths"), and the files
    //! of the product place can change their bytes (the cutover S2-CX changed those of
    //! `types/supply.type.toml`), so no path of them is written here (`fixtures/README.md`
    //! addendum 1; S2-C decisions 51 C13 and F10).
    //! [`SUPPLY`] declares what of the stage-2 std pack's `supply@1` these replies are read
    //! against, as that file writes it: the id, the channels, the verbs `set`, `on`, `off` and
    //! the readings `setpoint` and `output` with their fields, values, origin and not-known
    //! value. The slips these catch:
    //! a reply mapped to another kind of result, a detail with another kind or text, a value,
    //! origin, time or clock of a done reading that differs from what was received, an unknown
    //! spelling, member, value or origin taken as understood, the groups or ratings of the open
    //! reply left out, and an empty `detail` taken as a text.

    use hbs_catalog::{DeviceType, Reading, ReadingClass, ReadingField, Registry, decode_type};
    use hbs_engine::{
        CallKind, CallReply, ExchangeOutcome, Observed, SafeChannelResult, UnknownCause,
    };
    use hbs_files::parse_toml;
    use hbs_rpc::{Message, MessageKind};
    use hbs_schema::{
        ClockName, Decimal, Detail, Dimension, Name, Nanos, Origin, Quantity, Rating, TimeInterval,
        TypeId, UnitTable, Value, ValueType,
    };
    use hbs_wire::device::{Body, ErrorKind, Invoke, Method, SimAdvance};

    use crate::reply::{
        Advance, Closing, Opened, advanced, closed, initialized, invoked, opened, safe_done, stored,
    };
    use crate::why::Why;

    const SESSION: &str = include_str!("../../../fixtures/s2/transcripts/a_peer_faults.transcript");
    const VARIANTS: &str = include_str!("../../../fixtures/s1/transcripts/variants.lines");
    const RAW_RESULTS: &str = include_str!("../../../fixtures/s1/runs/peer_faults_results.lines");
    /// What the replies of the sessions are read against: the members of the stage-2 std
    /// pack's `supply@1` they name, written by hand from that declaration (the verbs' effects
    /// and confirmations, the readings' fields, units, values, not-known value and origin; a
    /// twin that answers them). Its groups, ratings and other members are left out: an open
    /// reply is read against the id and the channels only (`reply::opened`).
    const SUPPLY: &str = "type = \"supply@1\"
per_channel = true
safe = { verb = \"off\", confirm = \"output == off\" }

[verb.set]
effect = \"setpoint\"
confirmed_by = \"setpoint\"
[verb.set.param.voltage]
type = \"voltage\"
[verb.set.param.limit]
type = \"current\"

[verb.on]
effect = \"energize\"
requires_fresh = [\"setpoint\"]
confirmed_by = \"output\"
pair = \"output\"

[verb.off]
effect = \"de_energize\"
confirmed_by = \"output\"
pair = \"output\"

[reading.setpoint]
class = \"level\"
origin = \"setpoint_readback\"
poll_period = \"100 ms\"
[reading.setpoint.field.voltage]
unit = \"V\"
[reading.setpoint.field.limit]
unit = \"A\"

[reading.output]
class = \"level\"
values = [\"on\", \"off\", \"tripped\", \"unknown\"]
not_known = [\"unknown\"]
origin = \"setpoint_readback\"
poll_period = \"100 ms\"

[twin]
state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\" }
[twin.verb.set]
set = { voltage = \"{voltage}\", limit = \"{limit}\" }
[twin.verb.on]
set = { output = \"on\" }
[twin.verb.off]
set = { output = \"off\" }
[twin.reading.setpoint]
fields = { voltage = \"voltage\", limit = \"limit\" }
[twin.reading.output]
value = \"output\"
";
    /// The format line of the re-issued sessions `a_<id>`: the transcript format of bundle B,
    /// although the sessions hold bundle-A methods only (S2-C3 row j3).
    const SESSION_FORMAT: &str = "hbs-transcript 1 bundle B";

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

    /// The only reply to the first request of `method` in the re-issued session `text`.
    fn first_reply(text: &str, method: Method) -> (Message, Message) {
        let exchange = exchanges(text, SESSION_FORMAT)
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
        // The type-set digest of `board_a` (`fixtures/s2/digests/runs.txt`, `types board_a`).
        let manifest = "d299cea6e8a28b49565e936143d0431470fb9c5bd1ef91e552df93185c0c6064";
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
            // The engine's release of the output the first test left held (the stage-2 std
            // pack's `supply` pairs `on` with `off`, S2-C decisions 31 items 5 and 6).
            ("off", CallReply::Done { values: vec![] }),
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
        // The stage-2 twin reports the groups and ratings of the std pack's `supply`
        // (`hbs_cli.md` 11.3): in the order of the reply.
        let rating = |kind: &str, max: &str| Rating {
            kind: name(kind),
            min: None,
            max: Quantity::parse(max, units).unwrap(),
        };
        let twin = Opened {
            device: "d1".to_owned(),
            endpoint: "twin".to_owned(),
            channel: "1".to_owned(),
            ratings: vec![rating("voltage", "30 V"), rating("current", "5 A")],
            groups: vec![name("protection"), name("watchdog"), name("remote_sense")],
        };
        let mut seen = 0;
        for exchange in exchanges(SESSION, SESSION_FORMAT) {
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
                // Bundle B (contract 29b): the session of a stage-1 test file holds none of its
                // methods.
                Method::DeviceSubscribe
                | Method::DeviceMark
                | Method::DeviceCredit
                | Method::DeviceEvent
                | Method::Log => panic!("a session without a stream has no bundle-B method"),
                Method::DeviceCancel
                | Method::DeviceKick
                | Method::DeviceHealth
                | Method::TunnelWrite
                | Method::TunnelRead => panic!("a stage-1 session has no bundle-C method"),
            }
        }
        assert!(calls.next().is_none(), "every invoke reply was seen");
        assert_eq!(seen, 20);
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
        let cited = "d299cea6e8a28b49565e936143d0431470fb9c5bd1ef91e552df93185c0c6064";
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
        let session = exchanges(SESSION, SESSION_FORMAT);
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

    const PASS: &str = include_str!("../../../fixtures/s2/transcripts/a_pass.transcript");

    #[test]
    fn a_time_reply_counts_only_when_it_delivered_the_time_asked_for() {
        // The reply to the first advance of the `pass` session, for the time it was asked for
        // and for another one; and an error reply. A session without a subscription
        // (`hbs_cli.md` 11.2).
        let (request, reply) = first_reply(PASS, Method::SimAdvance);
        let to_ns = SimAdvance::decode(request.field("params").unwrap())
            .unwrap()
            .value
            .to_ns;
        let plain = |to: u64| Advance {
            from: Nanos(0),
            to: Nanos(to),
            now: Nanos(0),
            subscribed: false,
            streams: 0,
        };
        assert_eq!(advanced(&reply, &plain(to_ns)), Ok(Nanos(to_ns)));
        let lost = Err(Why::NotUnderstood(result_member(&reply).to_owned()));
        assert_eq!(advanced(&reply, &plain(to_ns + 1)), lost);
        let all = exchanges(VARIANTS, "hbs-lines 1 bundle A");
        let refusal = all
            .iter()
            .flat_map(|exchange| exchange.replies.iter())
            .find(|(number, _)| *number == 24)
            .map(|(_, reply)| reply.clone())
            .unwrap();
        assert_eq!(
            advanced(&refusal, &plain(to_ns)),
            Err(Why::NotUnderstood(error_member(&refusal).to_owned()))
        );
    }

    #[test]
    fn a_session_with_a_subscription_takes_an_early_stop_only_after_a_message() {
        // V5 (`hbs_wire.md` 6.1, `hbs_cli.md` 11.3) on the same reply, `x` its time: the slips
        // this catches are an early stop taken without a message under it, a time not later
        // than the one before, a time past the one asked for, and a time before the instant of
        // a message handed over under it (the engine's clock would go back).
        let (request, reply) = first_reply(PASS, Method::SimAdvance);
        let x = SimAdvance::decode(request.field("params").unwrap())
            .unwrap()
            .value
            .to_ns;
        let lost = Err(Why::NotUnderstood(result_member(&reply).to_owned()));
        let with = |from: u64, to: u64, now: u64, streams: usize| Advance {
            from: Nanos(from),
            to: Nanos(to),
            now: Nanos(now),
            subscribed: true,
            streams,
        };
        assert_eq!(advanced(&reply, &with(0, x, 0, 0)), Ok(Nanos(x)));
        assert_eq!(advanced(&reply, &with(0, x + 5, x, 1)), Ok(Nanos(x)));
        assert_eq!(advanced(&reply, &with(0, x + 5, 0, 0)), lost);
        assert_eq!(advanced(&reply, &with(x, x, x, 0)), lost);
        assert_eq!(advanced(&reply, &with(0, x - 1, 0, 1)), lost);
        assert_eq!(advanced(&reply, &with(0, x + 5, x + 1, 1)), lost);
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
    //! The wait for a reply while the events of the connection are taken (`hbs_cli.md` 5, 6.4,
    //! 21.3, 21.5, 21.9 item 8): a stream that always has another event ready stands for a
    //! simulator that writes without pause (stderr, `device.event` messages, or requests of the
    //! adapter), and the reply is a future whose looks are counted. Nothing here takes real time:
    //! a limit of zero is a limit that has passed, and a reply that is ready never waits. Each
    //! wait is driven as `Link::next` drives it ([`Exchange::step`], one call after another), and
    //! the test's own loop stops at a bound and fails, so a wait that never ends fails the test
    //! instead of hanging it.
    //!
    //! The slips these catch: events drained until the stream runs dry before the reply is
    //! looked at (the stream fails the test after one batch without a look), a message handed
    //! to the caller or a request of the adapter answered without counting towards that batch
    //! (S2-C decisions 51, C10: a simulator writing messages without pause kept the host from the
    //! reply that was there and from the limit), the count of a batch started again at each
    //! call, a reply that came and is not taken, a limit that is not looked at while events keep
    //! coming, a batch cut short that does not wake its thread (the wait would sleep out the
    //! limit instead of saying the events), stderr bytes not passed on as received, a
    //! `device.event` said instead of given to the caller or given after a reply that was ready,
    //! a request of the adapter not given to be answered, an answer `unsupported` refused while
    //! the connection is alive not counted (C12) or one of a closed connection counted, and the
    //! `log` lines of a run not bounded by `LOG_LINES_MAX` or the ones past it not counted.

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
    use hbs_rpc::{Elapsed, Error, ErrorKind, Event, Id, Message, Outcome, wait_until};

    use super::{EVENTS_AT_ONCE, Exchange, Got, Said, Step, Waiting, batch, served};
    use crate::intake::{self, Received};
    use crate::limits::LOG_LINES_MAX;

    const S1_BOOT: &str = include_str!("../../../fixtures/s2/transcripts/s1_boot.transcript");
    const STREAM_FAULTS: &str =
        include_str!("../../../fixtures/s2/transcripts/stream_faults.transcript");
    const SIM_FAULTS: &str =
        include_str!("../../../fixtures/s2/transcripts/a_sim_faults.transcript");

    /// A limit no test waits out: it is given only with a reply that is ready.
    const LONG: Duration = Duration::from_secs(3600);

    /// How many steps a test drives a wait at most before it fails: far past what the bound of
    /// 6.4 allows (one batch before the reply is looked at, one after it was ready).
    const STEPS: usize = 8 * EVENTS_AT_ONCE;

    /// The one `< ` line of `transcript` that holds `text`, as a message.
    fn line_with(transcript: &str, text: &str) -> Message {
        let found: Vec<&str> = transcript
            .lines()
            .filter_map(|line| line.strip_prefix("< "))
            .filter(|line| line.contains(text))
            .collect();
        let [line] = found.as_slice() else {
            panic!("{text}: {found:?}");
        };
        Message::parse(line.as_bytes()).unwrap()
    }

    /// The mark request of `s1_boot`, standing for a request of the adapter.
    fn request() -> Message {
        Message::parse(
            S1_BOOT
                .lines()
                .filter_map(|line| line.strip_prefix("> "))
                .find(|line| line.contains("\"device.mark\""))
                .unwrap()
                .as_bytes(),
        )
        .unwrap()
    }

    /// Counts shared by the stream and the reply: the events taken in all, and since the reply
    /// was last looked at.
    #[derive(Clone, Default)]
    struct Counts {
        taken: Rc<Cell<usize>>,
        since_look: Rc<Cell<usize>>,
        looks: Rc<Cell<usize>>,
    }

    /// A stream with `left` events ready (`None`: without end), each one `event`; then it has
    /// none ready. More than one batch without a look at the reply fails the test.
    struct Flood {
        counts: Counts,
        left: Option<usize>,
        event: Event,
    }

    impl Flood {
        /// A stream whose events are one stderr byte `e` each.
        fn stderr(counts: &Counts, left: Option<usize>) -> Flood {
            Flood::of(counts, left, Event::Stderr(b"e".to_vec()))
        }

        fn of(counts: &Counts, left: Option<usize>, event: Event) -> Flood {
            Flood {
                counts: counts.clone(),
                left,
                event,
            }
        }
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
                "{since} events taken without a look at the reply"
            );
            self.counts.since_look.set(since);
            self.counts.taken.set(self.counts.taken.get() + 1);
            Poll::Ready(Some(self.event.clone()))
        }
    }

    /// A reply whose looks are counted.
    struct Looked<F> {
        counts: Counts,
        reply: F,
    }

    impl<F> Looked<F> {
        fn new(counts: &Counts, reply: F) -> Looked<F> {
            Looked {
                counts: counts.clone(),
                reply,
            }
        }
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

    /// How a wait driven step by step ended: what it gave last, the messages it gave the caller
    /// before, and the messages `serve` answered (requests of the adapter).
    struct Driven<O> {
        end: Step<O>,
        given: usize,
        answered: usize,
    }

    /// Drives `exchange` as `Link::next` does, its messages from `events`, until it gives a
    /// reply or the limit `limit` passes, at most [`STEPS`] steps. `serve` gives a stream
    /// message back to the caller and answers a request of the adapter (`hbs_cli.md` 21.3).
    fn drive<R: Future + Unpin>(
        exchange: &mut Exchange<R>,
        events: &mut Option<Flood>,
        limit: Duration,
    ) -> Driven<R::Output> {
        let mut err = Vec::new();
        let mut said = Said::default();
        let mut answered = 0;
        let mut serve = |message: Message| match intake::received(&message) {
            Received::Stream => Some(message),
            _ => {
                answered += 1;
                None
            }
        };
        let mut given = 0;
        for _ in 0..STEPS {
            match exchange.step(events, &mut said, &mut err, limit, &mut serve) {
                Step::Message(_) => given += 1,
                end => {
                    return Driven {
                        end,
                        given,
                        answered,
                    };
                }
            }
        }
        panic!("the wait did not end within {STEPS} steps while messages kept coming");
    }

    #[test]
    fn a_reply_that_came_is_taken_however_many_events_keep_coming() {
        let counts = Counts::default();
        let mut events = Some(Flood::stderr(&counts, None));
        let mut reply = Looked::new(&counts, ready(7));
        let mut unlooked = 0;
        let mut err = Vec::new();
        let mut said = Said::default();
        let mut waiting = Waiting {
            reply: &mut reply,
            unlooked: &mut unlooked,
            events: &mut events,
            said: &mut said,
            err: &mut err,
        };
        assert!(matches!(
            wait_until(&mut waiting, Duration::ZERO),
            Ok(Got::Reply(7))
        ));
        // One batch was said, as received, and then the reply was looked at.
        assert_eq!(counts.taken.get(), EVENTS_AT_ONCE);
        assert_eq!(counts.looks.get(), 1);
        assert_eq!(err, vec![b'e'; EVENTS_AT_ONCE]);
    }

    #[test]
    fn without_a_reply_the_limit_is_looked_at_after_one_batch() {
        let counts = Counts::default();
        let mut events = Some(Flood::stderr(&counts, None));
        let mut reply = Looked::new(&counts, pending::<()>());
        let mut unlooked = 0;
        let mut err = Vec::new();
        let mut said = Said::default();
        let mut waiting = Waiting {
            reply: &mut reply,
            unlooked: &mut unlooked,
            events: &mut events,
            said: &mut said,
            err: &mut err,
        };
        assert!(matches!(
            wait_until(&mut waiting, Duration::ZERO),
            Err(Elapsed)
        ));
        assert_eq!(counts.taken.get(), EVENTS_AT_ONCE);
        assert_eq!(counts.looks.get(), 1);
    }

    #[test]
    fn a_batch_cut_short_wakes_its_thread_and_a_dry_stream_does_not() {
        for (left, cut) in [(None, true), (Some(3), false)] {
            let counts = Counts::default();
            let mut events = Some(Flood::stderr(&counts, left));
            let mut reply = Looked::new(&counts, pending::<()>());
            let mut unlooked = 0;
            let mut err = Vec::new();
            let mut said = Said::default();
            let mut waiting = Waiting {
                reply: &mut reply,
                unlooked: &mut unlooked,
                events: &mut events,
                said: &mut said,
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
    fn stream_messages_without_pause_keep_neither_a_reply_that_came_nor_the_limit_from_the_host() {
        // The banner of `s1_boot`, a `device.event`, always ready (C10). A reply that is ready
        // is taken after one batch of messages and the batch that is there once it was ready;
        // without a reply the limit that passed ends the wait after one batch.
        let banner = line_with(S1_BOOT, "BOOT OK");
        let counts = Counts::default();
        let mut events = Some(Flood::of(&counts, None, Event::Message(banner.clone())));
        let mut exchange = Exchange::new(Looked::new(&counts, ready(7)));
        let driven = drive(&mut exchange, &mut events, LONG);
        assert!(matches!(driven.end, Step::Reply(7)));
        assert!(
            driven.given <= 2 * EVENTS_AT_ONCE,
            "{} messages before the reply",
            driven.given
        );
        assert_eq!(driven.answered, 0);

        let counts = Counts::default();
        let mut events = Some(Flood::of(&counts, None, Event::Message(banner)));
        let mut exchange = Exchange::new(Looked::new(&counts, pending::<()>()));
        let driven = drive(&mut exchange, &mut events, Duration::ZERO);
        assert!(matches!(driven.end, Step::Elapsed));
        assert!(
            driven.given <= EVENTS_AT_ONCE,
            "{} messages after the limit passed",
            driven.given
        );
        assert!(counts.looks.get() >= 1);
    }

    #[test]
    fn requests_of_the_adapter_without_pause_keep_neither_a_reply_that_came_nor_the_limit_from_the_host()
     {
        // A request of the adapter always ready, each answered where it is taken (C10): the
        // wait does not go back to the caller between them, and still ends.
        let counts = Counts::default();
        let mut events = Some(Flood::of(&counts, None, Event::Message(request())));
        let mut exchange = Exchange::new(Looked::new(&counts, pending::<()>()));
        let driven = drive(&mut exchange, &mut events, Duration::ZERO);
        assert!(matches!(driven.end, Step::Elapsed));
        assert_eq!(driven.given, 0);
        assert!(
            (1..=EVENTS_AT_ONCE).contains(&driven.answered),
            "{} requests answered after the limit passed",
            driven.answered
        );

        let counts = Counts::default();
        let mut events = Some(Flood::of(&counts, None, Event::Message(request())));
        let mut exchange = Exchange::new(Looked::new(&counts, ready(7)));
        let driven = drive(&mut exchange, &mut events, LONG);
        assert!(matches!(driven.end, Step::Reply(7)));
        assert!(
            driven.answered <= 2 * EVENTS_AT_ONCE,
            "{} requests answered before the reply",
            driven.answered
        );
    }

    #[test]
    fn a_stream_message_and_a_request_go_to_the_link_before_a_reply_that_is_ready() {
        // Stderr, a `log`, then the banner of `s1_boot` (a `device.event`), then the mark request
        // of `s1_boot` standing for a request of the adapter; the reply is ready all along.
        let banner = line_with(S1_BOOT, "BOOT OK");
        let log = line_with(STREAM_FAULTS, "\"log\"");
        let request = request();
        let mut events = Some(futures::stream::iter([
            Event::Stderr(b"x".to_vec()),
            Event::Message(log),
            Event::Message(banner.clone()),
            Event::Message(request.clone()),
        ]));
        let mut reply = ready(7);
        let mut unlooked = 0;
        let mut err = Vec::new();
        let mut said = Said::default();
        let mut waiting = Waiting {
            reply: &mut reply,
            unlooked: &mut unlooked,
            events: &mut events,
            said: &mut said,
            err: &mut err,
        };
        let Ok(Got::Message(first)) = wait_until(&mut waiting, Duration::ZERO) else {
            panic!("the stream message did not come first");
        };
        assert_eq!(first.raw(), banner.raw());
        let Ok(Got::Message(second)) = wait_until(&mut waiting, Duration::ZERO) else {
            panic!("the request did not come before the reply");
        };
        assert_eq!(second.raw(), request.raw());
        assert!(matches!(
            wait_until(&mut waiting, Duration::ZERO),
            Ok(Got::Reply(7))
        ));
        // The stderr byte as received, the log's line and the request's line; the stream
        // message is not said.
        let text = String::from_utf8(err).unwrap();
        assert_eq!(
            text,
            format!(
                "xhbs: 시뮬레이터 log warn: u1: 1 message dropped\nhbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: {}\n",
                request.raw()
            )
        );
        assert_eq!(said.shown, 2);
    }

    fn refusal(kind: ErrorKind) -> Error {
        Error {
            kind,
            operation: "queue write".to_owned(),
            detail: "refused".to_owned(),
            path: None,
            excerpt: Vec::new(),
        }
    }

    #[test]
    fn an_answer_refused_while_the_connection_is_alive_is_counted() {
        // C12: a request of the adapter is answered `unsupported` without a `detail` (the error
        // member of the `unsupported` reply of `a_sim_faults`) for its own id. An answer refused
        // before it was written is counted while the connection is alive, and not once the
        // connection's input is closed (the outstanding exchange meets that end).
        let request = request();
        let Received::Request(id) = intake::received(&request) else {
            panic!("not a request: {}", request.raw());
        };
        let unsupported = line_with(SIM_FAULTS, "\"rpc:4\"");
        let expected = unsupported.field("error").unwrap().get().to_owned();
        let cases = [
            (Ok(()), 0),
            (Err(refusal(ErrorKind::QueueFull)), 1),
            (Err(refusal(ErrorKind::Closed)), 0),
        ];
        for (result, counted) in cases {
            let mut unanswered = 0;
            let mut sent: Option<(Id, String)> = None;
            let given = served(request.clone(), &mut unanswered, |to, outcome| {
                let Outcome::Error(raw) = outcome else {
                    panic!("a result answered a request of the adapter");
                };
                sent = Some((to.clone(), raw.get().to_owned()));
                result
            });
            assert!(given.is_none());
            assert_eq!(unanswered, counted);
            assert_eq!(sent, Some((id.clone(), expected.clone())));
        }
        // A stream message goes back to the caller and nothing is answered.
        let banner = line_with(S1_BOOT, "BOOT OK");
        let mut unanswered = 0;
        let given = served(banner.clone(), &mut unanswered, |_, _| {
            panic!("a stream message was answered")
        });
        assert_eq!(
            given.map(|message| message.raw().to_owned()),
            Some(banner.raw().to_owned())
        );
        assert_eq!(unanswered, 0);
    }

    #[test]
    fn the_lines_of_the_simulator_s_messages_stop_at_the_bound_and_the_rest_is_counted() {
        let log = line_with(STREAM_FAULTS, "\"log\"");
        let more = 3;
        let mut events = Some(futures::stream::iter(
            std::iter::repeat_n(Event::Message(log), LOG_LINES_MAX + more)
                .chain(std::iter::once(Event::Stderr(b"tail".to_vec()))),
        ));
        let waker = Waker::noop();
        let mut context = Context::from_waker(waker);
        let mut err = Vec::new();
        let mut said = Said::default();
        while batch(&mut events, &mut said, &mut err, &mut context) {}
        let text = String::from_utf8(err).unwrap();
        assert_eq!(
            text.matches("hbs: 시뮬레이터 log warn: u1: 1 message dropped\n")
                .count(),
            LOG_LINES_MAX
        );
        // What is not a message of the simulator is not bounded.
        assert!(text.ends_with("tail"), "{text}");
        assert_eq!(said.shown, LOG_LINES_MAX);
        assert_eq!(said.unshown, more as u64);
    }

    #[test]
    fn the_end_says_one_batch_at_most_and_all_of_a_stream_that_ended() {
        let waker = Waker::noop();
        let mut context = Context::from_waker(waker);
        let counts = Counts::default();
        let mut endless = Some(Flood::stderr(&counts, None));
        let mut err = Vec::new();
        let mut said = Said::default();
        assert!(batch(&mut endless, &mut said, &mut err, &mut context));
        assert_eq!(err.len(), EVENTS_AT_ONCE);
        assert!(endless.is_some());
        // A stream that ends: every event said, and the stream gone.
        let mut ended = Some(futures::stream::iter([
            Event::Stderr(b"a\x00\xff".to_vec()),
            Event::Stderr(b"\r\n".to_vec()),
        ]));
        let mut err = Vec::new();
        assert!(!batch(&mut ended, &mut said, &mut err, &mut context));
        assert_eq!(err, b"a\x00\xff\r\n");
        assert!(ended.is_none());
    }
}
