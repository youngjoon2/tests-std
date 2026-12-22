//! Steps 10 to 13 of `hbs run` (`hbs_cli.md` 6.1, 6.4 to 6.6, 21): launch the simulator, greet
//! it, open the roles, drive the engine against it, and end the session.
//!
//! The engine is a state machine (OD-1): each list of effects it gives ends with one exchange
//! for the host, whose answer is the next input. The host's time `now` starts at 0 and moves
//! only when the simulator delivered a time (`TimeReached`) or a stream message under a
//! `sim.advance` carried one (`hbs_cli.md` 21.2); calls take no time (the virtual time rule,
//! `hbs_wire.md` 6). While an exchange is outstanding, the `device.event` messages that come
//! before its answer are handed to the engine in the order they came, each one's lines appended
//! and then its credit given back (B8, `hbs_cli.md` 21.3). The record lines the engine gives are
//! appended as they come, the lines of a capture to its attachment; the host adds its own faults
//! (`launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`) and the tail.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_catalog::{Reading, Registry};
use hbs_engine::{
    CallKind, CallParts, CallReply, Effect, Engine, EngineError, ExchangeOutcome, Input,
    OpenedRole, Outstanding, RunConfig, RunEnd, RunTarget, UnknownCause, roles_to_open,
};
use hbs_plan::{PlanRole, RunnablePlan};
use hbs_record::{EventBody, FaultEvent, FaultKind, SafePlanLine};
use hbs_rpc::{Message, Reaped};
use hbs_run_store::{RunStore, StoreError};
use hbs_schema::{ClockName, Detail, Name, Nanos, TimeSpan};

use crate::error::CliError;
use crate::intake::{Received, SessionTaken, Taken, received};
use crate::limits::{CALL_DEADLINE_MS, HostLimits};
use crate::link::{Answer, Ended, Exchange, Link, Next};
use crate::packs::command::host::{Bound, Host as Commands, PROCESS_LIMIT, Woke};
use crate::reply::{self, Advance, Closing, Opened};
use crate::text::{self, RECORD_FILE, say};
use crate::why::Why;

/// The detail of a subscription refused before it was sent because the connection holds
/// `STREAM_BUDGET` subscriptions (B8, `hbs_cli.md` 21.6, `hbs_record.md` 5.4).
const STREAM_BUDGET_WORD: &str = "stream_budget";

/// The detail of a session's start that was not sent because `SESSION_EVENT_BUDGET` sessions of
/// the connection may still send their event (SE5 of `hbs_link.md`, `hbs_record.md` 5.4).
const SESSION_BUDGET_WORD: &str = "session_budget";

/// What a session is run with.
pub(crate) struct Launch<'a> {
    pub target: RunTarget,
    pub sim_host: &'a std::path::Path,
    pub args: Vec<std::ffi::OsString>,
    /// The 64 hex digits of the registry digest (`manifest_sha256`).
    pub manifest: &'a str,
    pub tool_version: &'a str,
    /// The programs of the code commands the run admitted (FR judgment D-8: those that declare
    /// `host_only`), which the session runs when the engine launches them.
    pub commands: Vec<crate::packs::command::Program>,
    /// The tests of a Python or CSV file (ADR 0076).
    pub programs: Option<crate::packs::program::host::Programs>,
}

/// The host of one run: its record, its error stream and its limits.
pub(crate) struct Host<'a, 'b> {
    pub store: RunStore,
    pub err: &'a mut (dyn Write + 'b),
    pub limits: HostLimits,
    pub bridge: Option<Arc<crate::run_bridge::RunBridge>>,
    pub power: crate::console::Power<crate::console::SystemPower>,
    /// Given the link each time the host starts awaiting the answer of a request it wrote to
    /// the simulator ([`Host::settled`], `Drive::wait`): the greeting, each open, each request
    /// of the engine's run, each request that ends the session or safes it (the exchange a
    /// stopped run left outstanding is awaited once more on the abort path). The product's
    /// does nothing ([`unpaced`]). A test gives the one stall it is about a limit that has
    /// passed and every request before it one it does not reach (`Link::limit_replies`), so
    /// that no step waits on real time (TS-14; packages LOAD-5, LOAD-6: one short limit for
    /// the launch, the greeting and the requests before the stall failed as another fault when
    /// a loaded machine started the simulator slowly).
    pub pace: &'a mut (dyn FnMut(&mut Link) + 'b),
}

/// The pace of the product's runs: the link keeps the host's `sim_reply` for every request.
pub(crate) fn unpaced(_: &mut Link) {}

/// Why a session stopped while the simulator runs, and the message that says it (`hbs_cli.md`
/// 8.3, 8.4): written after the safing, before the line that says the record is incomplete.
pub(crate) struct Failure {
    error: CliError,
    said: String,
}

impl Failure {
    /// An error of the engine.
    fn engine(error: EngineError) -> Failure {
        Failure {
            said: text::engine(&error),
            error: CliError::Engine(error),
        }
    }
}

/// A session that stops while the simulator runs (`hbs_cli.md` 6.1, 21.3 "중단 길"). Boxed: it
/// travels in the `Err` of every step of the drive.
pub(crate) struct Stop(Box<Stopped>);

/// What [`Stop`] holds.
struct Stopped {
    failure: Failure,
    /// The subscription of the received `device.event` whose effects (or whose input to the
    /// engine) failed: it never got its credit back, which is given first (21.3, the abort
    /// path item 2).
    credit: Option<String>,
    /// The exchange that was outstanding: its answer is awaited before the safing.
    pending: Option<Exchange>,
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Stop {
        Stop(Box::new(Stopped {
            failure,
            credit: None,
            pending: None,
        }))
    }
}

/// Why no engine takes the `device.event` messages that come while the host waits for an answer
/// ([`Host::settled`], `hbs_cli.md` 21.9 item 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// The engine does not run: before it starts (the greeting, the opens, the closes after
    /// `open_failed`) or after it completed (the closes and `shutdown`). A message that does
    /// not pass the checks 1 to 3 of 21.3 is counted by the check, and the counts are said at
    /// the end of the session (S2-C decisions 51, C7).
    NotRunning,
    /// The run stopped (21.3 "중단 길"): such a message gets nothing more (item 2).
    Aborting,
}

impl Host<'_, '_> {
    /// Appends a line to the record.
    pub(crate) fn append(&mut self, body: &EventBody) -> Result<(), StoreError> {
        self.store.append(body)?;
        if let Some(bridge) = &self.bridge {
            bridge.recorded(body);
        }
        Ok(())
    }

    /// The tail.
    pub(crate) fn tail(&mut self) -> Result<(), CliError> {
        self.append(&EventBody::Tail)
            .map_err(|error| self.store_failed(error))
    }

    /// A store error once the run folder exists: its message and the line that says the
    /// record is incomplete (`hbs_cli.md` 8.3).
    pub(crate) fn store_failed(&mut self, error: StoreError) -> CliError {
        let folder = self.store.folder().to_path_buf();
        say(self.err, &text::store(&error, &folder.join(RECORD_FILE)));
        say(self.err, &text::incomplete(&folder));
        CliError::Store(error)
    }

    /// A store error of the record while the simulator runs, to be said after the safing.
    fn record_failure(&self, error: StoreError) -> Failure {
        Failure {
            said: text::store(&error, &self.store.folder().join(RECORD_FILE)),
            error: CliError::Store(error),
        }
    }

    /// Appends a line to the attachment of the capture `handle` (`hbs_cli.md` 21.2 `Capture`).
    /// A failure stops the run as a failed record line does (6.1, 8.3), with the text of the
    /// attachment.
    fn capture(&mut self, handle: &Name, body: &EventBody) -> Result<(), Failure> {
        match self.store.append_attachment(handle, body) {
            Ok(_) => Ok(()),
            Err(error) => {
                let file = text::attachment_file(self.store.folder(), handle.as_str());
                Err(Failure {
                    said: text::attachment_store(&error, &file, handle.as_str()),
                    error: CliError::Store(error),
                })
            }
        }
    }

    /// A fault of the host itself, before or after the engine ran: no time of the engine.
    fn fault(&mut self, kind: FaultKind, detail: Option<Detail>) -> Result<(), StoreError> {
        self.append(&EventBody::Fault(FaultEvent {
            kind,
            detail,
            at: None,
            clock: None,
        }))
    }

    /// The input after the simulator was lost: the port-lost message, and the detail of the
    /// actual reason (`hbs_record.md` 5.4) for the engine to record.
    fn lost(&mut self, why: &Why, now: Nanos, outstanding: Outstanding) -> Input {
        say(
            self.err,
            &text::port_lost(
                &why.reason_in(self.limits.sim_reply, crate::presentation::language()),
            ),
        );
        Input::PortLost {
            detail: why.detail(),
            now,
            outstanding,
        }
    }

    /// The input of an exchange: `reply` makes it of the reply; without one the simulator is
    /// lost (`hbs_cli.md` 6.5): the request was refused before it was written, the connection
    /// ended before the reply, or the limit passed.
    fn answered(
        &mut self,
        answer: Answer,
        now: Nanos,
        reply: impl FnOnce(&mut Self, Message) -> Input,
    ) -> Input {
        match answer {
            Answer::Reply(message) => reply(self, message),
            Answer::NotWritten(why) => self.lost(&why, now, Outstanding::NotWritten),
            Answer::Lost(why) => {
                self.lost(&why, now, Outstanding::Written(UnknownCause::ReplyLost))
            }
            Answer::Elapsed => self.lost(
                &Why::Deadline,
                now,
                Outstanding::Written(UnknownCause::Deadline),
            ),
        }
    }

    /// The answer of a request the engine does not take (the greeting and the opens before it
    /// runs, the requests that end the session, the safing of a run that stopped): a
    /// `device.event` that comes meanwhile goes to no engine, and one that passes the checks 1
    /// to 3 of `hbs_cli.md` 21.3 gets its credit back, so that the simulator can answer (the
    /// abort path, item 2: V4). One that does not pass is counted by the check while the engine
    /// does not run ([`Phase::NotRunning`], 21.9 item 5) and gets nothing more on the abort path.
    /// A credit refused before it was written ends the wait as the connection's end does:
    /// nothing more is sent.
    fn settled(
        &mut self,
        link: &mut Link,
        started: Result<Exchange, Answer>,
        phase: Phase,
    ) -> Answer {
        let mut exchange = match started {
            Ok(exchange) => exchange,
            Err(answer) => return answer,
        };
        (self.pace)(link);
        loop {
            match link.next(&mut exchange, self.err) {
                Next::Answer(answer) => return answer,
                // A session's event goes to no engine either, and it has no credit.
                Next::Stream(message) if received(&message) == Received::SessionEvent => {}
                Next::Stream(message) => match link.streams.passed(&message) {
                    Ok(subscription) => {
                        if let Err(why) = link.credit(&subscription) {
                            return Answer::Lost(why);
                        }
                    }
                    Err(unpassed) => {
                        if phase == Phase::NotRunning {
                            link.unserved(&unpassed);
                        }
                    }
                },
            }
        }
    }

    /// Says how a request to end the session (`device.close`, `shutdown`) went (`hbs_cli.md`
    /// 6.6, 8.5): an error reply or a reply not understood is said, and the session goes on. Its
    /// reply is not recorded. `false` when it got no reply: no further request is sent.
    fn closing(&mut self, answer: Answer) -> bool {
        let Some(message) = self.replied(answer) else {
            return false;
        };
        match reply::closed(&message) {
            Closing::Done => {}
            Closing::Answered { kind, detail } => {
                say(self.err, &text::closing_error(kind, detail.as_deref()));
            }
            Closing::NotUnderstood(raw) => {
                say(self.err, &text::closing_not_understood(&raw));
            }
        }
        true
    }

    /// The reply of a request that ends the session, whose answer is not recorded; without
    /// one, why is said and there is none: the limit passed, or the request was refused before
    /// it was written or the connection ended before the reply. The record already holds its
    /// end, so the second case is the line of ending, not a fault line (`hbs_cli.md` 6.6, the
    /// lead's decision on F4 of the review of S1-15).
    fn replied(&mut self, answer: Answer) -> Option<Message> {
        match answer {
            Answer::Reply(message) => Some(message),
            Answer::Elapsed => {
                say(self.err, &text::closing_no_answer(self.limits.sim_reply));
                None
            }
            Answer::NotWritten(why) | Answer::Lost(why) => {
                say(
                    self.err,
                    &text::closing_lost(
                        &why.reason_in(self.limits.sim_reply, crate::presentation::language()),
                    ),
                );
                None
            }
        }
    }

    /// `device.close` for every opened role in the order they were opened, then `shutdown`,
    /// as long as each got a reply. Nothing when a request already went unanswered within the
    /// limit ([`Link::stalled`]).
    fn close_all(&mut self, link: &mut Link, phase: Phase) {
        if link.stalled() {
            return;
        }
        let roles: Vec<Name> = link.opened().iter().map(|(role, _)| role.clone()).collect();
        for role in &roles {
            let started = link.close(role);
            let answer = self.settled(link, started, phase);
            if !self.closing(answer) {
                return;
            }
        }
        let started = link.shutdown();
        let answer = self.settled(link, started, phase);
        self.closing(answer);
    }

    /// Closes the simulator's stdin and waits for it to exit (`hbs_cli.md` 6.6, 4): a simulator
    /// that did not exit within `reap` is `sim_not_exited` and is not killed; one whose exit was
    /// not seen because the wait failed is `sim_not_exited` with the error. One that exited is no
    /// fault, also when what is left of its job or its output was not confirmed to end: that is
    /// said and not recorded (SIM-REAP). `record` is false when the record takes no more lines.
    /// Then the lines that count what the session did not say or serve, each when its
    /// count is not 0: the messages of the simulator received past `LOG_LINES_MAX` lines (21.5),
    /// the `device.event` messages no engine took that failed a check (21.9 item 5), and the
    /// answers `unsupported` refused while the connection was alive (21.9 item 6).
    fn finish(&mut self, link: Link, record: bool) -> Result<(), StoreError> {
        let ended = link.finish(self.limits.reap, self.err);
        self.settle(ended, record)
    }

    /// What [`Link::finish`] found, said and, when `record`, recorded (6.6).
    fn settle(&mut self, ended: Ended, record: bool) -> Result<(), StoreError> {
        let reap = self.limits.reap;
        let Ended {
            reaped,
            unsaid,
            unserved,
            unanswered,
            ..
        } = ended;
        let stored = match reaped {
            Reaped::Exited(_) => Ok(()),
            Reaped::Unsettled { failure, .. } => {
                let error = failure.map(|error| error.to_string());
                say(self.err, &text::sim_unsettled(reap, error.as_deref()));
                Ok(())
            }
            Reaped::StillRunning => {
                say(self.err, &text::sim_not_exited(reap));
                if record {
                    self.fault(FaultKind::SimNotExited, None)
                } else {
                    Ok(())
                }
            }
            Reaped::Failed(error) => {
                let text = error.to_string();
                say(self.err, &text::sim_reap_failed(&text));
                if record {
                    self.fault(
                        FaultKind::SimNotExited,
                        Some(Detail {
                            kind: "reap".to_owned(),
                            text: Some(text),
                        }),
                    )
                } else {
                    Ok(())
                }
            }
        };
        if unsaid > 0 {
            say(self.err, &text::unsaid(unsaid));
        }
        if let Some(line) = text::unserved(unserved.unread, unserved.unknown, unserved.uncredited) {
            say(self.err, &line);
        }
        if unanswered > 0 {
            say(self.err, &text::unanswered(unanswered));
        }
        stored
    }

