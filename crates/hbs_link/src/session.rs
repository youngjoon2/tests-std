//! Typed exchanges and receive handling shared by simulator and adapter endpoints.
//!
//! Only this module consumes a CheckedCall into its wire invocation. The endpoint worker
//! owns the RPC connection. The CLI has neither authority nor raw connection access.
//!
//! A request is written once ([`Exchange`]) and its reply is awaited up to the host limit
//! `sim_reply` (`hbs_cli.md` 5) from acceptance into the send queue, on the calling thread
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
//! sent twice (I7). Every endpoint uses `SafeOnEof`; only EndAdapter in the safety ladder may terminate it.

use std::ffi::OsString;
use std::future::Future;
use std::io::Write;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use futures::Stream;
use hbs_engine::resources::SessionSerial;
use hbs_engine::{
    CallKind, CallParts, CallReply, CheckedCall, ExchangeOutcome, RecoveryConfirmation,
    RecoverySession,
};
use hbs_record::SafePlanLine;
use hbs_record::version7::SessionWord;
use hbs_rpc::{
    DevicePolicy, EVENT_CAPACITY, Elapsed, EndReason, Environment, Event, Events, Id, Lane,
    LaunchSpec, Message, Outcome, PendingResponse, RawValue, Reaped, RequestError, Termination,
    connect_device, wait_until,
};
use hbs_schema::Name;
use hbs_wire::device::{
    Body, Close, Credit, DeviceOpen, Empty, ErrorData, ErrorKind, ErrorObject, Initialize, Invoke,
    Mark, MessageClass, Method, OpenMode, PeerInfo, Safe, SafePlan, SafePlanEntry, SimAdvance,
    Subscribe, value_to_wire,
};
use hbs_wire::session::{ArgSlot, SessionRead, SessionStart, SessionStop, SessionUpdate};
use hbs_wire::{Known, PROTOCOL, RawJson, WireError};

use crate::intake::{self, Received, Sessions, Subscriptions, Unpassed, Unserved};
use crate::reply::Opened;
use crate::text::{self, say};
use crate::why::Why;
use crate::{CALL_DEADLINE_MS, LOG_LINES_MAX, SESSION_EVENT_BUDGET, STREAM_CREDIT};

/// `host.name` of `initialize` (`hbs_wire.md` 7, OD-40).
const HOST_NAME: &str = "hbs";

/// `driver` of every `device.open` of a simulation session (`hbs_wire.md` 7).
const SIM_DRIVER: &str = "sim";

/// The most events taken in one go: between two looks at a waiting reply and at its limit
/// (said, or handed to the caller as messages, over as many calls of [`Link::next`] as it takes),
/// after a reply came, and at the end of the session. A receive queue that nothing writes to any
/// more holds at most `EVENT_CAPACITY` + 1 events, each with up to two reports of what was
/// dropped ahead of it, the session events with places of their own, then two reports and the last
/// event (`hbs_rpc.md`, contract 20): fewer than this. So one batch takes all that is left once the simulator exited, and all a simulator
/// wrote before a reply once that reply came; and a simulator that keeps writing, stderr or
/// messages, holds the host for one batch at most before it looks at the reply and at the limit
/// again (S2-C decisions 51, C10).
const EVENTS_AT_ONCE: usize = 4 * EVENT_CAPACITY + SESSION_EVENT_BUDGET;

const _: () = assert!(3 * (EVENT_CAPACITY + 1) + 3 <= EVENTS_AT_ONCE);

/// How one request ended.
#[derive(Debug)]
pub enum Answer {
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
pub struct Exchange<R: Future = PendingResponse> {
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