    /// After a store error or an engine error while the simulator runs: make it safe as far as
    /// it goes, then [`Host::give_up`] (`hbs_cli.md` 6.1, 20.7, 21.3 "중단 길"). Nothing more is
    /// recorded and nothing more goes to the engine: the run has already failed.
    ///
    /// 1. When a received `device.event` failed, its credit is given back first; then the
    ///    exchange that was outstanding is awaited up to `sim_reply` (21.3, abort path item 2).
    ///    Its answer, whatever it is, is not handed over (item 3). Without it, or when the
    ///    connection ends or a credit is refused meanwhile, nothing more is sent (item 4). The
    ///    same holds for the exchange a received message left outstanding when it lost the port
    ///    and the credit that message owed, when the run failed before it ended (S2-C decisions
    ///    51, C9 and F4, 21.9 item 13): the safing comes first, after that answer, and the
    ///    failure is said after it.
    /// 2. `device.safe` for every opened role in the order of the stored safe plan (20.7): the
    ///    opened roles `safe_order` names, in its order, then the others in the order they were
    ///    opened; then `device.close` in open order and `shutdown`, as long as each got a reply
    ///    and none went unanswered before.
    ///
    /// While these wait, a `device.event` goes to no engine and gets its credit back when it
    /// passes the checks 1 to 3 ([`Host::settled`]). How the safing went is said instead of
    /// recorded (AGENTS 2.2, 2.6, HB-17): a reply that is not done or does not say the role's
    /// channel was commanded ([`Host::safed`]), and then every opened channel that no reply said
    /// was commanded, with its end state unknown. That holds too for a role whose `device.safe`
    /// got no reply or was not sent.
    fn abort(&mut self, mut link: Link, stop: Stop, safe_order: &[Name]) -> CliError {
        let Stopped {
            failure,
            credit,
            pending,
        } = *stop.0;
        let sim_reply = self.limits.sim_reply;
        let mut going = !link.stalled();
        if going
            && let Some(subscription) = credit
            && let Err(why) = link.credit(&subscription)
        {
            say(
                self.err,
                &text::closing_lost(&why.reason_in(sim_reply, crate::presentation::language())),
            );
            going = false;
        }
        if going && let Some(exchange) = pending {
            match self.settled(&mut link, Ok(exchange), Phase::Aborting) {
                Answer::Reply(_) => {}
                Answer::Elapsed => {
                    say(self.err, &text::abort_unanswered(sim_reply));
                    going = false;
                }
                Answer::NotWritten(why) | Answer::Lost(why) => {
                    say(
                        self.err,
                        &text::closing_lost(
                            &why.reason_in(sim_reply, crate::presentation::language()),
                        ),
                    );
                    going = false;
                }
            }
        }
        let opened = safing_order(link.opened(), safe_order);
        for (role, device) in &opened {
            let commanded = if going {
                let (_, started) = link.safe(role);
                let answer = self.settled(&mut link, started, Phase::Aborting);
                match self.replied(answer) {
                    Some(message) => {
                        let plans = link.plans(role);
                        self.safed(role, device, &message, &plans)
                    }
                    None => {
                        going = false;
                        false
                    }
                }
            } else {
                false
            };
            if !commanded {
                say(
                    self.err,
                    &text::safe_unconfirmed(role.as_str(), &device.channel),
                );
            }
        }
        if going {
            self.close_all(&mut link, Phase::Aborting);
        }
        self.give_up(link, failure)
    }

    /// The reply to the `device.safe` that [`Host::abort`] sent for `role`, opened as `device`:
    /// true when it is done and says the role's channel was commanded. Otherwise it is said
    /// with the messages of `crate::text` for this safing: an error reply by its kind and
    /// `detail`, a reply not understood, and a done reply that does not say the channel was
    /// commanded, by the text received. It is not recorded.
    fn safed(
        &mut self,
        role: &Name,
        device: &Opened,
        message: &Message,
        plans: &[Vec<SafePlanLine>],
    ) -> bool {
        let role = role.as_str();
        let opened = [(device.endpoint.as_str(), device.channel.as_str())];
        let (outcome, channels, _) = reply::safe_planned(message, &opened, plans);
        match outcome {
            ExchangeOutcome::Done => {
                // Every action of the plan on the channel was commanded.
                let commanded = !channels.is_empty()
                    && channels.iter().all(|entry| entry.commanded == Some(true));
                if !commanded {
                    say(
                        self.err,
                        &text::safe_not_commanded(role, &reply::received(message)),
                    );
                }
                commanded
            }
            ExchangeOutcome::Unknown {
                cause: UnknownCause::NotUnderstood,
                ..
            } => {
                say(
                    self.err,
                    &text::safe_not_understood(role, &reply::received(message)),
                );
                false
            }
            ExchangeOutcome::AdapterRejected { detail }
            | ExchangeOutcome::NotSent { detail }
            | ExchangeOutcome::Unknown { detail, .. } => {
                say(
                    self.err,
                    &text::safe_error(role, &detail.kind, detail.text.as_deref()),
                );
                false
            }
        }
    }

    /// The end of a run that failed while the simulator runs, with no request sent: stdin
    /// closed and the bounded wait, writing nothing more to the record; then the failure's
    /// message and the line that says the record is incomplete (`hbs_cli.md` 6.1).
    fn give_up(&mut self, link: Link, failure: Failure) -> CliError {
        // Nothing more is recorded, so the end of the wait has nothing to add to the record.
        let ended = link.finish(self.limits.reap, self.err);
        self.gave_up(ended, failure)
    }

    /// [`Host::give_up`] once the link has ended.
    fn gave_up(&mut self, ended: Ended, failure: Failure) -> CliError {
        if let Err(error) = self.power.changed(false) {
            say(
                self.err,
                &crate::engine_control::error_message_in(crate::presentation::language(), &error),
            );
        }
        let _nothing = self.settle(ended, false);
        let folder = self.store.folder().to_path_buf();
        say(self.err, &failure.said);
        say(self.err, &text::incomplete(&folder));
        failure.error
    }
}

/// The opened roles in the order of the stored safe plan (`hbs_cli.md` 20.7, `hbs_engine.md`
/// 16.12): those `safe_order` names, in its order and each once, then the others in the order
/// they were opened. The host does not know the order the run powered the roles in; this is
/// the order the engine stored and the simulator would run.
fn safing_order(opened: &[(Name, Opened)], safe_order: &[Name]) -> Vec<(Name, Opened)> {
    let mut order: Vec<(Name, Opened)> = Vec::new();
    for role in safe_order {
        if let Some(entry) = opened.iter().find(|(opened, _)| opened == role)
            && !order.iter().any(|(known, _)| known == role)
        {
            order.push(entry.clone());
        }
    }
    for entry in opened {
        if !order.iter().any(|(known, _)| *known == entry.0) {
            order.push(entry.clone());
        }
    }
    order
}

/// The first plan uses the declared opened roles, then the rest in opening order.
pub(crate) fn check_safe_order(
    declared: &[Name],
    routing: &[hbs_engine::SafeOrderBinding],
) -> Result<(), EngineError> {
    let remaining = routing
        .iter()
        .map(|binding| &binding.role)
        .filter(|role| !declared.contains(role));
    let order = declared
        .iter()
        .filter(|role| routing.iter().any(|binding| &binding.role == *role))
        .chain(remaining)
        .cloned()
        .collect::<Vec<_>>();
    hbs_engine::validate_session_order(declared, &order, routing)
}

/// Steps 10 to 13 and the tail. `Err` only when the record could not be written or the engine
/// refused the host: every message has been written then.
pub(crate) fn run(
    host: &mut Host<'_, '_>,
    launch: Launch<'_>,
    plan: RunnablePlan,
    registry: Arc<Registry>,
    profile: Arc<DutProfile>,
) -> Result<(), CliError> {
    let limits = host.limits;
    if let Some(bridge) = &host.bridge
        && let Err(e) = bridge.check_debug(&plan)
    {
        return Err(CliError::Engine(e));
    }
    // 10: launch.
    let mut link = match Link::launch(
        launch.sim_host,
        launch.args,
        host.store.folder(),
        limits.sim_reply,
    ) {
        Ok(link) => link,
        Err(why) => {
            say(
                host.err,
                &text::launch_failed(
                    launch.sim_host,
                    &why.reason_in(limits.sim_reply, crate::presentation::language()),
                ),
            );
            host.fault(FaultKind::LaunchFailed, Some(why.detail()))
                .map_err(|error| host.store_failed(error))?;
            return host.tail();
        }
    };

    // 11: greet, then open the roles the run opens (20.7). A greeting that does not come within
    // the limit means the simulator did not start serving: `launch_failed` (`hbs_cli.md` 5).
    let reason = |why: &Why| why.reason_in(limits.sim_reply, crate::presentation::language());
    let started = link.initialize(launch.manifest, launch.tool_version);
    let failed = match host.settled(&mut link, started, Phase::NotRunning) {
        Answer::Reply(message) => reply::initialized(&message, launch.manifest)
            .err()
            .map(|why| {
                (
                    FaultKind::HandshakeFailed,
                    text::handshake_failed(&reason(&why)),
                    why,
                )
            }),
        Answer::Elapsed => Some((
            FaultKind::LaunchFailed,
            text::launch_failed(launch.sim_host, &reason(&Why::Deadline)),
            Why::Deadline,
        )),
        Answer::NotWritten(why) | Answer::Lost(why) => Some((
            FaultKind::HandshakeFailed,
            text::handshake_failed(&reason(&why)),
            why,
        )),
    };
    let safe_order: Vec<Name> = profile.safe_order.clone().unwrap_or_default();
    if let Some((kind, message, why)) = failed {
        say(host.err, &message);
        return end_early(host, link, kind, why, false, &safe_order);
    }
    // The roles the run opens (`hbs_cli.md` 20.7 step 11): `roles_to_open`, in its order. A
    // plan it does not take is the error `Engine::new` gives, and no role is opened.
    let roles: Vec<PlanRole> = plan.plan().roles().to_vec();
    let to_open = match roles_to_open(&plan, &registry, &profile) {
        Ok(names) => names,
        Err(error) => {
            return Err(host.abort(link, Failure::engine(error).into(), &safe_order));
        }
    };
    for name in &to_open {
        let Some(role) = roles.iter().find(|role| role.role == *name) else {
            unreachable!("roles_to_open names a role of the plan: {}", name.as_str())
        };
        let Some(kind) = registry.type_by_id(&role.type_id) else {
            unreachable!("roles_to_open fits the role {} to its type", name.as_str())
        };
        let started = link.open(&role.role);
        let opened = match host.settled(&mut link, started, Phase::NotRunning) {
            Answer::Reply(message) => reply::opened(&message, kind, registry.units()),
            Answer::Elapsed => Err(Why::Deadline),
            Answer::NotWritten(why) | Answer::Lost(why) => Err(why),
        };
        match opened {
            Ok(opened) => link.keep(role.role.clone(), opened),
            Err(why) => {
                say(
                    host.err,
                    &text::open_failed(
                        role.role.as_str(),
                        &why.reason_in(limits.sim_reply, crate::presentation::language()),
                    ),
                );
                return end_early(host, link, FaultKind::OpenFailed, why, true, &safe_order);
            }
        }
    }

    // 12: the engine, driven to its end.
    let config = RunConfig {
        target: launch.target,
        session: hbs_engine::SessionShape::SIMULATOR,
        call_deadline_ms: CALL_DEADLINE_MS,
    };
    let mut engine = match Engine::new(plan, registry.clone(), profile, config) {
        Ok(engine) => engine,
        Err(error) => {
            return Err(host.abort(link, Failure::engine(error).into(), &safe_order));
        }
    };
    if let Some(bridge) = &host.bridge
        && let Err(e) = bridge.configure_debug(&mut engine)
    {
        return Err(host.abort(link, Failure::engine(e).into(), &safe_order));
    }
    // Contract 29d: `ratings` and `groups` are what the endpoint reported, typed from the open
    // reply (`hbs_cli.md` 11.3, `reply::opened`): an empty list is an endpoint that reported
    // none (S2-C decisions 39 item 9).
    let routing: Vec<_> = link
        .opened()
        .iter()
        .map(|(role, device)| hbs_engine::SafeOrderBinding {
            role: role.clone(),
            device: device.device.clone(),
            connection: "simulator".to_owned(),
        })
        .collect();
    if let Err(error) = check_safe_order(&safe_order, &routing) {
        let EngineError::SafeOrderRefused(refusal) = error else {
            return Err(host.abort(link, Failure::engine(error).into(), &safe_order));
        };
        say(
            host.err,
            &crate::load_text::refusal_spelling(&refusal.kind, &refusal.subject, None),
        );
        let event = EventBody::Refused(hbs_record::Refused {
            session: None,
            stage: hbs_record::RefusalStage::Preflight,
            diagnostics: Vec::new(),
            preflight: vec![*refusal],
        });
        if let Err(error) = host.append(&event) {
            let failure = host.record_failure(error);
            return Err(host.abort(link, failure.into(), &safe_order));
        }
        host.close_all(&mut link, Phase::NotRunning);
        host.finish(link, true)
            .map_err(|error| host.store_failed(error))?;
        return host.tail();
    }
    let opened = link
        .opened()
        .iter()
        .map(|(role, device)| OpenedRole {
            endpoint: device.endpoint.clone(),
            role: role.clone(),
            channels: vec![device.channel.clone()],
            ratings: device.ratings.clone(),
            groups: device.groups.clone(),
        })
        .collect();
    let mut commands = Commands::new(
        launch.commands,
        Bound::RealTime(PROCESS_LIMIT),
        launch.target.clock(),
    );
    let mut programs = crate::packs::program::host::Host::new(launch.programs);
    // Real speed is the engine control's start member (FX-START); `hbs run` has none.
    let pace = host
        .bridge
        .as_ref()
        .filter(|bridge| bridge.real_time())
        .map(|_| crate::pace::Pacer::default());
    let driven = Drive {
        host: &mut *host,
        link: &mut link,
        engine: &mut engine,
        roles: &roles,
        registry: &registry,
        clock: launch.target.clock(),
        now: Nanos(0),
        abandoned: None,
        wake: None,
        record_failure: None,
        unconfirmed: Vec::new(),
        interrupted: None,
        commands: &mut commands,
        programs: &mut programs,
        command_inputs: VecDeque::new(),
        pace,
    }
    .run(opened);
    // The code command processes end with the engine: on the abort path their connections are
    // dropped, which ends the trees they own; otherwise each is given the end of its input first.
    let (end, record_failure) = match driven {
        Ok(end) => end,
        Err(stop) => {
            drop(commands);
            drop(programs);
            return Err(host.abort(link, stop, &safe_order));
        }
    };
    commands.finish(limits.reap);
    programs.finish(limits.reap);

    // 13: end the session, then the tail.
    if end != RunEnd::PortLost && !link.stalled() {
        host.close_all(&mut link, Phase::NotRunning);
    }
    host.power.changed(false)?;
    if let Some(failure) = record_failure {
        return Err(host.give_up(link, failure));
    }
    host.finish(link, true)
        .map_err(|error| host.store_failed(error))?;
    host.tail()
}

/// A session that ends before the engine ran (`hbs_cli.md` 6.6, 3): the fault, the roles
/// opened so far closed and `shutdown` when `close` (after `open_failed`, unless the open went
/// unanswered within the limit), the bounded wait, the tail. After a failed greeting (`close`
/// false) no request is sent, also when its fault could not be stored.
fn end_early(
    host: &mut Host<'_, '_>,
    mut link: Link,
    kind: FaultKind,
    why: Why,
    close: bool,
    safe_order: &[Name],
) -> Result<(), CliError> {
    if close {
        if let Err(error) = host.fault(kind, Some(why.detail())) {
            let failure = host.record_failure(error);
            return Err(host.abort(link, failure.into(), safe_order));
        }
        host.close_all(&mut link, Phase::NotRunning);
        host.finish(link, true)
            .map_err(|error| host.store_failed(error))?;
        return host.tail();
    }
    // Nothing was opened. A simulator that stopped serving said why on its stderr: the link
    // ends first so that the words read by then are there, and the fault keeps them when its
    // own detail has no text (FR-VER-4); the record still holds the fault before what the end
    // found.
    let ended = link.finish(host.limits.reap, host.err);
    let mut detail = why.detail();
    if detail.text.is_none() && !ended.stderr.is_empty() {
        detail.text = Some(String::from_utf8_lossy(&ended.stderr).trim_end().to_owned());
    }
    if let Err(error) = host.fault(kind, Some(detail)) {
        let failure = host.record_failure(error);
        return Err(host.gave_up(ended, failure));
    }
    host.settle(ended, true)
        .map_err(|error| host.store_failed(error))?;
    host.tail()
}

/// What the answer to a call of the reading `member` of `role` is read against.
fn called(
    roles: &[PlanRole],
    registry: &Registry,
    role: &Name,
    member: &Name,
) -> Option<hbs_link::ReadingDeclaration> {
    let type_id = &roles.iter().find(|planned| planned.role == *role)?.type_id;
    crate::link_schema::called(registry.type_by_id(type_id)?, member)
}

/// The event reading whose items a subscription of `stream` of `role` carries (`hbs_engine.md`
/// 16.1 `StreamItem`): the event reading of that name, or the reading the stream of that name
/// records (`Stream::records`). `None` for a stream that records none.
fn items_reading<'r>(
    roles: &[PlanRole],
    registry: &'r Registry,
    role: &Name,
    stream: &Name,
) -> Option<&'r Reading> {
    let type_id = &roles.iter().find(|planned| planned.role == *role)?.type_id;
    let kind = registry.type_by_id(type_id)?;
    match kind.readings.iter().find(|reading| reading.name == *stream) {
        Some(reading) => Some(reading),
        None => {
            let records = kind
                .streams
                .iter()
                .find(|declared| declared.name == *stream)?
                .records
                .as_ref()?;
            kind.readings
                .iter()
                .find(|reading| reading.name == *records)
        }
    }
}

/// Under which exchange a stream message came (`hbs_cli.md` 21.2).
enum Under {
    Idle,
    /// A request other than `sim.advance`: the message's instant is the host's now.
    Other,
    /// A `sim.advance { to_ns: to }`: the message's instant is the one it carries, from the
    /// host's now to `to` (21.9 item 4), and the messages handed over under it are counted (V5).
    Advance {
        streams: usize,
        to: Nanos,
    },
}

/// Why serving a stream message did not go on.
enum Halt {
    /// The port is lost (21.3 items 1 to 3, a credit refused, a message under `sim.advance`
    /// without an instant of the run clock within the advance): the reason, as the answer of the
    /// exchange, and the subscription whose credit the message used and did not get back (it
    /// was taken and not handed over, or its credit was refused).
    Lost(Why, Option<String>),
    /// The record, an attachment or the engine failed: the run stops, the subscription still
    /// owed its credit.
    Stop(Box<Failure>, Option<String>),
}

/// An exchange a received message left outstanding when it lost the port (`hbs_cli.md` 21.9
/// items 3 and 13): written, its answer not taken, and the credit that message owed. It goes to
/// the abort path when the run fails before it ends (S2-C decisions 51, C9 and F4).
struct Abandoned {
    exchange: Exchange,
    credit: Option<String>,
}

/// How an exchange of the engine ended.
enum Waited {
    Answer(Answer),
    Interrupted(Box<Effect>),
    /// A stream message lost the port before the answer, for `why`.
    Lost {
        why: Why,
        left: Abandoned,
    },
}

/// The engine driven against the link (`hbs_cli.md` 6.5, 21.2): every effect in order, one
/// exchange outstanding at a time, the stream messages that come meanwhile served as they come.
struct Drive<'s, 'a, 'b> {
    host: &'s mut Host<'a, 'b>,
    link: &'s mut Link,
    engine: &'s mut Engine,
    roles: &'s [PlanRole],
    registry: &'s Registry,
    /// The run clock (`RunTarget::clock`): the clock whose instants a message under
    /// `sim.advance` carries.
    clock: ClockName,
    now: Nanos,
    /// The exchange a received message left outstanding when it lost the port, until the engine
    /// finished: a failure meanwhile takes it to the abort path ([`Drive::stop`]).
    abandoned: Option<Abandoned>,
    wake: Option<(Nanos, std::time::Instant)>,
    record_failure: Option<Failure>,
    unconfirmed: Vec<Name>,
    interrupted: Option<Effect>,
    /// The code command processes the engine launches (FR judgment D-8).
    commands: &'s mut Commands,
    /// The process of the tests of a Python or CSV file (ADR 0076).
    programs: &'s mut crate::packs::program::host::Host,
    /// The inputs that end an invocation or a test whose command effect could not be carried out, for
    /// the engine at the next point it takes one.
    command_inputs: VecDeque<Input>,
    /// Real speed (FX-START, FR-GAP-14): the engine's waits are paced against the wall clock.
    pace: Option<crate::pace::Pacer>,
}

enum Driven {
    Input(Input),
    Effect(Box<Effect>),
    /// A control signal withdrew a wait before its advance was sent (FX-START, FX-PAUSE: at the
    /// wait's start, [`Drive::at_wait_start`]): its effects were performed, and the engine goes
    /// on from them (a pause holds it, a stop cleans up).
    Effects(Vec<Effect>),
}

/// The error stream the link writes the simulator's connection to while the engine runs: its
/// stderr as received, its `log` lines and the link's notes of them go to the host's error
/// stream as before and, when the run's start asked for its monitor, to the monitor's console
/// (FX-SIMMON): the lines a bench driver's connection gives a bench monitor. The host's own
/// lines do not pass here. The bridge makes whole lines of the pieces written (tests in
/// `monitor_lines` below).
struct Lines<'w, 'b> {
    err: &'w mut (dyn Write + 'b),
    bridge: Option<&'w crate::run_bridge::RunBridge>,
    now: Nanos,
    clock: ClockName,
}
impl Write for Lines<'_, '_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let written = self.err.write(bytes)?;
        if let Some(bridge) = self.bridge {
            bridge.monitored_lines(&bytes[..written], self.now, self.clock);
        }
        Ok(written)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.err.flush()
    }
}