    fn poll_step<E: Stream<Item = Event> + Unpin>(
        &mut self,
        events: &mut Option<E>,
        said: &mut Said,
        err: &mut dyn Write,
        limit: Duration,
        serve: &mut dyn FnMut(Message) -> Option<Message>,
        cx: &mut Context<'_>,
    ) -> Poll<Step<R::Output>> {
        if self.ready.is_none() {
            let mut waiting = Waiting {
                reply: &mut self.reply,
                unlooked: &mut self.unlooked,
                events,
                said,
                err,
            };
            match Pin::new(&mut waiting).poll(cx) {
                Poll::Ready(Got::Message(message)) => {
                    if let Some(message) = serve(message) {
                        return Poll::Ready(Step::Message(message));
                    }
                    cx.waker().wake_by_ref();
                    return Poll::Pending;
                }
                Poll::Ready(Got::Reply(reply)) => self.ready = Some(reply),
                Poll::Pending if self.written.elapsed() >= limit => {
                    return Poll::Ready(Step::Elapsed);
                }
                Poll::Pending => return Poll::Pending,
            }
        }
        while self.after < EVENTS_AT_ONCE {
            self.after += 1;
            match take(events, said, err, cx) {
                Took::Message(message) => {
                    if let Some(message) = serve(message) {
                        return Poll::Ready(Step::Message(message));
                    }
                }
                Took::Said => {}
                Took::Idle => break,
            }
        }
        match self.ready.take() {
            Some(reply) => Poll::Ready(Step::Reply(reply)),
            None => unreachable!("a completed reply is consumed once"),
        }
    }