impl Drive<'_, '_, '_> {
    /// Feeds the engine until it finishes.
    fn run(&mut self, opened: Vec<OpenedRole>) -> Result<(RunEnd, Option<Failure>), Stop> {
        let input = Input::Started {
            now: self.now,
            opened,
        };
        let effects = self
            .engine
            .handle(input)
            .map_err(|error| self.stop(Failure::engine(error)))?;
        let mut terminal = self.next_effect(effects)?;
        loop {
            let driven = match terminal {
                Effect::Finished(end) => {
                    if self.abandoned.is_some()
                        && let Some(failure) = self.record_failure.take()
                    {
                        return Err(self.stop(failure));
                    }
                    for role in &self.unconfirmed {
                        if let Some((_, device)) =
                            self.link.opened().iter().find(|(name, _)| name == role)
                        {
                            say(
                                self.host.err,
                                &text::safe_unconfirmed(role.as_str(), &device.channel),
                            );
                        }
                    }
                    return Ok((end, self.record_failure.take()));
                }
                other => self.exchange(other)?,
            };
            terminal = match driven {
                Driven::Effect(effect) => *effect,
                Driven::Effects(effects) => self.next_effect(effects)?,
                Driven::Input(input) => {
                    let effects = self
                        .engine
                        .handle(input)
                        .map_err(|error| self.stop(Failure::engine(error)))?;
                    self.next_effect(effects)?
                }
            };
        }
    }

    /// What the code command host gave (FR judgment D-8): its lines on the error stream, each
    /// as the session says the rest of its console (a line it cannot write is not reported), and
    /// its input to the engine.
    fn woken(&mut self, woke: Woke) -> Result<Vec<Effect>, Stop> {
        for line in &woke.said {
            say(self.host.err, line);
        }
        match woke.input {
            Some(input) => self
                .engine
                .handle(input)
                .map_err(|e| self.stop(Failure::engine(e))),
            None => Ok(Vec::new()),
        }
    }

    /// The next exchange the engine gives. Between exchanges the engine may wait for no device:
    /// a debugger suspended the run, a code command's process runs (FR judgment D-8), or the
    /// client's person answers a person line (FX-ASK2). The virtual clock then stays at the last
    /// observed instant while the pipes are served: the control pipe, the simulator's stream
    /// messages and its end, and the process, which the real-time limit of its invocation bounds
    /// (`packs::command::host::PROCESS_LIMIT`).
    fn next_effect(&mut self, mut effects: Vec<Effect>) -> Result<Effect, Stop> {
        enum Idle {
            Control(crate::run_bridge::Signal),
            Device(Result<Message, Why>),
            Command(Box<crate::packs::command::host::Wake>),
            Program(Box<crate::packs::program::host::Wake>),
            Expired,
        }
        let mut ended = None;
        loop {
            if let Some(effect) = self.perform(effects).map_err(|f| self.stop(f))? {
                return Ok(effect);
            }
            if let Some(input) = self.command_inputs.pop_front() {
                effects = self
                    .engine
                    .handle(input)
                    .map_err(|e| self.stop(Failure::engine(e)))?;
                continue;
            }
            let bridge = self.host.bridge.clone();
            let paused = crate::run_bridge::debugger_holds(self.engine) && bridge.is_some();
            // A person line the client's person answers (FX-ASK2): the engine waits for no
            // device, and the virtual clock stands while the person answers.
            let asking = bridge.as_ref().is_some_and(|bridge| bridge.asking());
            let testing = self.programs.due();
            if !paused && !asking && !self.commands.active() && testing.is_none() {
                return Err(self.stop(Failure::engine(EngineError::UnexpectedInput {
                    detail: "no exchange or debug pause after input".into(),
                })));
            }
            let end = ended.get_or_insert_with(|| self.link.termination());
            let due = self.commands.due().or(testing);
            // Past the limit no event is taken any more: the process is ended, however much it
            // still writes.
            let event = if due.is_some_and(|due| due <= std::time::Instant::now()) {
                Idle::Expired
            } else {
                let mut next = futures::future::poll_fn(|cx| {
                    if let Some(bridge) = &bridge
                        && let std::task::Poll::Ready(s) = bridge.poll_signal(cx)
                    {
                        return std::task::Poll::Ready(Idle::Control(s));
                    }
                    if let std::task::Poll::Ready(wake) = self.commands.poll(cx) {
                        return std::task::Poll::Ready(Idle::Command(Box::new(wake)));
                    }
                    if let std::task::Poll::Ready(wake) = self.programs.poll(cx) {
                        return std::task::Poll::Ready(Idle::Program(Box::new(wake)));
                    }
                    let mut lines = Lines {
                        err: &mut *self.host.err,
                        bridge: self.host.bridge.as_deref(),
                        now: self.now,
                        clock: self.clock,
                    };
                    self.link.poll_idle(&mut lines, end, cx).map(Idle::Device)
                });
                match due {
                    None => futures::executor::block_on(next),
                    Some(due) => hbs_rpc::wait_until(
                        &mut next,
                        due.saturating_duration_since(std::time::Instant::now()),
                    )
                    .unwrap_or(Idle::Expired),
                }
            };
            effects = match event {
                Idle::Command(wake) => {
                    let roles = self.roles;
                    let woke = self.commands.wake(*wake, self.now, self.registry, |role| {
                        roles
                            .iter()
                            .find(|planned| planned.role == *role)
                            .map(|planned| &planned.type_id)
                    });
                    self.woken(woke)?
                }
                Idle::Program(wake) => {
                    let woke = self.programs.wake(*wake, self.now);
                    self.woken(woke)?
                }
                Idle::Expired => {
                    let woke = match self.commands.expire(self.now) {
                        Some(woke) => Some(woke),
                        None => self.programs.expire(self.now),
                    };
                    match woke {
                        Some(woke) => self.woken(woke)?,
                        None => Vec::new(),
                    }
                }
                Idle::Control(signal) => signal
                    .apply(self.now, self.engine, bridge.as_deref())
                    .map_err(|e| self.stop(Failure::engine(e)))?,
                Idle::Device(result) => {
                    let why = match result {
                        Ok(message) => match self.stream(&message, &mut Under::Idle) {
                            Ok(()) => {
                                if let Some(effect) = self.interrupted.take() {
                                    return Ok(effect);
                                }
                                effects = Vec::new();
                                continue;
                            }
                            Err(Halt::Stop(failure, sub)) => {
                                return Err(Stop(Box::new(Stopped {
                                    failure: *failure,
                                    credit: sub,
                                    pending: None,
                                })));
                            }
                            Err(Halt::Lost(why, credit)) => {
                                if let Some(sub) = credit
                                    && let Err(failed) = self.link.credit(&sub)
                                {
                                    say(
                                        self.host.err,
                                        &text::port_lost(&failed.reason_in(
                                            self.host.limits.sim_reply,
                                            crate::presentation::language(),
                                        )),
                                    );
                                }
                                why
                            }
                        },
                        Err(why) => why,
                    };
                    let input = self.host.lost(&why, self.now, Outstanding::None);
                    self.engine
                        .handle(input)
                        .map_err(|e| self.stop(Failure::engine(e)))?
                }
            };
        }
    }

    /// The stop of a failure between two exchanges (`hbs_cli.md` 6.1, 21.3 "중단 길"). After a
    /// received message lost the port, the exchange it left outstanding and the credit it owed
    /// go with it: the abort path gives that credit back and awaits that answer before any
    /// `device.safe`, so the connection never holds two requests and the safing of the stored
    /// plan still goes out though the record failed (S2-C decisions 51, C9 (b) and F4).
    fn stop(&mut self, failure: Failure) -> Stop {
        let failure = self.record_failure.take().unwrap_or(failure);
        let (credit, pending) = match self.abandoned.take() {
            Some(Abandoned { exchange, credit }) => (credit, Some(exchange)),
            None => (None, None),
        };
        Stop(Box::new(Stopped {
            failure,
            credit,
            pending,
        }))
    }

    /// The input after a received message lost the port for `why` with the exchange `left`
    /// outstanding: kept for the abort path ([`Drive::stop`]); the engine finishes, and the
    /// session sends nothing more unless the run fails first (6.6 item 2).
    fn lost(&mut self, why: &Why, left: Abandoned, outstanding: Outstanding) -> Input {
        self.abandoned = Some(left);
        self.host.lost(why, self.now, outstanding)
    }

    /// Calls take no time on the virtual clock: the interval of an answer is [now, now].
    fn at(&self) -> TimeSpan {
        TimeSpan {
            start: self.now,
            end: self.now,
        }
    }

    /// The record lines and the attachment lines of `effects`, appended in order, and the
    /// terminal effect among them.
    ///
    /// A person line the engine asks the client's person (FX-ASK2) ends here when the engine no
    /// longer asks: it gave another exchange (one at a time: an engine that asks gives none),
    /// holds the run for the debugger, or finished. The bridge then tells the client
    /// (`run.person_ended`); the answer the engine took ended it already.
    fn perform(&mut self, effects: Vec<Effect>) -> Result<Option<Effect>, Failure> {
        let terminal = self.perform_effects(effects)?;
        if let Some(bridge) = &self.host.bridge
            && (terminal.is_some()
                || crate::run_bridge::debugger_holds(self.engine)
                || self.engine.is_finished())
        {
            bridge.person_closed();
        }
        Ok(terminal)
    }

    fn perform_effects(&mut self, effects: Vec<Effect>) -> Result<Option<Effect>, Failure> {
        let mut terminal = None;
        let was_failed = self.record_failure.is_some();
        for effect in effects {
            match effect {
                Effect::Record(body) => {
                    if self.record_failure.is_some() {
                        continue;
                    }
                    self.host.power.recorded(&body).map_err(|error| Failure {
                        said: crate::engine_control::error_message_in(
                            crate::presentation::language(),
                            &error,
                        ),
                        error,
                    })?;
                    match self.host.append(&body) {
                        Err(error) => self.record_failure = Some(self.host.record_failure(error)),
                        // The run's monitor projects what the record accepted (FX-SIMMON).
                        Ok(()) => {
                            if let Some(bridge) = &self.host.bridge {
                                bridge.monitored(&body, self.now, self.clock);
                            }
                        }
                    }
                }
                Effect::Capture { handle, body } => {
                    if self.record_failure.is_none()
                        && let Err(failure) = self.host.capture(&handle, &body)
                    {
                        self.record_failure = Some(failure);
                    }
                }
                Effect::Safety(hbs_engine::SafetyEffect::CancelSimulator { serial }) => {
                    if let Err(why) = self.link.cancel(serial) {
                        say(
                            self.host.err,
                            &text::port_lost(&why.reason_in(
                                self.host.limits.sim_reply,
                                crate::presentation::language(),
                            )),
                        );
                    }
                }
                Effect::Safety(hbs_engine::SafetyEffect::WakeAt { at }) => {
                    let delay = std::time::Duration::from_nanos(at.0.saturating_sub(self.now.0));
                    let due = std::time::Instant::now()
                        .checked_add(delay)
                        .ok_or_else(|| {
                            Failure::engine(EngineError::UnexpectedInput {
                                detail: "host wake deadline overflows".to_owned(),
                            })
                        })?;
                    if self.wake.as_ref().is_none_or(|(_, before)| due < *before) {
                        self.wake = Some((at, due));
                    }
                }
                // A code command's launch, an answer to its process's callback or its cancel
                // (FR judgment D-8): carried out at once; one that cannot be gives the engine
                // the end of that invocation at the next point it takes an input.
                Effect::Command(command) => {
                    if let Some(input) = self.commands.effect(*command, self.now) {
                        self.command_inputs.push_back(input);
                    }
                }
                Effect::Program(program) => {
                    if let Some(input) = self.programs.effect(program, self.now) {
                        self.command_inputs.push_back(input);
                    }
                }
                other => terminal = Some(other),
            }
        }
        if !was_failed && self.record_failure.is_some() && !self.engine.is_finished() {
            self.host.power.changed(false).map_err(|error| Failure {
                said: crate::engine_control::error_message_in(
                    crate::presentation::language(),
                    &error,
                ),
                error,
            })?;
            self.unconfirmed = self
                .link
                .opened()
                .iter()
                .map(|(role, _)| role.clone())
                .collect();
            let detail = Detail {
                kind: "record_failed".to_owned(),
                text: self
                    .record_failure
                    .as_ref()
                    .map(|failure| failure.said.clone()),
            };
            let mut effects = self
                .engine
                .handle(Input::Safety(Box::new(
                    hbs_engine::SafetyInput::RecordFailed {
                        now: self.now,
                        detail: detail.clone(),
                    },
                )))
                .map_err(Failure::engine)?;
            if matches!(terminal, Some(Effect::Call { .. })) {
                effects.retain(|effect| {
                    !matches!(
                        effect,
                        Effect::Safety(hbs_engine::SafetyEffect::CancelSimulator { .. })
                    )
                });
            }
            if let Some(safety) = self.perform(effects)? {
                return Ok(Some(safety));
            }
            // The engine already issued the terminal effect, but the host has not sent it.
            // Resolve that exact pending operation as not sent; never energize after failure.
            let input = match terminal {
                Some(Effect::Call { call, .. }) => Input::Reply {
                    serial: Link::discard(call).serial,
                    reply: hbs_engine::CallReply::NotSent { detail },
                    at: self.at(),
                },
                Some(Effect::Subscribe { stream, .. }) => Input::Subscribed {
                    stream,
                    outcome: ExchangeOutcome::NotSent { detail },
                    at: self.at(),
                },
                Some(Effect::Mark { stream }) => Input::Marked {
                    stream,
                    outcome: ExchangeOutcome::NotSent { detail },
                    mark_seq: None,
                    at: self.at(),
                },
                other => {
                    return Ok(other);
                }
            };
            let effects = self.engine.handle(input).map_err(Failure::engine)?;
            return self.perform(effects);
        }
        if let Some(bridge) = &self.host.bridge {
            bridge.observed(self.engine).map_err(Failure::engine)?;
        }
        Ok(terminal)
    }

    /// The exchange of a terminal effect and the input that answers it.
    fn exchange(&mut self, effect: Effect) -> Result<Driven, Stop> {
        self.wake = None;
        let written = Outstanding::Written(UnknownCause::ReplyLost);
        Ok(Driven::Input(match effect {
            // SE5: no more sessions than the connection has places for their events.
            Effect::Call { call, .. }
                if matches!(call.parts().kind, CallKind::SessionStart(_))
                    && self.link.sessions.full() =>
            {
                Input::Reply {
                    serial: Link::discard(call).serial,
                    reply: CallReply::NotSent {
                        detail: Detail {
                            kind: SESSION_BUDGET_WORD.to_owned(),
                            text: None,
                        },
                    },
                    at: self.at(),
                }
            }
            Effect::Call { call, deadline_ms } => {
                let (parts, started) = self.link.invoke(call, deadline_ms);
                let registry = self.registry;
                let declared = match parts.kind {
                    CallKind::Reading => called(self.roles, registry, &parts.role, &parts.member),
                    _ => None,
                };
                if parts.kind.session().is_some() {
                    return self.session_call(&parts, started);
                }
                match self.wait(started, &mut Under::Other)? {
                    Waited::Interrupted(effect) => return Ok(Driven::Effect(effect)),
                    Waited::Answer(answer) => {
                        let at = self.at();
                        self.host
                            .answered(answer, self.now, |_, message| Input::Reply {
                                serial: parts.serial,
                                reply: reply::invoked(
                                    &message,
                                    parts.kind,
                                    declared.as_ref(),
                                    registry.units(),
                                ),
                                at,
                            })
                    }
                    Waited::Lost { why, left } => self.lost(&why, left, written),
                }
            }
            Effect::StoreSafePlan {
                role,
                revision,
                entries,
            } => {
                let started = self.link.safe_plan(&role, revision, &entries);
                match self.wait(started, &mut Under::Other)? {
                    Waited::Interrupted(effect) => return Ok(Driven::Effect(effect)),
                    Waited::Answer(answer) => {
                        let link = &mut *self.link;
                        self.host.answered(answer, self.now, |_, message| {
                            let outcome = reply::stored(&message, revision);
                            link.plan_answered(&role, revision, &outcome);
                            Input::SafePlanResult {
                                outcome,
                                role,
                                revision,
                            }
                        })
                    }
                    Waited::Lost { why, left } => self.lost(&why, left, written),
                }
            }
            Effect::Safe { role } => {
                let (device, started) = self.link.safe(&role);
                match self.wait(started, &mut Under::Other)? {
                    Waited::Interrupted(effect) => return Ok(Driven::Effect(effect)),
                    Waited::Answer(answer) => {
                        let plans = self.link.plans(&role);
                        if self.record_failure.is_some()
                            && let Answer::Reply(message) = &answer
                            && self.host.safed(&role, &device, message, &plans)
                        {
                            self.unconfirmed.retain(|unknown| *unknown != role);
                        }
                        let at = self.at();
                        self.host.answered(answer, self.now, |_, message| {
                            let opened = [(device.endpoint.as_str(), device.channel.as_str())];
                            let (outcome, channels, sessions) =
                                reply::safe_planned(&message, &opened, &plans);
                            Input::SafeResult {
                                role,
                                outcome,
                                channels,
                                sessions,
                                at,
                            }
                        })
                    }
                    Waited::Lost { why, left } => self.lost(&why, left, written),
                }
            }
            // Real speed (FX-START): the same exchange once the wall clock went as far.
            Effect::WaitUntil { at: to } if self.pace.is_some() && to > self.now => {
                return self.paced(to);
            }
            Effect::WaitUntil { at: to } => return self.advance(to),
            Effect::Subscribe {
                stream,
                role,
                reading,
            } => {
                let at = self.at();
                if self.link.streams.full() {
                    // B8: refused before it is sent; nothing is written.
                    Input::Subscribed {
                        stream,
                        outcome: ExchangeOutcome::NotSent {
                            detail: Detail {
                                kind: STREAM_BUDGET_WORD.to_owned(),
                                text: None,
                            },
                        },
                        at,
                    }
                } else {
                    let items = items_reading(self.roles, self.registry, &role, &reading)
                        .map(crate::link_schema::reading);
                    let started = self.link.subscribe(&role, &reading);
                    match self.wait(started, &mut Under::Other)? {
                        Waited::Interrupted(effect) => return Ok(Driven::Effect(effect)),
                        Waited::Answer(answer) => {
                            let streams = &mut self.link.streams;
                            self.host.answered(answer, self.now, |_, message| {
                                let (outcome, subscription) =
                                    reply::subscribed(&message, |id| streams.knows(id));
                                if let Some(subscription) = subscription {
                                    streams.add(subscription, stream, items);
                                }
                                Input::Subscribed {
                                    stream,
                                    outcome,
                                    at,
                                }
                            })
                        }
                        Waited::Lost { why, left } => self.lost(&why, left, written),
                    }
                }
            }
            Effect::Mark { stream } => {
                let Some(subscription) = self.link.streams.of(stream).map(str::to_owned) else {
                    unreachable!(
                        "the engine marks only a stream whose subscription was done (hbs_engine.md 16.4 E2)"
                    )
                };
                let started = self.link.mark(&subscription);
                match self.wait(started, &mut Under::Other)? {
                    Waited::Interrupted(effect) => return Ok(Driven::Effect(effect)),
                    Waited::Answer(answer) => {
                        let at = self.at();
                        self.host.answered(answer, self.now, |_, message| {
                            let (outcome, mark_seq) = reply::marked(&message);
                            Input::Marked {
                                stream,
                                outcome,
                                mark_seq,
                                at,
                            }
                        })
                    }
                    Waited::Lost { why, left } => self.lost(&why, left, written),
                }
            }
            // A person line of a run of the engine mode (FX-ASK2): the client's person is asked
            // (`run.person_asked`), and the engine waits for no device until the answer comes as
            // a signal ([`Drive::next_effect`]). Virtual time does not run meanwhile; the client
            // measures the limit in real time and answers `timeout` when it is reached.
            Effect::Person(request)
                if let Some(bridge) = self.host.bridge.as_ref().filter(|b| b.person_channel()) =>
            {
                bridge.ask(&request, self.now, self.clock);
                return Ok(Driven::Effects(Vec::new()));
            }
            // A person line (FX-ASK1, `hbs_cli.md` 7.9): the command line has no channel to a
            // person, so the answer is `none` at once, at the engine's now. No virtual time runs.
            Effect::Person(_) => Input::Person {
                now: self.now,
                answer: hbs_record::OperatorAnswer::NoOperator,
            },
            other => unreachable!("an effect this host does not know: {other:?}"),
        }))
    }

    /// A session's call, sent as `parts` says: its answer.
    fn session_call(
        &mut self,
        parts: &CallParts,
        started: Result<Exchange, Answer>,
    ) -> Result<Driven, Stop> {
        let registry = self.registry;
        let declared = self
            .roles
            .iter()
            .find(|role| role.role == parts.role)
            .and_then(|role| registry.type_by_id(&role.type_id))
            .and_then(|kind| crate::link_schema::session(kind, &parts.member));
        Ok(match self.wait(started, &mut Under::Other)? {
            Waited::Interrupted(effect) => Driven::Effect(effect),
            Waited::Answer(answer) => {
                let at = self.at();
                let link = &mut *self.link;
                Driven::Input(self.host.answered(answer, self.now, |_, message| {
                    let reply =
                        reply::session(&message, parts.kind, declared.as_ref(), registry.units());
                    link.session_answered(parts.kind, &reply);
                    Input::Reply {
                        serial: parts.serial,
                        reply,
                        at,
                    }
                }))
            }
            Waited::Lost { why, left } => {
                let written = Outstanding::Written(UnknownCause::ReplyLost);
                Driven::Input(self.lost(&why, left, written))
            }
        })
    }

    /// The answer of the outstanding exchange `started`, the stream messages that come before
    /// it served ([`Drive::stream`]). A message that loses the port ends the wait: the request
    /// stays outstanding, kept with the credit the message owed ([`Abandoned`]), and nothing
    /// more is sent unless the run fails before the engine finishes (`hbs_cli.md` 6.6 2, 21.9
    /// item 13). A failure stops the run with the exchange still outstanding (21.3 "중단 길").
    ///
    /// The control signals that come meanwhile are applied as they come, but not while the
    /// `sim.advance` of a wait is outstanding (`under` is [`Under::Advance`], FX-PAUSE): a pause,
    /// a stop or a safing then would withdraw the engine's wait whose answer is still to come,
    /// and that answer would reach the engine as the time reached of a wait it no longer has.
    /// Such signals stay in the bridge until the answer went to the engine; the next wait's
    /// start takes them ([`Drive::advance`]), or the next exchange, or the time between
    /// exchanges ([`Drive::next_effect`]). A run that ends first never takes them.
    fn wait(
        &mut self,
        started: Result<Exchange, Answer>,
        under: &mut Under,
    ) -> Result<Waited, Stop> {
        let mut exchange = match started {
            Ok(exchange) => exchange,
            Err(answer) => return Ok(Waited::Answer(answer)),
        };
        (self.host.pace)(self.link);
        let signals = !matches!(under, Under::Advance { .. });
        loop {
            let bridge = self.host.bridge.clone().filter(|_| signals);
            let next = if bridge.is_some() || self.wake.is_some() {
                let wait = self.wake.map_or(self.host.limits.sim_reply, |(_, due)| {
                    due.saturating_duration_since(std::time::Instant::now())
                });
                let mut signal = futures::future::poll_fn(|cx| {
                    bridge
                        .as_ref()
                        .map_or(std::task::Poll::Pending, |bridge| bridge.poll_signal(cx))
                });
                let mut lines = Lines {
                    err: &mut *self.host.err,
                    bridge: self.host.bridge.as_deref(),
                    now: self.now,
                    clock: self.clock,
                };
                let interrupted =
                    match self
                        .link
                        .next_or(&mut exchange, &mut lines, &mut signal, wait)
                    {
                        Ok(Some(next)) => Some(next),
                        Err(signal) => {
                            let effects = signal
                                .apply(self.now, self.engine, self.host.bridge.as_deref())
                                .map_err(|error| self.stop(Failure::engine(error)))?;
                            if let Some(effect) = self
                                .perform(effects)
                                .map_err(|failure| self.stop(failure))?
                            {
                                return Ok(Waited::Interrupted(Box::new(effect)));
                            }
                            None
                        }
                        Ok(None) => {
                            if let Some((at, due)) = self.wake
                                && due <= std::time::Instant::now()
                            {
                                self.wake = None;
                                self.now = self.now.max(at);
                                let effects = self
                                    .engine
                                    .handle(Input::Safety(Box::new(
                                        hbs_engine::SafetyInput::Wake { now: self.now },
                                    )))
                                    .map_err(|error| self.stop(Failure::engine(error)))?;
                                if let Some(effect) = self
                                    .perform(effects)
                                    .map_err(|failure| self.stop(failure))?
                                {
                                    return Ok(Waited::Interrupted(Box::new(effect)));
                                }
                            }
                            None
                        }
                    };
                let Some(next) = interrupted else {
                    continue;
                };
                next
            } else {
                let mut lines = Lines {
                    err: &mut *self.host.err,
                    bridge: self.host.bridge.as_deref(),
                    now: self.now,
                    clock: self.clock,
                };
                self.link.next(&mut exchange, &mut lines)
            };
            match next {
                Next::Answer(answer) => {
                    // Reading diagnostics can deliver a console/control fact while Link is
                    // taking this reply. Apply that fact before the reply advances the plan
                    // (not after an advance: its signals wait for the next wait's start).
                    if let Some(bridge) = bridge {
                        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
                        for _ in 0..=crate::run_bridge::SIGNALS_MAX {
                            let std::task::Poll::Ready(signal) = bridge.poll_signal(&mut cx) else {
                                break;
                            };
                            let effects = signal
                                .apply(self.now, self.engine, self.host.bridge.as_deref())
                                .map_err(|error| self.stop(Failure::engine(error)))?;
                            if let Some(effect) = self
                                .perform(effects)
                                .map_err(|failure| self.stop(failure))?
                            {
                                return Ok(Waited::Interrupted(Box::new(effect)));
                            }
                        }
                    }
                    return Ok(Waited::Answer(answer));
                }
                Next::Stream(message) => match self.stream(&message, under) {
                    Ok(()) => {
                        if let Some(effect) = self.interrupted.take() {
                            return Ok(Waited::Interrupted(Box::new(effect)));
                        }
                    }
                    Err(Halt::Lost(why, credit)) => {
                        return Ok(Waited::Lost {
                            why,
                            left: Abandoned { exchange, credit },
                        });
                    }
                    Err(Halt::Stop(failure, subscription)) => {
                        return Err(Stop(Box::new(Stopped {
                            failure: *failure,
                            credit: subscription,
                            pending: Some(exchange),
                        })));
                    }
                },
            }
        }
    }

    /// The engine's wait until `to`: `sim.advance { to }` (`hbs_cli.md` 21.2), its stream
    /// messages handed to the engine at their instants, its answer the time reached.
    ///
    /// Before the advance is sent, the control signals already in the bridge are applied at the
    /// wait's start ([`Drive::at_wait_start`], FX-PAUSE), without waiting for more: those that
    /// came while the advance of the wait before was outstanding ([`Drive::wait`] leaves them
    /// there until its answer went to the engine), so they take effect at the end of that wait,
    /// where the simulator and the engine both are. A signal that ends this wait ends it before
    /// anything is sent.
    fn advance(&mut self, to: Nanos) -> Result<Driven, Stop> {
        if let Some(bridge) = self.host.bridge.clone() {
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            for _ in 0..=crate::run_bridge::SIGNALS_MAX {
                let std::task::Poll::Ready(signal) = bridge.poll_signal(&mut cx) else {
                    break;
                };
                if let Some(driven) = self.at_wait_start(signal, to)? {
                    return Ok(driven);
                }
            }
        }
        let from = self.now;
        let subscribed = !self.link.streams.is_empty() || !self.link.sessions.is_empty();
        let started = self.link.advance(to.0);
        let mut under = Under::Advance { streams: 0, to };
        let input = match self.wait(started, &mut under)? {
            Waited::Interrupted(effect) => return Ok(Driven::Effect(effect)),
            Waited::Answer(answer) => {
                let Under::Advance { streams, .. } = under else {
                    unreachable!("the wait only updates the advance stream count")
                };
                let advance = Advance {
                    from,
                    to,
                    now: self.now,
                    subscribed,
                    streams,
                };
                let now = self.now;
                let input = self.host.answered(answer, now, |host, message| {
                    match reply::advanced(&message, &advance) {
                        Ok(reached) => Input::TimeReached { now: reached },
                        // The simulator's clock cannot be trusted: it is lost, and no request of
                        // its is outstanding (`hbs_cli.md` 11.2, 11.3).
                        Err(why) => host.lost(&why, now, Outstanding::None),
                    }
                });
                if let Input::TimeReached { now } = input {
                    self.now = now;
                }
                input
            }
            // A wait has no line of its own (`hbs_engine.md` 5.8).
            Waited::Lost { why, left } => self.lost(&why, left, Outstanding::None),
        };
        Ok(Driven::Input(input))
    }

    /// The engine's wait until `to` at real speed (FX-START, FR-GAP-14; SIM-4: watching a
    /// simulation at the speed of the wall clock is a UI state). Until the wall clock went the
    /// wait's length from now ([`crate::pace::Pacer::length`]) the host serves the control
    /// signals, applied at the wait's start (the engine's and the simulator's instant: a
    /// person's pause holds the run there, a stop stops it there), and what the simulator
    /// writes; then it sends the wait's one `sim.advance { to }`, as at virtual speed
    /// ([`Drive::advance`]). So the simulator, the engine and the record get the same exchanges
    /// as at virtual speed, and no virtual instant is reached before the wall clock went as far.
    /// A wait a stream message ended before `to` leaves the run behind, which the next waits
    /// make up ([`crate::pace::Pacer::reached`]).
    fn paced(&mut self, to: Nanos) -> Result<Driven, Stop> {
        let Some(pace) = &mut self.pace else {
            unreachable!("a paced wait has its pacer")
        };
        let length = pace.length(self.now, to);
        let Some(due) = crate::pace::due(std::time::Instant::now(), length) else {
            return Err(self.stop(Failure::engine(EngineError::UnexpectedInput {
                detail: "host pace deadline overflows".to_owned(),
            })));
        };
        let mut end = self.link.termination();
        if let Some(driven) = self.pace_until(due, to, &mut end)? {
            return Ok(driven);
        }
        let driven = self.advance(to)?;
        if let (Driven::Input(Input::TimeReached { now }), Some(pace)) = (&driven, &mut self.pace) {
            pace.reached(to, *now);
        }
        Ok(driven)
    }

    /// A control signal applied at the start of the engine's wait until `to`, before its
    /// `sim.advance` is sent ([`Drive::advance`], [`Drive::pace_until`]): at the host's now, the
    /// engine's and the simulator's instant (a person's pause holds the run there, a stop stops
    /// it there). `Some` ends the wait: the signal gave the next exchange, or withdrew the wait
    /// ([`Engine::waiting_until`] is no longer `to`) and the engine goes on from its effects.
    /// `None`: the wait still stands.
    fn at_wait_start(
        &mut self,
        signal: crate::run_bridge::Signal,
        to: Nanos,
    ) -> Result<Option<Driven>, Stop> {
        let effects = signal
            .apply(self.now, self.engine, self.host.bridge.as_deref())
            .map_err(|error| self.stop(Failure::engine(error)))?;
        if let Some(effect) = self.perform(effects).map_err(|f| self.stop(f))? {
            return Ok(Some(Driven::Effect(Box::new(effect))));
        }
        Ok((self.engine.waiting_until() != Some(to)).then(|| Driven::Effects(Vec::new())))
    }

    /// Until `due`, the wall instant a paced wait until `to` is sent: the control signals
    /// (applied at the host's now, the wait's start, [`Drive::at_wait_start`]) and what the
    /// simulator writes. `Some` ends the wait: a signal withdrew it or gave the next exchange, a
    /// stream message's record failed, or the simulator was lost. `None`: the wait is due.
    fn pace_until(
        &mut self,
        due: std::time::Instant,
        to: Nanos,
        end: &mut hbs_rpc::TerminationSignal,
    ) -> Result<Option<Driven>, Stop> {
        enum Paced {
            Control(crate::run_bridge::Signal),
            Device(Result<Message, Why>),
            Due,
        }
        loop {
            let bridge = self.host.bridge.clone();
            let left = due.saturating_duration_since(std::time::Instant::now());
            let event = {
                let mut next = futures::future::poll_fn(|cx| {
                    if let Some(bridge) = &bridge
                        && let std::task::Poll::Ready(signal) = bridge.poll_signal(cx)
                    {
                        return std::task::Poll::Ready(Paced::Control(signal));
                    }
                    let mut lines = Lines {
                        err: &mut *self.host.err,
                        bridge: self.host.bridge.as_deref(),
                        now: self.now,
                        clock: self.clock,
                    };
                    self.link.poll_idle(&mut lines, end, cx).map(Paced::Device)
                });
                hbs_rpc::wait_until(&mut next, left).unwrap_or(Paced::Due)
            };
            match event {
                Paced::Due => return Ok(None),
                Paced::Control(signal) => {
                    if let Some(driven) = self.at_wait_start(signal, to)? {
                        return Ok(Some(driven));
                    }
                }
                Paced::Device(Ok(message)) => match self.stream(&message, &mut Under::Idle) {
                    Ok(()) => {
                        if let Some(effect) = self.interrupted.take() {
                            return Ok(Some(Driven::Effect(Box::new(effect))));
                        }
                    }
                    Err(Halt::Stop(failure, sub)) => {
                        return Err(Stop(Box::new(Stopped {
                            failure: *failure,
                            credit: sub,
                            pending: None,
                        })));
                    }
                    Err(Halt::Lost(why, credit)) => {
                        if let Some(sub) = credit
                            && let Err(failed) = self.link.credit(&sub)
                        {
                            say(
                                self.host.err,
                                &text::port_lost(&failed.reason_in(
                                    self.host.limits.sim_reply,
                                    crate::presentation::language(),
                                )),
                            );
                        }
                        let input = self.host.lost(&why, self.now, Outstanding::None);
                        return Ok(Some(Driven::Input(input)));
                    }
                },
                Paced::Device(Err(why)) => {
                    let input = self.host.lost(&why, self.now, Outstanding::None);
                    return Ok(Some(Driven::Input(input)));
                }
            }
        }
    }

    /// A `device.event` received while an exchange is outstanding (`hbs_cli.md` 21.3): read
    /// (items 1 to 5), handed to the engine at the instant it carries (21.2: under `sim.advance`
    /// the one it carries, which is the host's now after it; under another exchange now), the
    /// lines and captures the engine gives appended, and then its credit given back (item 7).
    /// Under `sim.advance { to_ns }`, a message that carries no instant of the run clock, or one
    /// before the host's now or after `to_ns`, breaks V1 to V3: the port is lost, the message
    /// handed to no engine and its credit owed (S2-C decisions 40 item 4 and 51 C8, `hbs_cli.md`
    /// 21.9 item 4).
    fn stream(&mut self, message: &Message, under: &mut Under) -> Result<(), Halt> {
        if received(message) == Received::SessionEvent {
            return self.session_event(message, under);
        }
        let (subscription, stream, batch, instant, raw) =
            match self
                .link
                .streams
                .take(message, self.registry.units(), self.clock)
            {
                Taken::Message {
                    subscription,
                    stream,
                    batch,
                    instant,
                    raw,
                } => (subscription, stream, batch, instant, raw),
                Taken::Lost(why) => return Err(Halt::Lost(why, None)),
            };
        let at = match under {
            Under::Other | Under::Idle => self.now,
            Under::Advance { to, .. } => match instant {
                Some(instant) if instant >= self.now && instant <= *to => instant,
                Some(_) | None => {
                    return Err(Halt::Lost(Why::NotUnderstood(raw), Some(subscription)));
                }
            },
        };
        let effects = match self.engine.handle(Input::Stream { stream, batch, at }) {
            Ok(effects) => effects,
            Err(error) => {
                return Err(Halt::Stop(
                    Box::new(Failure::engine(error)),
                    Some(subscription),
                ));
            }
        };
        if matches!(under, Under::Advance { .. }) {
            self.now = at;
        }
        match self.perform(effects) {
            Ok(None) => {}
            Ok(Some(other)) if self.record_failure.is_some() || matches!(under, Under::Idle) => {
                self.interrupted = Some(other)
            }
            Ok(Some(other)) => {
                unreachable!("a stream message gives records and captures only: {other:?}")
            }
            Err(failure) => return Err(Halt::Stop(Box::new(failure), Some(subscription))),
        }
        if let Under::Advance { streams, .. } = under {
            *streams += 1;
            self.now = at;
        }
        match self.link.credit(&subscription) {
            Ok(()) => Ok(()),
            Err(why) => Err(Halt::Lost(why, Some(subscription))),
        }
    }

    /// Serves one `device.session_event` (SE3, SE4 of `hbs_link.md`; V7): the engine learns how the
    /// session ended, at the instant the event carries under a `sim.advance`. One that is no waiting
    /// session's, or carries no instant of the run clock within the advance, loses the port.
    fn session_event(&mut self, message: &Message, under: &mut Under) -> Result<(), Halt> {
        let (session, state, fault, instant, raw) =
            match self.link.sessions.take(message, self.clock) {
                SessionTaken::Event {
                    session,
                    state,
                    fault,
                    instant,
                    raw,
                } => (session, state, fault, instant, raw),
                SessionTaken::Lost(why) => return Err(Halt::Lost(why, None)),
            };
        let at = match under {
            Under::Other | Under::Idle => self.now,
            Under::Advance { to, .. } => match instant {
                Some(instant) if instant >= self.now && instant <= *to => instant,
                Some(_) | None => return Err(Halt::Lost(Why::NotUnderstood(raw), None)),
            },
        };
        let input = Input::SessionEvent {
            session,
            state,
            fault,
            at,
        };
        let halted = |failure| Halt::Stop(Box::new(failure), None);
        let effects = self
            .engine
            .handle(input)
            .map_err(|error| halted(Failure::engine(error)))?;
        if let Under::Advance { streams, .. } = under {
            *streams += 1;
            self.now = at;
        }
        match self.perform(effects) {
            Ok(None) => Ok(()),
            Ok(Some(other)) if self.record_failure.is_some() => {
                self.interrupted = Some(other);
                Ok(())
            }
            Ok(Some(other)) => unreachable!("a session's event gives records only: {other:?}"),
            Err(failure) => Err(halted(failure)),
        }
    }
}

#[cfg(test)]
mod tests {
    //! The end of a session whose simulator does not exit within `reap` (`hbs_cli.md` 6.6, 4):
    //! the fault `sim_not_exited` without a detail and its line of 8.5, and nothing recorded
    //! when the record takes no more lines. The peer is this executable's own (`crate::peer`):
    //! the replay peer always exits at the end of its input. The slips these catch: the fault
    //! not recorded, recorded with a detail or a time, recorded when the record is closed, and
    //! its line missing or in other words.

    use std::time::Duration;

    use hbs_record::{EventBody, FaultEvent, FaultKind};
    use hbs_run_store::{create_run, read_run};
    use hbs_schema::Source;

    use super::Host;
    use crate::limits::HostLimits;
    use crate::peer::{LINGER, launch, supervised};

    #[test]
    fn a_simulator_that_does_not_exit_is_sim_not_exited_and_is_left_running() {
        crate::presentation::korean_transcript();
        if supervised(
            "session::tests::a_simulator_that_does_not_exit_is_sim_not_exited_and_is_left_running",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let reap = Duration::from_millis(200);
        let limits = HostLimits {
            sim_reply: Duration::from_secs(30),
            reap,
        };
        for (run, record) in [("00000001", true), ("00000002", false)] {
            let store = create_run(&case, "20261120T010203Z", run, Source::Simulated).unwrap();
            let folder = store.folder().to_path_buf();
            let mut err = Vec::new();
            let mut host = Host {
                bridge: None,
                power: crate::console::Power::default(),
                pace: &mut super::unpaced,
                store,
                err: &mut err,
                limits,
            };
            let link = launch(LINGER, limits.sim_reply);
            assert_eq!(host.finish(link, record), Ok(()));
            drop(host);
            // Before it, the lines libtest wrote on the peer's stdout, which the host could not
            // read.
            let said = String::from_utf8(err).unwrap();
            let line = "hbs: 시뮬레이터가 200 ms 안에 끝나지 않았다. 끝내지 않는다";
            assert_eq!(said.lines().last(), Some(line), "{said}");
            assert_eq!(said.matches(line).count(), 1, "{said}");
            let written: Vec<EventBody> = read_run(&folder)
                .unwrap()
                .events
                .into_iter()
                .map(|event| event.body)
                .collect();
            let expected = if record {
                vec![EventBody::Fault(FaultEvent {
                    kind: FaultKind::SimNotExited,
                    detail: None,
                    at: None,
                    clock: None,
                })]
            } else {
                vec![]
            };
            assert_eq!(written, expected, "record {record}");
        }
    }
}

#[cfg(test)]
mod aborted {
    //! A run that fails after it launched the simulator (`hbs_cli.md` 6.1, 18 #14, 20.7). The
    //! simulator is the replay peer of `hbs_testkit`, and what the host sent is its journal.
    //!
    //! - An engine error before a role is opened: the session is given a registry without the
    //!   plan's type, so `roles_to_open` refuses the plan as `Engine::new` would (20.7 step 11:
    //!   no role is opened). `run` cannot reach this (its plan and registry come from the same
    //!   load), so the test drives the session itself, with the plan the loader makes of the
    //!   pack and the files of the loader's cases (`crate::loader_cases`). The slips it catches: a role opened
    //!   before the engine's answer, a `device.safe` sent for a role that was not opened, no
    //!   `shutdown`, something recorded, an exit code other than 4, the engine's message unsaid.
    //! - The safing of roles that were opened (S1-F3's path), driven on [`Host::abort`]: the
    //!   `device.safe` requests in the order of the stored safe plan, the opened roles the
    //!   profile's `safe_order` names first and in its order, then `device.close` in open order
    //!   and `shutdown` (20.7, `hbs_engine.md` 16.12). The slips it catches: the safing in open
    //!   order (or in reverse), `safe_order` read for the close, a role safed twice or left out,
    //!   a request after `shutdown`.
    //! - The credit a stopped run owes, refused before it is written (21.3, the abort path item
    //!   4), driven on [`Host::abort`] once the connection ended: nothing more is sent, and each
    //!   opened channel's end state is said unknown. Its slips are on it.
    //! - An open that gets no reply (`hbs_cli.md` 5, 6.5), through [`run`] with the host's
    //!   pace ([`Host::pace`]): the launch and the greeting run under a limit of 30 s they do not
    //!   reach and the held open under a limit of zero, which has passed when it is looked at
    //!   (TS-14). It replaces the process test of `scenarios::peer` that gave all three one limit
    //!   of 2 s: a loaded machine started the peer past it and `launch_failed` was recorded
    //!   instead (package LOAD-5). The slips it catches: the open's stall taken for another
    //!   fault or recorded without its reason, the line of it unsaid or in other words, and a
    //!   request (`device.safe`, `device.close`, `shutdown`) sent or awaited after the open that
    //!   went unanswered.

    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Duration;