    pub(crate) fn remaining(&self, limit: Duration) -> Duration {
        limit.saturating_sub(self.written.elapsed())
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

/// The method a call of this kind is sent as.
fn method(kind: CallKind) -> Method {
    match kind {
        CallKind::Verb | CallKind::Reading => Method::DeviceInvoke,
        CallKind::SessionStart(_) => Method::DeviceSessionStart,
        CallKind::SessionUpdate(_) => Method::DeviceSessionUpdate,
        CallKind::SessionRead(_) => Method::DeviceSessionRead,
        CallKind::SessionStop(_) => Method::DeviceSessionStop,
    }
}

pub(crate) type PreparedCall = (CallParts, Result<Box<RawValue>, WireError>);

/// What [`Link::next`] gives.
pub enum Next {
    /// A `device.event` or a `device.session_event` that came while the request was outstanding,
    /// before its answer: for the caller to serve (`hbs_cli.md` 21.3). The answer is still to be
    /// taken.
    Stream(Message),
    /// How the request ended.
    Answer(Answer),
}

/// The last bytes of the simulator's stderr the link keeps for the record of a start that
/// failed (FR-VER-4): its own words of why it stopped serving.
pub const STDERR_TAIL_BYTES: usize = 1024;

/// The lines said of the simulator's own messages in a run (`hbs_cli.md` 21.5), and the last
/// [`STDERR_TAIL_BYTES`] bytes of its stderr.
#[derive(Clone, Debug, Default)]
struct Said {
    /// Lines written, up to `LOG_LINES_MAX`.
    shown: usize,
    /// Messages received past that bound and not written.
    unshown: u64,
    /// The last bytes of stderr as received.
    stderr: Vec<u8>,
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

/// The safe plans of one role's device.
#[derive(Clone, Debug)]
struct Plans {
    role: Name,
    /// The last one whose store was answered done.
    stored: Option<Vec<SafePlanLine>>,
    /// Those sent since whose store is not answered, or ended unknown.
    maybe: Vec<(u64, Vec<SafePlanLine>)>,
}

/// The connection to a running simulator, the roles it opened, its subscriptions and the
/// host's limit for one reply.
pub struct Link {
    transport: RecoverySession<crate::worker::Worker>,
    /// `None` once the stream ended.
    events: Option<Events>,
    sim_reply: Duration,
    /// The opened roles, in the order they were opened.
    opened: Vec<(Name, Opened)>,
    /// The subscriptions of the connection (`hbs_cli.md` 21.3).
    pub streams: Subscriptions,
    /// The sessions of the connection that may still send their event (`hbs_link.md`, SE3).
    pub sessions: Sessions,
    /// The safe plans each role's device may hold (SR2, `hbs_cli.md`, "P3-C2A").
    plans: Vec<Plans>,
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
pub struct Ended {
    pub reaped: Reaped,
    pub unsaid: u64,
    pub unserved: Unserved,
    pub unanswered: u64,
    /// The last [`STDERR_TAIL_BYTES`] bytes received of the simulator's stderr: its last bytes
    /// when `reaped` is `Exited`, else the last ones read by then.
    pub stderr: Vec<u8>,
}

/// The lane a request or notification of `method` is written on: the one its class names.
pub(crate) fn lane(method: Method) -> Lane {
    match method.class() {
        MessageClass::Urgent => Lane::Urgent,
        MessageClass::Kick => Lane::Kick,
        MessageClass::Flow => Lane::Flow,
        _ => Lane::Normal,
    }
}

impl Link {
    /// Launches the simulator `executable` with `args` in `cwd` (`hbs_cli.md` 6.4): an empty
    /// environment, `Termination::SafeOnEof` (a job of the connection's own that does not kill
    /// on close: dropping the link only gives the simulator EOF on its stdin, `hbs_link.md` 2),
    /// the receive classification of 21.3, and the launch awaited up to `sim_reply`. `Err` is
    /// the detail of `launch_failed`: the text of the launch error, or the deadline. After the
    /// deadline the launch is not awaited any longer and nothing is killed.
    pub fn launch(
        executable: &Path,
        args: Vec<OsString>,
        cwd: &Path,
        sim_reply: Duration,
    ) -> Result<Link, Why> {
        Self::launch_endpoint(
            &crate::EndpointLaunch {
                name: Name::new("simulator")
                    .ok_or_else(|| Why::Launch("invalid simulator name".to_owned()))?,
                executable: executable.to_path_buf(),
                args,
                pack_dir: cwd.to_path_buf(),
                environment: Vec::new(),
                role: crate::EndpointRole::Simulator,
            },
            sim_reply,
        )
    }

    pub(crate) fn launch_endpoint(
        launch: &crate::EndpointLaunch,
        sim_reply: Duration,
    ) -> Result<Self, Why> {
        let spec = LaunchSpec {
            executable: launch.executable.clone(),
            args: launch.args.clone(),
            cwd: launch.pack_dir.clone(),
            environment: Environment::ExplicitOnly(launch.environment.clone()),
            termination: Termination::SafeOnEof,
        };
        let policy = DevicePolicy {
            classify: intake::classify,
            reserve: crate::RECEIVE_RESERVE,
        };
        let mut launching = Box::pin(connect_device(spec, policy));
        match wait_until(&mut launching, sim_reply) {
            Ok(Ok((connection, events))) => Ok(Link {
                transport: RecoverySession::bind(
                    crate::worker::Worker::new(connection)
                        .map_err(|error| Why::Launch(error.to_string()))?,
                ),
                events: Some(events),
                sim_reply,
                opened: Vec::new(),
                streams: Subscriptions::default(),
                sessions: Sessions::default(),
                plans: Vec::new(),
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
    pub fn opened(&self) -> &[(Name, Opened)] {
        &self.opened
    }

    /// Counts a `device.event` that came while the engine did not run and did not pass the
    /// checks 1 to 3 of `hbs_cli.md` 21.3: it goes to no engine and no record, and the count is
    /// said at the end of the session (S2-C decisions 51, C7).
    pub fn unserved(&mut self, unpassed: &Unpassed) {
        self.unserved.count(unpassed);
    }

    /// Keeps what `role` was opened as.
    pub fn keep(&mut self, role: Name, opened: Opened) {
        self.opened.push((role, opened));
    }

    /// A request of this connection got no reply within `sim_reply`. It stays outstanding, and
    /// the host writes nothing more to the connection, not even `device.close` or `shutdown`
    /// (`hbs_cli.md` 6.6 3, and the lead's decision 1 on the review of S1-15): the simulator
    /// is ended by its input's end alone. Also after a request or a credit refused on a closed
    /// input whose end reason did not come within `sim_reply` ([`refusal`]): nothing can be
    /// written then.
    pub fn stalled(&self) -> bool {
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
    pub fn initialize(&mut self, manifest: &str, version: &str) -> Result<Exchange, Answer> {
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
    pub fn open(&mut self, role: &Name) -> Result<Exchange, Answer> {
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
    pub fn safe_plan(
        &mut self,
        role: &Name,
        revision: u64,
        entries: &[SafePlanLine],
    ) -> Result<Exchange, Answer> {
        let device = self.device(role);
        let sent = (revision, entries.to_vec());
        match self.plans.iter_mut().find(|plans| plans.role == *role) {
            Some(plans) => plans.maybe.push(sent),
            None => self.plans.push(Plans {
                role: role.clone(),
                stored: None,
                maybe: vec![sent],
            }),
        }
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
                    session_id: entry.session_id.clone(),
                })
                .collect(),
        };
        self.send(Method::DeviceSafePlan, body.encode())
    }

    /// How the store of `revision` of `role`'s plan ended.
    pub fn plan_answered(&mut self, role: &Name, revision: u64, outcome: &ExchangeOutcome) {
        let Some(plans) = self.plans.iter_mut().find(|plans| plans.role == *role) else {
            return;
        };
        let Some(at) = plans.maybe.iter().position(|(sent, _)| *sent == revision) else {
            return;
        };
        match outcome {
            ExchangeOutcome::Done => {
                plans.stored = Some(plans.maybe.remove(at).1);
                plans.maybe.clear();
            }
            ExchangeOutcome::Unknown { .. } => {}
            ExchangeOutcome::AdapterRejected { .. } | ExchangeOutcome::NotSent { .. } => {
                plans.maybe.remove(at);
            }
        }
    }

    /// The plans the device of `role` may run when it is asked to safe (SR2).
    pub fn plans(&self, role: &Name) -> Vec<Vec<SafePlanLine>> {
        self.plans
            .iter()
            .filter(|plans| plans.role == *role)
            .flat_map(|plans| {
                let maybe = plans.maybe.iter().map(|(_, entries)| entries);
                plans.stored.iter().chain(maybe).cloned()
            })
            .collect()
    }

    /// The answer to a session's call: what it says of the sessions that may send an event.
    pub fn session_answered(&mut self, kind: CallKind, reply: &CallReply) {
        let Some(session) = kind.session() else {
            return;
        };
        match reply {
            CallReply::Session { state, .. } => self.session_state(session, *state),
            CallReply::Unknown { .. } => self.session_state(session, SessionWord::Unknown),
            // A start that did not reach the device began no session; another call that did not
            // says nothing of its own.
            _ if matches!(kind, CallKind::SessionStart(_)) => {
                self.sessions.answered(session, false);
            }
            _ => {}
        }
    }

    /// An answer said that `session` is in `state`.
    fn session_state(&mut self, session: SessionSerial, state: SessionWord) {
        let may_run = matches!(state, SessionWord::Running | SessionWord::Unknown);
        self.sessions.answered(session, may_run);
    }

    /// The one entry of a device call. The call the guard let through is opened and sent once:
    /// as `device.invoke` on the role's endpoint and channel, or as the method of bundle E its
    /// kind names; its parts come back with the written request. An argument `hbs_wire` cannot
    /// encode leaves the request unwritten.
    pub fn invoke(
        &mut self,
        call: CheckedCall,
        deadline_ms: u64,
    ) -> (CallParts, Result<Exchange, Answer>) {
        let (parts, body) = self.prepare(call, deadline_ms);
        let exchange = self.send(method(parts.kind), body);
        if let (CallKind::SessionStart(session), Ok(_)) = (parts.kind, &exchange) {
            let device = self.device(&parts.role).device;
            self.sessions.starting(session, device);
        }
        (parts, exchange)
    }

    /// Consume an authorized call without writing it. The host reports `NotSent` when a
    /// record failure occurred before submission. The consumed token cannot be replayed.
    pub fn discard(call: CheckedCall) -> CallParts {
        call.into_parts()
    }

    pub(crate) fn prepare(&self, call: CheckedCall, deadline_ms: u64) -> PreparedCall {
        self.encode_call(Self::discard(call), deadline_ms)
    }

    pub(crate) fn prepare_recovery(
        &mut self,
        confirmation: &RecoveryConfirmation<'_>,
        deadline_ms: u64,
    ) -> Option<PreparedCall> {
        let parts = self
            .transport
            .with_confirmation(confirmation, |call| call.parts().clone())?;
        Some(self.encode_call(parts, deadline_ms))
    }

    fn encode_call(&self, parts: CallParts, deadline_ms: u64) -> PreparedCall {
        let Some((_, device)) = self.opened.iter().find(|(role, _)| *role == parts.role) else {
            let body = Err(WireError::Unencodable {
                detail: format!("role {} was not opened", parts.role.as_str()),
            });
            return (parts, body);
        };
        let device = device.clone();
        let args: Result<Vec<(String, ArgSlot)>, WireError> = parts
            .args
            .iter()
            .map(|(name, value)| {
                value_to_wire(value).map(|arg| (name.as_str().to_owned(), arg.into()))
            })
            .collect();
        let call = parts.serial.as_text();
        let body = args.and_then(|args| match parts.kind {
            CallKind::SessionStart(session) => SessionStart {
                device: device.device,
                endpoint: device.endpoint,
                call,
                session: parts.member.as_str().to_owned(),
                session_id: session.as_text(),
                channel: Some(device.channel),
                args,
                deadline_ms,
                artifact_dir: None,
            }
            .encode(),
            CallKind::SessionUpdate(session) => SessionUpdate {
                device: device.device,
                call,
                session_id: session.as_text(),
                args,
                deadline_ms,
            }
            .encode(),
            CallKind::SessionRead(session) => SessionRead {
                device: device.device,
                call,
                session_id: session.as_text(),
                deadline_ms,
            }
            .encode(),
            CallKind::SessionStop(session) => SessionStop {
                device: device.device,
                call,
                session_id: session.as_text(),
                deadline_ms,
            }
            .encode(),
            CallKind::Verb | CallKind::Reading => Invoke {
                device: device.device,
                endpoint: device.endpoint,
                call,
                verb: parts.member.as_str().to_owned(),
                channel: Some(device.channel),
                args,
                deadline_ms,
                artifact_dir: None,
            }
            .encode(),
        });
        (parts, body)
    }

    /// `device.safe` of the device of `role`, on the lane its method's class names, with what
    /// the role was opened as (its reply is read against that endpoint and channel).
    pub fn safe(&mut self, role: &Name) -> (Opened, Result<Exchange, Answer>) {
        let device = self.device(role);
        let body = Safe {
            device: device.device.clone(),
            deadline_ms: CALL_DEADLINE_MS,
        };
        let exchange = self.send(Method::DeviceSafe, body.encode());
        (device, exchange)
    }

    /// `sim.advance { to_ns }`.
    pub fn advance(&mut self, to_ns: u64) -> Result<Exchange, Answer> {
        self.send(Method::SimAdvance, SimAdvance { to_ns }.encode())
    }

    /// `device.subscribe` of the event reading or stream `stream` of the device of `role`
    /// (`hbs_cli.md` 21.2): on the role's endpoint and opened channel, with the credit
    /// [`STREAM_CREDIT`].
    pub fn subscribe(&mut self, role: &Name, stream: &Name) -> Result<Exchange, Answer> {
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
    pub fn mark(&mut self, subscription: &str) -> Result<Exchange, Answer> {
        let body = Mark {
            subscription: subscription.to_owned(),
        };
        self.send(Method::DeviceMark, body.encode())
    }

    /// `device.credit { subscription, credit: STREAM_CREDIT }` on the `Flow` lane, a
    /// notification that is not answered (`hbs_cli.md` 21.3 item 7), and the table's credit of
    /// the subscription grows by it. `Err` is why it was refused before it was written: the
    /// stream would stop for good, so the port is lost (21.4), for the actual reason of 6.5.
    pub fn credit(&mut self, subscription: &str) -> Result<(), Why> {
        let body = Credit {
            subscription: subscription.to_owned(),
            credit: STREAM_CREDIT,
        }
        .encode()
        .map_err(|error| Why::unencodable(&error))?;
        let method = Method::DeviceCredit;
        match self
            .transport
            .connection()
            .notify_in(lane(method), method.as_str(), Some(&body))
        {
            Ok(_written) => {
                self.streams.credited(subscription);
                Ok(())
            }
            Err(error) => Err(self.refused(&error)),
        }
    }

    /// A control notification, never a second invocation or a retry.
    pub fn cancel(&self, serial: hbs_engine::CallSerial) -> Result<(), Why> {
        let body = hbs_wire::device::Cancel {
            call: serial.as_text(),
        };
        let raw = body
            .encode()
            .map_err(|error| Why::Unencodable(format!("{error:?}")))?;
        self.notify(Method::DeviceCancel, &raw)
            .map_err(|error| Why::Transport(error.to_string()))
    }

    /// `device.close` of the device of `role`.
    pub fn close(&mut self, role: &Name) -> Result<Exchange, Answer> {
        let device = self.device(role);
        let body = Close {
            device: device.device,
        };
        self.send(Method::DeviceClose, body.encode())
    }

    /// `shutdown`.
    pub fn shutdown(&mut self) -> Result<Exchange, Answer> {
        self.send(Method::Shutdown, Empty {}.encode())
    }

    /// Writes one request once. `Err` is a request refused before it was written.
    pub(crate) fn send(
        &mut self,
        method: Method,
        params: Result<Box<RawValue>, WireError>,
    ) -> Result<Exchange, Answer> {
        let params = params.map_err(|error| Answer::NotWritten(Why::unencodable(&error)))?;
        match self
            .transport
            .connection()
            .request_in(lane(method), method.as_str(), Some(&params))
        {
            Ok(reply) => Ok(Exchange::new(reply)),
            Err(error) => Err(Answer::NotWritten(self.refused(&error))),
        }
    }

    pub(crate) fn start(
        &self,
        method: Method,
        params: &RawValue,
    ) -> Result<Exchange, hbs_rpc::Error> {
        self.transport
            .connection()
            .request_in(lane(method), method.as_str(), Some(params))
            .map(Exchange::new)
    }

    /// Why `hbs_rpc` refused to write a request or a notification ([`refusal`]). The limit
    /// passing on a closed input stalls the link: nothing can be written any more, and no
    /// further write waits for that reason again.
    fn refused(&mut self, error: &hbs_rpc::Error) -> Why {
        let why = refusal(
            error,
            self.transport.connection().termination(),
            self.sim_reply,
        );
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
    pub fn next(&mut self, exchange: &mut Exchange, err: &mut dyn Write) -> Next {
        let connection = self.transport.connection();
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

    /// Wait for the next typed device event or the caller's control input. `Ok(None)` is
    /// the caller's wake deadline; the exchange retains its own original reply deadline.
    pub fn next_or<F: Future + Unpin>(
        &mut self,
        exchange: &mut Exchange,
        err: &mut dyn Write,
        control: &mut F,
        wake_after: Duration,
    ) -> Result<Option<Next>, F::Output> {
        let limit = exchange.remaining(self.sim_reply).min(wake_after);
        let reply_limit = self.sim_reply;
        let mut waiting = futures::future::poll_fn(|cx| {
            if let Poll::Ready(input) = Pin::new(&mut *control).poll(cx) {
                return Poll::Ready(Err(input));
            }
            self.poll_next(exchange, reply_limit, err, cx)
                .map(|next| Ok(Some(next)))
        });
        match hbs_rpc::wait_until(&mut waiting, limit) {
            Ok(result) => result,
            Err(_) => {
                drop(waiting);
                let mut cx = Context::from_waker(Waker::noop());
                match self.poll_next(exchange, reply_limit, err, &mut cx) {
                    Poll::Ready(next) => Ok(Some(next)),
                    Poll::Pending => Ok(None),
                }
            }
        }
    }

    pub(crate) fn poll_next(
        &mut self,
        exchange: &mut Exchange,
        limit: Duration,
        err: &mut dyn Write,
        cx: &mut Context<'_>,
    ) -> Poll<Next> {
        let connection = self.transport.connection();
        let mut serve = |message| {
            served(message, &mut self.unanswered, |id, outcome| {
                connection.respond(id, outcome).map(drop)
            })
        };
        match exchange.poll_step(&mut self.events, &mut self.said, err, limit, &mut serve, cx) {
            Poll::Ready(Step::Message(message)) => Poll::Ready(Next::Stream(message)),
            Poll::Ready(Step::Reply(Ok(message))) => {
                Poll::Ready(Next::Answer(Answer::Reply(message)))
            }
            Poll::Ready(Step::Reply(Err(RequestError::NoResponse(reason)))) => {
                Poll::Ready(Next::Answer(Answer::Lost(Why::ended(&reason))))
            }
            Poll::Ready(Step::Elapsed) => {
                self.stalled = true;
                Poll::Ready(Next::Answer(Answer::Elapsed))
            }
            Poll::Pending => Poll::Pending,
        }
    }

    /// Between exchanges the simulator may still send stream events, or its
    /// connection may end. The caller owns the other wake source (debug control).
    pub fn poll_idle(
        &mut self,
        err: &mut dyn Write,
        end: &mut hbs_rpc::TerminationSignal,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Message, Why>> {
        if let Some(message) = self.poll_event(err, cx) {
            return Poll::Ready(Ok(message));
        }
        Pin::new(end)
            .poll(cx)
            .map(|reason| Err(Why::ended(&reason)))
    }
    pub(crate) fn poll_event(
        &mut self,
        err: &mut dyn Write,
        cx: &mut Context<'_>,
    ) -> Option<Message> {
        for _ in 0..EVENTS_AT_ONCE {
            match take(&mut self.events, &mut self.said, err, cx) {
                Took::Message(message) => {
                    if let Some(message) = served(message, &mut self.unanswered, |id, outcome| {
                        self.transport.connection().respond(id, outcome).map(drop)
                    }) {
                        return Some(message);
                    }
                }
                Took::Said => {}
                Took::Idle => return None,
            }
        }
        cx.waker().wake_by_ref();
        None
    }

    pub(crate) fn notify(&self, method: Method, params: &RawValue) -> Result<(), hbs_rpc::Error> {
        self.transport
            .connection()
            .notify_in(lane(method), method.as_str(), Some(params))
            .map(drop)
    }

    pub(crate) fn worker(&self) -> &crate::worker::Worker {
        self.transport.connection()
    }

    /// The termination signal of the connection: a test waits on it for the end of the
    /// simulator's output without taking any of its events.
    pub fn termination(&self) -> hbs_rpc::TerminationSignal {
        self.transport.connection().termination()
    }

    /// The host's limit for one reply from now on: a test gives the one stall it is about a
    /// limit that has passed, and every step before it a generous one it does not reach, so no
    /// step waits on real time (TS-14; the stage-wide review's tests-5).
    #[cfg(any(test, feature = "fixtures"))]
    pub fn limit_replies(&mut self, sim_reply: Duration) {
        self.sim_reply = sim_reply;
    }

    /// The answer of `started`, for a test of a session without subscriptions: a stream
    /// message is taken and goes nowhere.
    pub fn wait_for(&mut self, started: Result<Exchange, Answer>, err: &mut dyn Write) -> Answer {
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

    /// The identity of the simulator process, for a test that adds a member to its job or looks
    /// at its life.
    #[cfg(any(test, feature = "fixtures"))]
    pub fn stamp(&self) -> Result<hbs_rpc::ProcessStamp, hbs_rpc::Error> {
        self.transport.connection().stamp()
    }

    /// Whether the simulator process itself was seen to exit within `limit`, for a test whose
    /// next wait must not depend on when it does. Nothing is closed.
    #[cfg(any(test, feature = "fixtures"))]
    pub fn exited(&self, limit: Duration) -> bool {
        self.transport.connection().exited(limit).is_some()
    }

    /// Closes the simulator's stdin and waits up to `reap` for it to exit and for its job and
    /// its pipes to be done (`hbs_cli.md` 6.6, 4), then says what is left of its events, one
    /// batch at most: all of them once that wait completed (`Reaped::Exited`: nothing writes to
    /// the queue then), and no more than a batch otherwise. A `device.event` left there goes to
    /// no engine and is not said: the run has ended (as on the abort path, 21.3). A simulator
    /// that is still running is not killed: the connection is dropped (`SafeOnEof`).
    pub fn finish(mut self, reap: Duration, err: &mut dyn Write) -> Ended {
        let reaped = self.transport.connection().finish(reap);
        let mut context = Context::from_waker(Waker::noop());
        batch(&mut self.events, &mut self.said, err, &mut context);
        Ended {
            reaped,
            unsaid: self.said.unshown,
            unserved: self.unserved,
            unanswered: self.unanswered,
            stderr: std::mem::take(&mut self.said.stderr),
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
        Received::Stream | Received::SessionEvent => Some(message),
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
            said.stderr.extend_from_slice(&bytes);
            let over = said.stderr.len().saturating_sub(STDERR_TAIL_BYTES);
            said.stderr.drain(..over);
            None
        }
        Event::Message(message) => match intake::received(&message) {
            Received::Stream | Received::SessionEvent => Some(message),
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

    #[test]
    fn protocol_control_uses_exactly_its_reserved_lane() {
        use hbs_rpc::Lane;
        use hbs_wire::device::Method;
        for method in Method::ALL {
            let expected = match method {
                Method::DeviceSafe => Lane::Urgent,
                Method::DeviceKick => Lane::Kick,
                Method::DeviceCancel | Method::DeviceCredit => Lane::Flow,
                _ => Lane::Normal,
            };
            assert_eq!(super::lane(method), expected, "{method:?}");
        }
    }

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
    use crate::LOG_LINES_MAX;
    use crate::intake::{self, Received};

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
        crate::text::select(hbs_schema::language::Language::Korean).unwrap();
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
        crate::text::select(hbs_schema::language::Language::Korean).unwrap();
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

#[cfg(test)]
mod lanes {
    use super::*;

    /// FR-FNB-20: the lane of each host method is the one its class names. The conformance
    /// connection writes with this same function, so a `device.cancel` there cannot pass queued
    /// kicks and credits on the urgent lane as it did before the fix.
    #[test]
    fn each_host_method_goes_on_the_lane_of_its_class() {
        assert_eq!(lane(Method::DeviceCancel), Lane::Flow);
        assert_eq!(lane(Method::DeviceCredit), Lane::Flow);
        assert_eq!(lane(Method::DeviceKick), Lane::Kick);
        assert_eq!(lane(Method::DeviceSafe), Lane::Urgent);
        assert_eq!(lane(Method::DeviceInvoke), Lane::Normal);
    }
}