    use hbs_catalog::{DeviceType, Registry, decode_type};
    use hbs_engine::{EngineError, RunTarget};
    use hbs_record::{EventBody, ExitCode, FaultEvent, FaultKind, StreamRef};
    use hbs_rpc::{Message, wait_until};
    use hbs_run_store::{StoreError, create_run, read_run};
    use hbs_schema::{Detail, Name, Source, UnitTable};
    use hbs_testkit::peer::{journal_path, script_path};
    use hbs_wire::device::mask_transcript_line;

    use super::{Host, Launch, Phase, Stop, Stopped, run};
    use crate::error::CliError;
    use crate::limits::HostLimits;
    use crate::link::{Answer, Link};
    use crate::loader_cases::{Case, DUT, TEST};
    use crate::peer::{replay_peer, supervised};
    use crate::reply;

    const PASS: &str = include_str!("../../../fixtures/s2/transcripts/a_pass.transcript");
    const PAIR: &str = include_str!("../../../fixtures/s2/transcripts/pair.transcript");

    /// The type-set digest the `initialize` reply of `a_pass` names: the host is given it, so
    /// the greeting matches.
    const MANIFEST: &str = "b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91";

    /// The type-set digest the `initialize` reply of `pair` names.
    const PAIR_MANIFEST: &str = "bf010071fe082abc02fb7e62ed304091a378bcce309ee114bed18009b3dee4fd";

    /// A type that declares only what an open reply is read against: its id and whether it has
    /// channels (`reply::opened`). Written by hand, as the loader's cases write their types.
    fn declared(id: &str, per_channel: bool) -> DeviceType {
        let text = format!(
            "type = \"{id}\"
per_channel = {per_channel}
safe = \"none\"

[verb.spin]
effect = \"energize\"

[twin]
"
        );
        let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
        decode_type(&tree, &UnitTable::product()).value.unwrap()
    }

    /// The line of `transcript` that starts with `prefix` (`> ` or `< `) and holds `text`:
    /// there is one.
    fn line_with<'t>(transcript: &'t str, prefix: &str, text: &str) -> &'t str {
        let found: Vec<&str> = transcript
            .lines()
            .filter(|line| line.starts_with(prefix) && line.contains(text))
            .collect();
        let [line] = found.as_slice() else {
            panic!("{prefix}{text}: {found:?}");
        };
        line
    }

    /// A script line with the id of its message replaced by `rpc:<to>`: the replay peer answers
    /// by position, and the host numbers its requests in the order it sends them.
    fn renumbered(line: &str, to: u32) -> String {
        let (prefix, text) = line.split_at(2);
        let id = Message::parse(text.as_bytes())
            .unwrap()
            .field("id")
            .unwrap()
            .get()
            .to_owned();
        assert_eq!(text.matches(&id).count(), 1, "{line}");
        format!("{prefix}{}", text.replace(&id, &format!("\"rpc:{to}\"")))
    }

    /// The replay peer installed as `hbs-sim.exe` in `case` with `script`.
    fn peer(case: &Path, script: &str) -> PathBuf {
        let sim = case.join("설치 폴더").join("hbs-sim.exe");
        fs::create_dir_all(sim.parent().unwrap()).unwrap();
        fs::copy(replay_peer(), &sim).unwrap();
        fs::write(script_path(&sim), script).unwrap();
        sim
    }

    /// The requests the peer received, masked, and the ones the script expects. The journal is
    /// split at LF only: a request line with a CR before its LF stays unlike the script's.
    fn journal(sim: &Path, script: &str) -> (Vec<String>, Vec<String>) {
        let journal = fs::read_to_string(journal_path(sim)).unwrap();
        let received = match journal.strip_suffix('\n') {
            Some(body) => body
                .split('\n')
                .map(|line| mask_transcript_line(line).unwrap())
                .collect(),
            None => {
                assert!(journal.is_empty(), "the journal ends with a line end");
                Vec::new()
            }
        };
        let sent = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .map(str::to_owned)
            .collect();
        (received, sent)
    }

    fn limits() -> HostLimits {
        HostLimits {
            sim_reply: Duration::from_secs(30),
            reap: Duration::from_secs(30),
        }
    }

    #[test]
    fn an_engine_error_before_a_role_is_opened_ends_the_session_without_safing() {
        crate::presentation::korean_transcript();
        if supervised(
            "session::aborted::an_engine_error_before_a_role_is_opened_ends_the_session_without_safing",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        // The greeting of `a_pass`, then the `shutdown` that follows the engine's error: the
        // last request of the session (`rpc:38`) and its reply.
        let shutdown = "\"rpc:38\"";
        assert!(
            PASS.lines()
                .rev()
                .find(|line| line.starts_with("> "))
                .is_some_and(|line| line.contains(shutdown))
        );
        let script = [
            PASS.lines().take(3).collect::<Vec<_>>().join("\n"),
            renumbered(line_with(PASS, "> ", shutdown), 2),
            renumbered(line_with(PASS, "< ", shutdown), 2),
        ]
        .join("\n")
            + "\n";
        let sim = peer(&case, &script);

        // The test file of the loader's cases on its profile (the role `dev` of `acme.x`), read
        // as `run` reads it.
        let files = Case::standard("cli-session-aborted");
        let loaded = files.load(&[TEST], DUT);
        let loaded = loaded.loaded();
        let Ok(plan) = loaded.plan.clone().into_runnable() else {
            panic!("the plan of the case is refused");
        };
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits: limits(),
        };
        let launch = Launch {
            target: RunTarget::Simulated,
            sim_host: &sim,
            args: Vec::new(),
            manifest: MANIFEST,
            tool_version: "9.8.7-test",
            commands: Vec::new(),
            programs: None,
        };
        // No type: the plan's role does not fit, and `roles_to_open` refuses it.
        let empty = Registry::new(Vec::new(), UnitTable::product()).unwrap();
        let result = run(
            &mut host,
            launch,
            plan,
            Arc::new(empty),
            Arc::new(loaded.inputs.profile.clone()),
        );
        drop(host);

        assert_eq!(
            result,
            Err(CliError::Engine(EngineError::ContextMismatch {
                role: Name::new("dev").unwrap()
            }))
        );
        assert_eq!(result.unwrap_err().exit_code(), ExitCode::Unconfirmed);
        // The greeting, then `shutdown`, and nothing else: no role was opened, so none is safed.
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received, sent);
        assert_eq!(received.len(), 2);
        // Nothing was recorded.
        assert!(read_run(&folder).unwrap().events.is_empty());
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [
                "hbs: 내부 결함: 계획의 dev 역할이 선언과 맞지 않는다".to_owned(),
                format!("hbs: 기록이 미완이다: {}", folder.display()),
            ]
        );
    }

    #[test]
    fn an_open_that_gets_no_reply_is_open_failed_and_nothing_follows() {
        crate::presentation::korean_transcript();
        if supervised(
            "session::aborted::an_open_that_gets_no_reply_is_open_failed_and_nothing_follows",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        // The peer answers the greeting of `a_pass`, reads the open that follows and holds.
        let script = PASS.lines().take(4).collect::<Vec<_>>().join("\n") + "\n! hold\n";
        let sim = peer(&case, &script);
        let files = Case::standard("cli-session-open");
        let loaded = files.load(&[TEST], DUT);
        let loaded = loaded.loaded();
        let Ok(plan) = loaded.plan.clone().into_runnable() else {
            panic!("the plan of the case is refused");
        };
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        // The launch and the greeting (the first answer awaited) wait under the host's 30 s;
        // the pace shortens the wait for the second, the open's, to zero. The line of the stall
        // names the host's limit.
        let mut awaited = 0;
        let mut pace = |link: &mut Link| {
            awaited += 1;
            if awaited == 2 {
                link.limit_replies(Duration::ZERO);
            }
        };
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut pace,
            store,
            err: &mut err,
            limits: limits(),
        };
        let launch = Launch {
            target: RunTarget::Simulated,
            sim_host: &sim,
            args: Vec::new(),
            manifest: MANIFEST,
            tool_version: "9.8.7-test",
            commands: Vec::new(),
            programs: None,
        };
        let result = run(
            &mut host,
            launch,
            plan,
            Arc::clone(&loaded.inputs.snapshot.registry),
            Arc::new(loaded.inputs.profile.clone()),
        );
        drop(host);

        assert_eq!(result, Ok(()));
        // The greeting and the open: the session awaits nothing after the open that went
        // unanswered.
        assert_eq!(awaited, 2);
        assert_eq!(
            read_run(&folder)
                .unwrap()
                .events
                .into_iter()
                .map(|event| event.body)
                .collect::<Vec<_>>(),
            [
                EventBody::Fault(FaultEvent {
                    detail: Some(Detail {
                        kind: "deadline".to_owned(),
                        text: None,
                    }),
                    kind: FaultKind::OpenFailed,
                    at: None,
                    clock: None,
                }),
                EventBody::Tail,
            ]
        );
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            ["hbs: 역할 dev의 장비를 열지 못했다: 30000 ms 안에 답이 없다"]
        );
        // The greeting, then the open of `dev`, which stays outstanding: nothing is written
        // after it (no `shutdown`; the peer journals what it reads while it holds).
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received.len(), 2, "{received:?}");
        assert_eq!(received[0], sent[0]);
        let open = Message::parse(received[1].as_bytes()).unwrap();
        assert!(
            matches!(&open.kind, hbs_rpc::MessageKind::Request { method, .. }
                if method == hbs_wire::device::Method::DeviceOpen.as_str()),
            "{}",
            received[1]
        );
    }

    #[test]
    fn the_safing_of_an_aborted_run_follows_the_stored_safe_plan() {
        crate::presentation::korean_transcript();
        if supervised("session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan")
        {
            return;
        }
        let case = std::env::current_dir().unwrap();
        // The greeting and the two opens of `pair` (`main` as `d1`, then `ign` as `d2`); then the
        // safing: `device.safe` for `d2`, then `d1` (the profile's `safe_order` is `ign`,
        // `main`), `device.close` for `d1`, then `d2` (open order), `shutdown`.
        let pair: Vec<&str> = PAIR.lines().collect();
        let script = [
            pair[..7].join("\n"),
            renumbered(line_with(PAIR, "> ", "\"rpc:14\""), 4),
            renumbered(line_with(PAIR, "< ", "\"rpc:14\""), 4),
            renumbered(line_with(PAIR, "> ", "\"rpc:16\""), 5),
            renumbered(line_with(PAIR, "< ", "\"rpc:16\""), 5),
            renumbered(line_with(PAIR, "> ", "\"rpc:18\""), 6),
            renumbered(line_with(PAIR, "< ", "\"rpc:18\""), 6),
            renumbered(line_with(PAIR, "> ", "\"rpc:19\""), 7),
            renumbered(line_with(PAIR, "< ", "\"rpc:19\""), 7),
            renumbered(line_with(PAIR, "> ", "\"rpc:20\""), 8),
            renumbered(line_with(PAIR, "< ", "\"rpc:20\""), 8),
        ]
        .join("\n")
            + "\n";
        let sim = peer(&case, &script);
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits: limits(),
        };
        let limits = limits();
        let mut link = Link::launch(&sim, Vec::new(), &folder, limits.sim_reply).unwrap();
        let started = link.initialize(PAIR_MANIFEST, "9.8.7-test");
        let Answer::Reply(greeting) = host.settled(&mut link, started, Phase::NotRunning) else {
            panic!("no greeting");
        };
        reply::initialized(&greeting, PAIR_MANIFEST).unwrap();
        let units = UnitTable::product();
        for (role, kind) in [
            ("main", declared("supply@1", true)),
            ("ign", declared("relay@1", true)),
        ] {
            let role = Name::new(role).unwrap();
            let started = link.open(&role);
            let Answer::Reply(message) = host.settled(&mut link, started, Phase::NotRunning) else {
                panic!("no reply to the open of {}", role.as_str());
            };
            let opened = reply::opened(&message, &kind, &units).unwrap();
            link.keep(role, opened);
        }
        let error = StoreError::Write {
            path: folder.join("run.jsonl"),
            detail: "locked".to_owned(),
        };
        let safe_order = [Name::new("ign").unwrap(), Name::new("main").unwrap()];
        let failure = host.record_failure(error.clone());
        let returned = host.abort(link, failure.into(), &safe_order);
        drop(host);

        assert_eq!(returned, CliError::Store(error));
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received, sent);
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [
                format!(
                    "hbs: {}: 쓰지 못했다: 엔진 원문: locked",
                    folder.join("run.jsonl").display()
                ),
                format!("hbs: 기록이 미완이다: {}", folder.display()),
            ]
        );
    }

    /// The exchange a stopped run left outstanding gets no answer within `sim_reply` (21.3, the
    /// abort path item 4, its first branch): the line that it got none, no request after it
    /// (no `device.safe`, `device.close` or `shutdown`: the journal ends with the held request),
    /// every opened channel's end state said unknown in the order of the stored safe plan, and
    /// the failure said last. The peer greets, opens `main` and `ign`, and holds the open of
    /// `uart`. Only that stall reaches the limit, and without waiting on real time: the steps
    /// before it run under a limit of 30 s they do not reach, and the held exchange is awaited
    /// under a limit of zero, which has passed when it is looked at (TS-14; the stage-wide
    /// review's tests-5, which this replaces the two process tests of 1.5 s with). Mutations
    /// caught: the safing going on after the stall (`device.safe` would be in the journal), the
    /// stall's line left out or another one said, a channel's unknown end state not said or
    /// said in open order.
    #[test]
    fn an_outstanding_exchange_that_is_not_answered_stops_the_safing() {
        crate::presentation::korean_transcript();
        if supervised(
            "session::aborted::an_outstanding_exchange_that_is_not_answered_stops_the_safing",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let pair: Vec<&str> = PAIR.lines().collect();
        let open_ign = line_with(PAIR, "> ", "\"rpc:3\"");
        assert_eq!(open_ign.matches("ign").count(), 2, "{open_ign}");
        let open_uart = renumbered(&open_ign.replace("ign", "uart"), 4);
        let script = [pair[..7].join("\n"), open_uart, "! hold\n".to_owned()].join("\n");
        let sim = peer(&case, &script);
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let stalled = HostLimits {
            sim_reply: Duration::ZERO,
            reap: Duration::from_secs(30),
        };
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits: stalled,
        };
        let limits = limits();
        let mut link = Link::launch(&sim, Vec::new(), &folder, limits.sim_reply).unwrap();
        let started = link.initialize(PAIR_MANIFEST, "9.8.7-test");
        let Answer::Reply(greeting) = host.settled(&mut link, started, Phase::NotRunning) else {
            panic!("no greeting");
        };
        reply::initialized(&greeting, PAIR_MANIFEST).unwrap();
        let units = UnitTable::product();
        for (role, kind) in [
            ("main", declared("supply@1", true)),
            ("ign", declared("relay@1", true)),
        ] {
            let role = Name::new(role).unwrap();
            let started = link.open(&role);
            let Answer::Reply(message) = host.settled(&mut link, started, Phase::NotRunning) else {
                panic!("no reply to the open of {}", role.as_str());
            };
            let opened = reply::opened(&message, &kind, &units).unwrap();
            link.keep(role, opened);
        }
        let Ok(held) = link.open(&Name::new("uart").unwrap()) else {
            panic!("the open of uart was not written");
        };
        link.limit_replies(stalled.sim_reply);
        let error = StoreError::Write {
            path: folder.join("run.jsonl"),
            detail: "locked".to_owned(),
        };
        let safe_order = [Name::new("ign").unwrap(), Name::new("main").unwrap()];
        let stop = Stop(Box::new(Stopped {
            failure: host.record_failure(error.clone()),
            credit: None,
            pending: Some(held),
        }));
        let returned = host.abort(link, stop, &safe_order);
        drop(host);

        assert_eq!(returned, CliError::Store(error));
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received, sent);
        assert_eq!(
            received.len(),
            4,
            "the greeting, the two opens and the held one: {received:?}"
        );
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [
                "hbs: 실행을 멈추는 중에 걸린 요청에 0 ms 안에 답이 없다. 안전화 요청을 보내지 않았다"
                    .to_owned(),
                "hbs: 끝 상태 ign 채널 1: 알 수 없음".to_owned(),
                "hbs: 끝 상태 main 채널 1: 알 수 없음".to_owned(),
                format!(
                    "hbs: {}: 쓰지 못했다: 엔진 원문: locked",
                    folder.join("run.jsonl").display()
                ),
                format!("hbs: 기록이 미완이다: {}", folder.display()),
            ]
        );
    }

    /// Safety-3 of the stage-wide review (`hbs_cli.md` 21.3, the abort path item 4): a run that
    /// stops owing the credit of a received `device.event` gives it back first; when that
    /// `device.credit` is refused before it is written (the connection ended: the peer greets,
    /// opens `main` and `ign` and exits, and the test waits on the connection's termination
    /// signal, an event), the line of ending is said once, no request is sent after it (no
    /// `device.safe`, `device.close` or `shutdown`: the journal holds the greeting and the
    /// opens only), every opened channel's end state is said unknown in the order of the
    /// stored safe plan, and the failure is said last. Mutations caught: the refused credit
    /// that leaves the safing going (`device.safe` would be tried on the ended connection and
    /// the line of ending said again for it), the line of ending dropped, a channel's unknown
    /// end state not said.
    #[test]
    fn a_credit_refused_on_the_abort_path_sends_nothing_more() {
        crate::presentation::korean_transcript();
        if supervised("session::aborted::a_credit_refused_on_the_abort_path_sends_nothing_more") {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let pair: Vec<&str> = PAIR.lines().collect();
        let script = pair[..7].join("\n") + "\n! exit 0\n";
        let sim = peer(&case, &script);
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let mut err = Vec::new();
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits: limits(),
        };
        let limits = limits();
        let mut link = Link::launch(&sim, Vec::new(), &folder, limits.sim_reply).unwrap();
        let started = link.initialize(PAIR_MANIFEST, "9.8.7-test");
        let Answer::Reply(greeting) = host.settled(&mut link, started, Phase::NotRunning) else {
            panic!("no greeting");
        };
        reply::initialized(&greeting, PAIR_MANIFEST).unwrap();
        let units = UnitTable::product();
        for (role, kind) in [
            ("main", declared("supply@1", true)),
            ("ign", declared("relay@1", true)),
        ] {
            let role = Name::new(role).unwrap();
            let started = link.open(&role);
            let Answer::Reply(message) = host.settled(&mut link, started, Phase::NotRunning) else {
                panic!("no reply to the open of {}", role.as_str());
            };
            let opened = reply::opened(&message, &kind, &units).unwrap();
            link.keep(role, opened);
        }
        link.streams.add("u1".to_owned(), StreamRef(1), None);
        let mut ended = link.termination();
        assert!(wait_until(&mut ended, limits.sim_reply).is_ok());
        let error = StoreError::Write {
            path: folder.join("run.jsonl"),
            detail: "locked".to_owned(),
        };
        let safe_order = [Name::new("ign").unwrap(), Name::new("main").unwrap()];
        let stop = Stop(Box::new(Stopped {
            failure: host.record_failure(error.clone()),
            credit: Some("u1".to_owned()),
            pending: None,
        }));
        let returned = host.abort(link, stop, &safe_order);
        drop(host);

        assert_eq!(returned, CliError::Store(error));
        let (received, sent) = journal(&sim, &script);
        assert_eq!(received, sent);
        assert_eq!(
            received.len(),
            3,
            "the greeting and the two opens: {received:?}"
        );
        let said = String::from_utf8(err).unwrap();
        assert_eq!(
            said.lines().collect::<Vec<_>>(),
            [
                "hbs: 시뮬레이터를 끝내는 중에 연결을 잃었다: 출력이 닫혔다".to_owned(),
                "hbs: 끝 상태 ign 채널 1: 알 수 없음".to_owned(),
                "hbs: 끝 상태 main 채널 1: 알 수 없음".to_owned(),
                format!(
                    "hbs: {}: 쓰지 못했다: 엔진 원문: locked",
                    folder.join("run.jsonl").display()
                ),
                format!("hbs: 기록이 미완이다: {}", folder.display()),
            ]
        );
    }
}

#[cfg(test)]
mod budget {
    //! The stream budget of a connection (`hbs_cli.md` 21.2, 21.4; B8): a subscription asked for
    //! when the connection already holds `STREAM_BUDGET` is answered `NotSent` with the detail
    //! `stream_budget` and nothing is written. The engine is the one of the loader's cases; the
    //! simulator is the replay peer with the greeting of `a_pass` only, and the table is filled by
    //! hand. The slips this catches: the budget not kept (the request is written, and the peer's
    //! journal holds it), another outcome or detail, and a time other than now. The same set-up
    //! holds the credit refused before it is written (21.4), whose slips are on its test.

    use std::fs;
    use std::sync::Arc;
    use std::time::Duration;

    use hbs_engine::{Effect, Engine, ExchangeOutcome, Input, RunConfig, RunTarget};
    use hbs_record::StreamRef;
    use hbs_rpc::wait_until;
    use hbs_run_store::create_run;
    use hbs_schema::{ClockName, Detail, Name, Nanos, Source, TimeSpan};
    use hbs_testkit::peer::{journal_path, script_path};

    use super::{Drive, Driven, Host, Phase};
    use crate::limits::{CALL_DEADLINE_MS, HostLimits, STREAM_BUDGET};
    use crate::link::{Answer, Link};
    use crate::loader_cases::{Case, DUT, TEST};
    use crate::peer::{replay_peer, supervised};
    use crate::why::Why;

    const PASS: &str = include_str!("../../../fixtures/s2/transcripts/a_pass.transcript");

    /// The type-set digest the `initialize` reply of `a_pass` names.
    const MANIFEST: &str = "b7a3def220029fe85b60c970574ced5704cd52d2bda8d95e608e32cdeeb26a91";

    #[test]
    fn a_subscription_past_the_budget_is_not_sent() {
        crate::presentation::korean_transcript();
        if supervised("session::budget::a_subscription_past_the_budget_is_not_sent") {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let script = PASS.lines().take(3).collect::<Vec<_>>().join("\n") + "\n";
        let sim = case.join("설치 폴더").join("hbs-sim.exe");
        fs::create_dir_all(sim.parent().unwrap()).unwrap();
        fs::copy(replay_peer(), &sim).unwrap();
        fs::write(script_path(&sim), &script).unwrap();

        let files = Case::standard("cli-session-budget");
        let loaded = files.load(&[TEST], DUT);
        let loaded = loaded.loaded();
        let Ok(plan) = loaded.plan.clone().into_runnable() else {
            panic!("the plan of the case is refused");
        };
        let roles = plan.plan().roles().to_vec();
        let registry = Arc::clone(&loaded.inputs.snapshot.registry);
        let config = RunConfig {
            target: RunTarget::Simulated,
            session: hbs_engine::SessionShape::SIMULATOR,
            call_deadline_ms: CALL_DEADLINE_MS,
        };
        let mut engine = Engine::new(
            plan,
            Arc::clone(&registry),
            Arc::new(loaded.inputs.profile.clone()),
            config,
        )
        .unwrap();

        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let limits = HostLimits {
            sim_reply: Duration::from_secs(30),
            reap: Duration::from_secs(30),
        };
        let mut err = Vec::new();
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits,
        };
        let mut link = Link::launch(&sim, Vec::new(), &folder, limits.sim_reply).unwrap();
        let started = link.initialize(MANIFEST, "9.8.7-test");
        assert!(matches!(
            host.settled(&mut link, started, Phase::NotRunning),
            Answer::Reply(_)
        ));
        for index in 1..=STREAM_BUDGET {
            let number = u32::try_from(index).unwrap();
            link.streams
                .add(format!("u{index}"), StreamRef(number), None);
        }
        let now = Nanos(7);
        let mut commands = crate::packs::command::host::Host::new(
            Vec::new(),
            crate::packs::command::host::Bound::RealTime(
                crate::packs::command::host::PROCESS_LIMIT,
            ),
            ClockName::Virtual,
        );
        let input = Drive {
            host: &mut host,
            link: &mut link,
            engine: &mut engine,
            roles: &roles,
            registry: &registry,
            clock: ClockName::Virtual,
            now,
            abandoned: None,
            wake: None,
            record_failure: None,
            unconfirmed: Vec::new(),
            interrupted: None,
            commands: &mut commands,
            programs: &mut crate::packs::program::host::Host::new(None),
            command_inputs: std::collections::VecDeque::new(),
            pace: None,
        }
        .exchange(Effect::Subscribe {
            stream: StreamRef(9),
            role: Name::new("dev").unwrap(),
            reading: Name::new("tick").unwrap(),
        });
        let Ok(Driven::Input(input)) = input else {
            panic!("the subscription stopped the run");
        };
        assert_eq!(
            input,
            Input::Subscribed {
                stream: StreamRef(9),
                outcome: ExchangeOutcome::NotSent {
                    detail: Detail {
                        kind: "stream_budget".to_owned(),
                        text: None,
                    },
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            }
        );
        assert_eq!(host.finish(link, false), Ok(()));
        // The greeting and nothing else.
        let journal = fs::read_to_string(journal_path(&sim)).unwrap();
        assert_eq!(journal.lines().count(), 1, "{journal}");
    }

    /// F8 (b) (S2-C decisions 51; `hbs_cli.md` 21.4, 21.8 item 4): a `device.credit` refused
    /// before it is written is why the port is lost, for the actual reason (6.5). The peer
    /// answers the greeting and ends; the test waits on the connection's termination signal
    /// (an event, no time), so the credit meets a connection whose transport ended: `Closed`,
    /// and the reason is the end's (the output closed), not `transport`. `Drive::stream` hands
    /// that reason on as the lost port (`Halt::Lost`): when the connection has ended, a process
    /// test cannot tell that path from the outstanding answer's end, which gives the same
    /// record, and a `Flow` lane that is full cannot be made by an event. Slips: the refusal
    /// taken as written (the stream would stop for good, unsaid), another reason, a write tried.
    #[test]
    fn a_credit_refused_on_an_ended_connection_is_the_end_s_reason() {
        crate::presentation::korean_transcript();
        if supervised(
            "session::budget::a_credit_refused_on_an_ended_connection_is_the_end_s_reason",
        ) {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let script = PASS.lines().take(3).collect::<Vec<_>>().join("\n") + "\n! exit 0\n";
        let sim = case.join("설치 폴더").join("hbs-sim.exe");
        fs::create_dir_all(sim.parent().unwrap()).unwrap();
        fs::copy(replay_peer(), &sim).unwrap();
        fs::write(script_path(&sim), &script).unwrap();
        let out = case.join("기록 폴더");
        fs::create_dir_all(&out).unwrap();
        let store = create_run(&out, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        let folder = store.folder().to_path_buf();
        let limits = HostLimits {
            sim_reply: Duration::from_secs(30),
            reap: Duration::from_secs(30),
        };
        let mut err = Vec::new();
        let mut host = Host {
            bridge: None,
            power: crate::console::Power::default(),
            pace: &mut super::unpaced,
            store,
            err: &mut err,
            limits,
        };
        let mut link = Link::launch(&sim, Vec::new(), &folder, limits.sim_reply).unwrap();
        let started = link.initialize(MANIFEST, "9.8.7-test");
        assert!(matches!(
            host.settled(&mut link, started, Phase::NotRunning),
            Answer::Reply(_)
        ));
        link.streams.add("u1".to_owned(), StreamRef(1), None);
        let mut ended = link.termination();
        assert!(wait_until(&mut ended, limits.sim_reply).is_ok());
        assert_eq!(link.credit("u1"), Err(Why::StdoutClosed));
        assert_eq!(host.finish(link, false), Ok(()));
        // The greeting and nothing else.
        let journal = fs::read_to_string(journal_path(&sim)).unwrap();
        assert_eq!(journal.lines().count(), 1, "{journal}");
    }
}

#[cfg(test)]
mod monitor_lines {
    //! FX-SIMMON fix F1: what the simulator's connection writes besides its messages reaches
    //! the run's monitor console through `Lines` as whole lines. The link writes a line it says
    //! in two pieces (`hbs_link::text::say`: its text, then its line feed) and the simulator's
    //! stderr as received, so one line comes in any number of writes, of any calls. The bridge
    //! is the one of a simulated start that asked for its monitor, its run known; every batch is
    //! credited as the owner takes it.

    use std::io::Write;
    use std::task::{Context, Poll};

    use futures::task::noop_waker_ref;
    use hbs_schema::{ClockName, Nanos};
    use hbs_wire::{Known, control as c};

    use super::Lines;
    use crate::run_bridge::{CONSOLE_LINE_BYTES_MAX, RunBridge, Update};

    #[derive(Debug, PartialEq)]
    enum Seen {
        /// A batch: its sequence, its time and its console lines.
        Batch(u64, Nanos, Vec<String>),
        Finished,
    }

    fn bridge() -> RunBridge {
        let bridge = RunBridge::default().with_monitor();
        bridge.started(c::Started {
            target: Known::Known(c::Target::Simulated),
            run: "00000001".into(),
            directory: "runs/00000001".into(),
            started_utc: "2026-01-02T03:04:05Z".into(),
        });
        bridge
    }

    /// What the owner gets now, in order (the start's answer left out).
    fn seen(bridge: &RunBridge) -> Vec<Seen> {
        let mut cx = Context::from_waker(noop_waker_ref());
        let mut seen = Vec::new();
        loop {
            match bridge.poll_output(true, &mut cx) {
                Poll::Ready(Update::Started(_)) => {}
                Poll::Ready(Update::Monitor(batch)) => {
                    bridge.monitor_credit(&c::MonitorCredit {
                        session: batch.session.clone(),
                        sequence: batch.sequence,
                    });
                    seen.push(Seen::Batch(batch.sequence, batch.at, batch.console));
                }
                Poll::Ready(Update::Finished(_)) => seen.push(Seen::Finished),
                Poll::Ready(_) => panic!("an update that is not the monitor's or the end"),
                Poll::Pending => return seen,
            }
        }
    }

    /// Writes `pieces` as one call of the link writes them, at `now`.
    fn write(bridge: &RunBridge, err: &mut Vec<u8>, now: u64, pieces: &[&[u8]]) {
        let mut lines = Lines {
            err,
            bridge: Some(bridge),
            now: Nanos(now),
            clock: ClockName::Virtual,
        };
        for piece in pieces {
            lines.write_all(piece).unwrap();
        }
    }

    /// A line the link says (a `log`, a note of its own) is one batch with that line. The
    /// slips: a second batch of an empty line no one wrote (one batch per write), the line
    /// lost, the host's error stream changed.
    #[test]
    fn a_said_line_is_one_batch_of_that_line() {
        let bridge = bridge();
        let mut err = Vec::new();
        let mut lines = Lines {
            err: &mut err,
            bridge: Some(&bridge),
            now: Nanos(5),
            clock: ClockName::Virtual,
        };
        hbs_link::text::say(&mut lines, "hbs: simulator log info: ready");
        assert_eq!(
            seen(&bridge),
            [Seen::Batch(
                1,
                Nanos(5),
                vec!["hbs: simulator log info: ready".to_owned()]
            )]
        );
        assert_eq!(err, b"hbs: simulator log info: ready\n");
    }

    /// A line written in pieces over several calls is one batch at the write of its line feed,
    /// with the time of that write; pieces that end no line make no batch; a CR LF split between
    /// writes ends one line; one write that ends two lines is one batch of both. The slips: a batch per
    /// piece, a line cut where a write ended, a CR left in the line, the bytes of the host's
    /// error stream other than written.
    #[test]
    fn a_line_in_pieces_is_one_batch_at_its_line_feed() {
        let bridge = bridge();
        let mut err = Vec::new();
        write(&bridge, &mut err, 1, &[b"boot", b" st"]);
        write(&bridge, &mut err, 2, &[b"age 1\r"]);
        assert!(seen(&bridge).is_empty());
        write(
            &bridge,
            &mut err,
            3,
            &[b"\nboot stage 2\nboot", b" stage 3\n"],
        );
        assert_eq!(
            seen(&bridge),
            [
                Seen::Batch(
                    1,
                    Nanos(3),
                    vec!["boot stage 1".to_owned(), "boot stage 2".to_owned()]
                ),
                Seen::Batch(2, Nanos(3), vec!["boot stage 3".to_owned()]),
            ]
        );
        assert_eq!(err, b"boot stage 1\r\nboot stage 2\nboot stage 3\n");
    }

    /// The last line that no line feed ended goes to the console at the run's end, before the
    /// end, with the time of its last bytes; a line longer than the bound goes in pieces of the
    /// bound. The slips: the unended line lost, sent after `run.finished`, held without bound.
    #[test]
    fn an_unended_line_goes_at_the_end_and_a_long_one_in_pieces() {
        let bridge = bridge();
        let mut err = Vec::new();
        let long = vec![b'x'; CONSOLE_LINE_BYTES_MAX];
        write(&bridge, &mut err, 1, &[&long]);
        write(&bridge, &mut err, 2, &[b"tail"]);
        assert_eq!(
            seen(&bridge),
            [Seen::Batch(
                1,
                Nanos(1),
                vec!["x".repeat(CONSOLE_LINE_BYTES_MAX)]
            )]
        );
        bridge.finished(c::Finished {
            target: Known::Known(c::Target::Simulated),
            run: "00000001".into(),
            exit_code: 0,
            complete: true,
            directory: "runs/00000001".into(),
        });
        assert_eq!(
            seen(&bridge),
            [
                Seen::Batch(2, Nanos(2), vec!["tail".to_owned()]),
                Seen::Finished
            ]
        );
    }
}

#[cfg(test)]
mod deferred {
    //! FX-PAUSE: the control signals that come while the `sim.advance` of a wait is outstanding
    //! stay in the bridge until its answer went to the engine as the time reached; the next
    //! wait's start takes them, before that wait's advance is sent (`Drive::wait`,
    //! `Drive::advance`, `hbs_cli.md` 「FX-PAUSE」). The simulator is the replay peer of
    //! `hbs_testkit`. Its script is made of lines of the hand transcripts
    //! `fixtures/s3/control/stop_safe_sim.script` and `fixtures/s2/transcripts/a_pass.transcript`:
    //! it writes the ready mark of the first (a `log` line) under the first wait's advance, before
    //! that advance's answer. The host's error stream gives the signals when the link says that
    //! line (as `console::tests::flow` does), so they come while that advance is outstanding
    //! however fast or slow the PC is. What the host sent is the peer's journal.

    use std::fs;
    use std::io::{self, Write};
    use std::path::Path;
    use std::sync::Arc;
    use std::task::{Context, Poll, Waker};

    use hbs_record::{EventBody, ExitCode, PauseAction, ReadCause, StopKind};
    use hbs_rpc::Message;
    use hbs_schema::{Nanos, TimeInterval, TimeSpan};
    use hbs_testkit::peer::{journal_path, script_path};
    use hbs_wire::{Known, control as c, device::mask_transcript_line};

    use crate::peer::{replay_peer, supervised};
    use crate::run_bridge::{RunBridge, Signal, Update};
    use crate::{HostLimits, InputRef, Install, RunRequest};

    const STOP: &str = include_str!("../../../fixtures/s3/control/stop_safe_sim.script");
    const PASS: &str = include_str!("../../../fixtures/s2/transcripts/a_pass.transcript");

    /// The ready mark of [`STOP`]'s `log` line.
    const READY: &[u8] = b"EXAMPLE_CONTROL_READY";

    /// The test of this module, by hand: `main.off`, then two waits of 1 ms and a check.
    const WAITS: &str = "uses supply main\n\ntest Two waits\n  main.off\n  wait 1 ms\n  wait 1 ms\n  \
                         expect main.output == off\n";

    /// The end of the first wait of [`WAITS`] on the virtual clock.
    const FIRST_END: Nanos = Nanos(1_000_000);

    /// The one line of `transcript` that starts with `prefix` (`> ` or `< `) and holds `text`.
    fn line_with<'t>(transcript: &'t str, prefix: &str, text: &str) -> &'t str {
        let found: Vec<&str> = transcript
            .lines()
            .filter(|line| line.starts_with(prefix) && line.contains(text))
            .collect();
        let [line] = found.as_slice() else {
            panic!("{prefix}{text}: {found:?}");
        };
        line
    }

    /// A script line with the id of its message replaced by `rpc:<to>`: the replay peer answers
    /// by position, and the host numbers its requests in the order it sends them.
    fn renumbered(line: &str, to: u32) -> String {
        let (prefix, text) = line.split_at(2);
        let id = Message::parse(text.as_bytes())
            .unwrap()
            .field("id")
            .unwrap()
            .get()
            .to_owned();
        assert_eq!(text.matches(&id).count(), 1, "{line}");
        format!("{prefix}{}", text.replace(&id, &format!("\"rpc:{to}\"")))
    }

    /// The request and the reply of `id` (`"rpc:<n>"`) in [`STOP`], renumbered `to`, each with
    /// `edit` applied.
    fn exchange(id: u32, to: u32, edit: impl Fn(&str) -> String) -> [String; 2] {
        let id = format!("\"rpc:{id}\"");
        ["> ", "< "].map(|prefix| renumbered(&edit(line_with(STOP, prefix, &id)), to))
    }

    /// What the peer is to receive and answer: the greeting, the open and the safe plan of
    /// [`STOP`]; its `main.off` as the call `c1`; the advance of [`PASS`]'s first wait with its
    /// instant made 1 ms, and [`STOP`]'s ready mark before its answer; then [`STOP`]'s end safing
    /// (`device.safe`, the confirming read as the call `c2` with its value at 1 ms),
    /// `device.close` and `shutdown`. No second advance: the signals end the second wait before
    /// it is sent.
    fn script() -> String {
        let same = |line: &str| line.to_owned();
        let mut lines = vec![STOP.lines().next().unwrap().to_owned()];
        for id in 1..=3 {
            lines.extend(exchange(id, id, same));
        }
        lines.extend(exchange(8, 4, |line| line.replace("\"c5\"", "\"c1\"")));
        let advance = PASS
            .lines()
            .find(|line| line.starts_with("> ") && line.contains("sim.advance"))
            .unwrap();
        let id = Message::parse(&advance.as_bytes()[2..])
            .unwrap()
            .field("id")
            .unwrap()
            .get()
            .to_owned();
        let at = |line: &str| renumbered(&line.replace("100000000", "1000000"), 5);
        lines.push(at(advance));
        lines.push(line_with(STOP, "< ", "EXAMPLE_CONTROL_READY").to_owned());
        lines.push(at(line_with(PASS, "< ", &id)));
        lines.extend(exchange(9, 6, same));
        lines.extend(exchange(10, 7, |line| {
            line.replace("\"c6\"", "\"c2\"")
                .replace("[0,0]", "[1000000,1000000]")
        }));
        lines.extend(exchange(11, 8, same));
        lines.extend(exchange(12, 9, same));
        lines.join("\n") + "\n"
    }

    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    /// The host's error stream. When the link says the ready mark: a person's pause of the debug
    /// run (with the token of its latest report) and then a stop, given once.
    struct Inject {
        bridge: Arc<RunBridge>,
        bytes: Vec<u8>,
        given: bool,
    }
    impl Write for Inject {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            if !self.given && self.bytes.windows(READY.len()).any(|bytes| bytes == READY) {
                self.given = true;
                let mut cx = Context::from_waker(Waker::noop());
                let mut token = None;
                while let Poll::Ready(update) = self.bridge.poll_output(true, &mut cx) {
                    if let Update::Debug(report) = update {
                        token = Some(report.token);
                    }
                }
                let pause = c::DebugControl {
                    run: self.bridge.identity().unwrap().run,
                    token: token.unwrap(),
                    operation: Known::Known(c::DebugOperation::Pause),
                    breakpoints: None,
                };
                self.bridge
                    .request_debug(hbs_rpc::Id::String("pause".to_owned()), pause)
                    .unwrap();
                self.bridge.signal(Signal::Stop);
            }
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A person's pause and a stop given while the advance of the first wait is outstanding take
    /// effect at that wait's end (1 ms), where the simulator is, before anything more is sent.
    /// The run ends complete with the stopped run's 2. The peer got no second advance: the end
    /// safing came after the first. The record holds the first wait done ([0, 1 ms]), the pause
    /// and the stop at 1 ms, and the end safing's confirming read at 1 ms on the engine's clock
    /// and in the twin's value. The slips: a signal applied while the advance is outstanding, or
    /// before its answer reached the engine (the pause withdraws the wait at 0 and the answer
    /// is refused: the run ends as an internal error; or the stop lands at 0, a wait behind the
    /// simulator), the signals kept past the next wait's start (a second advance the script does
    /// not hold), a signal lost (no pause or no stop line) or applied twice.
    #[test]
    fn a_pause_and_a_stop_under_an_advance_take_effect_at_its_end() {
        if supervised(
            "session::deferred::a_pause_and_a_stop_under_an_advance_take_effect_at_its_end",
        ) {
            return;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let case = std::env::current_dir().unwrap();
        let install = case.join("install");
        let project = case.join("project");
        // The script's greeting names the type-set digest of the frozen std supply, as the
        // scripts of `console::tests::flow` do.
        copy_tree(
            &root.join("fixtures/s4/frozen-product/packs"),
            &install.join("packs"),
        );
        copy_tree(&root.join("fixtures/s1/project"), &project);
        fs::write(project.join("tests/waits.hbt"), WAITS).unwrap();
        let sim = install.join("hbs-sim.exe");
        fs::copy(replay_peer(), &sim).unwrap();
        let script = script();
        fs::write(script_path(&sim), &script).unwrap();
        let bridge = Arc::new(RunBridge::configured(Some((Vec::new(), false))));
        let mut err = Inject {
            bridge: bridge.clone(),
            bytes: Vec::new(),
            given: false,
        };
        let request = RunRequest {
            tests: vec![InputRef {
                path: project.join("tests/waits.hbt"),
                expected: None,
            }],
            dut: InputRef {
                path: project.join("duts/board_a.dut.toml"),
                expected: None,
            },
            target: hbs_engine::RunTarget::Simulated,
            out: case.join("runs"),
            selection: hbs_plan::Selection::default(),
            images: Vec::new(),
            require: None,
            expected: None,
            suite: None,
        };
        let result = crate::run::run_observed(
            &request,
            &Install::beside(&install.join("hbs.exe")).with_user_packs(case.join("user-packs")),
            &HostLimits::PRODUCT,
            "fixture",
            &mut io::sink(),
            &mut err,
            Some(bridge.clone()),
        );
        let said = String::from_utf8_lossy(&err.bytes).into_owned();
        assert!(
            matches!(result, Ok(ExitCode::Errored)),
            "{result:?}: {said}"
        );
        assert!(err.given, "the ready mark was not said: {said}");
        let journal = fs::read_to_string(journal_path(&sim)).unwrap();
        let sent: Vec<String> = journal
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| mask_transcript_line(line).unwrap())
            .collect();
        let expected: Vec<&str> = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect();
        assert_eq!(sent, expected, "{said}");
        let folder = bridge.identity().unwrap().directory;
        let events: Vec<EventBody> = hbs_run_store::read_run(Path::new(&folder))
            .unwrap()
            .events
            .into_iter()
            .map(|event| event.body)
            .collect();
        assert!(
            matches!(events.last(), Some(EventBody::Tail)),
            "{events:#?}"
        );
        let waits: Vec<TimeSpan> = events
            .iter()
            .filter_map(|event| match event {
                EventBody::Wait(wait) => Some(wait.t),
                _ => None,
            })
            .collect();
        assert_eq!(
            waits,
            [TimeSpan {
                start: Nanos(0),
                end: FIRST_END
            }],
            "{events:#?}"
        );
        let pauses: Vec<(PauseAction, Nanos)> = events
            .iter()
            .filter_map(|event| match event {
                EventBody::Pause(pause) => Some((pause.action, pause.at)),
                _ => None,
            })
            .collect();
        assert_eq!(
            pauses.first(),
            Some(&(PauseAction::Paused, FIRST_END)),
            "{events:#?}"
        );
        assert!(pauses.iter().all(|(_, at)| *at == FIRST_END), "{events:#?}");
        let stops: Vec<(StopKind, Nanos)> = events
            .iter()
            .filter_map(|event| match event {
                EventBody::Stop(stop) => Some((stop.kind, stop.at)),
                _ => None,
            })
            .collect();
        assert_eq!(stops, [(StopKind::Stop, FIRST_END)], "{events:#?}");
        // The engine's interval of each confirming read, and the instants its values carry.
        let confirms = events
            .iter()
            .filter_map(|event| match event {
                EventBody::Read(read) if read.cause == ReadCause::SafeConfirm => Some((
                    read.t,
                    read.values.iter().map(|value| value.t).collect::<Vec<_>>(),
                )),
                _ => None,
            })
            .collect::<Vec<_>>();
        let at = TimeInterval {
            earliest: Some(FIRST_END),
            latest: FIRST_END,
        };
        assert_eq!(
            confirms,
            [(
                Some(TimeSpan {
                    start: FIRST_END,
                    end: FIRST_END
                }),
                vec![at]
            )],
            "{events:#?}"
        );
    }
}

#[cfg(test)]
#[path = "fixtures/stall_tests.rs"]
mod stall_tests;

#[cfg(test)]
#[path = "fixtures/reap_tests.rs"]
mod reap_tests;
