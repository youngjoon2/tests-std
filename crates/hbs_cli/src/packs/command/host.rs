//! The host of a run's code commands (contract 39, `hbs_cli.md` "5단계 계약 39 · 코드 명령"): one
//! for a bench run and a simulation run (FR judgment D-8, FX-CLI5). It runs the program a run
//! admitted for each command as argv, keeps one connection per pack (`hbs_link`'s
//! [`PackProcess`], which owns the process tree) and starts the pack's next invocation on it,
//! and carries what the engine and the process say to each other: a callback becomes the
//! engine's input, bound against the run's roles; the engine's answer goes back to the process;
//! the values of device callbacks are kept, up to [`EVIDENCE_MAX`], as the evidence a measured
//! output is held against; an output of a lower origin is stamped on the run's clock.
//!
//! What bounds one invocation is the run's ([`Bound`]): on a bench the deadline the engine gave
//! its launch, on the engine's clock, which runs in real time; in a simulation [`PROCESS_LIMIT`]
//! of real time, since the virtual clock does not move while a process does not answer.
//!
//! The host writes nothing itself: what a process says, and why one was ended, come back as
//! lines for the caller's error stream ([`Woke::said`]), which each run writes as it writes the
//! rest of its console.

use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use futures::future::BoxFuture;
use hbs_catalog::{CommandId, CommandKind, CommandLookup, Registry};
use hbs_engine::command::{self, Answer, Effect, Invocation, Launch, Terminal};
use hbs_engine::{CallReply, Input, Observed, UnknownCause};
use hbs_link::command::{CompletionError, Fault, PackProcess, PackProgram, ProcessEvent};
use hbs_schema::{ClockName, Detail, Name, Nanos, TypeId, TypeName};
use hbs_wire::command::CALLBACK_REFUSED_COMPUTED;
use hbs_wire::device::{Body, ErrorKind};

use super::{Program, values};
use crate::text::millis;

/// The real time one invocation of a code command may take in a simulation run, from its launch
/// to its end: the time a bench gives it, the engine's call deadline [`crate::CALL_DEADLINE_MS`]
/// (the `deadline_ms` the process is told), here on the real clock. A code constant, no option.
pub(crate) const PROCESS_LIMIT: Duration = Duration::from_millis(crate::CALL_DEADLINE_MS);

/// How many values of device callbacks one invocation keeps as the evidence its measured
/// outputs are held against.
const EVIDENCE_MAX: usize = 1024;

/// Whether the code command `id` may run in a simulation run: its declaration, the one the plan
/// bound, says `sim = "host_only"` (design 5, judgment D-8). Any other is `cannot-simulate`, and
/// the host does not admit it (`hbs_plan::preflight` refuses it on its line).
pub(crate) fn runs_in_simulation(registry: &Registry, id: &CommandId) -> bool {
    matches!(
        registry.command(&id.name),
        CommandLookup::Found(def)
            if def.id == *id && matches!(def.kind, CommandKind::Code { host_only: true, .. })
    )
}

/// What bounds one invocation of a run's code command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bound {
    /// The deadline the engine gave its launch, on the run's clock: a bench run, whose clock is
    /// the engine's and runs in real time. Past it the host gives the engine the invocation's
    /// end ([`Host::expire`]); the engine, past its own deadline, ends the invocation and
    /// cancels it, which retires its process. A callback the process is still owed is answered
    /// before that.
    Deadline,
    /// This much real time from its launch: a simulation run, whose virtual clock does not move
    /// while a process does not answer. Past it the host ends the process and gives the engine
    /// the end, its reason the limit.
    RealTime(Duration),
}

/// The open connection of one pack.
struct Peer {
    pack: TypeName,
    program: PackProgram,
    process: PackProcess,
}

/// The invocation the engine waits for.
struct Active {
    launch: Launch,
    /// The values the device callbacks of this invocation gave, but those the engine says prove
    /// nothing.
    evidence: Vec<Observed>,
    /// Under [`Bound::RealTime`], the real instant past which the process is ended.
    due: Option<Instant>,
}

/// What woke the host.
pub(crate) enum Wake {
    Opened(Invocation, Result<PackProcess, Fault>),
    Peer(TypeName, ProcessEvent),
}

/// What a wake or an expiry gives its caller.
#[derive(Default)]
pub(crate) struct Woke {
    /// The engine's input: a callback of the running invocation, or that invocation's end.
    pub(crate) input: Option<Input>,
    /// Lines for the run's error stream, in order: what a process said, each line after its
    /// pack (`<팩>: <글>`), or why a process was ended.
    pub(crate) said: Vec<String>,
}

impl Woke {
    fn input(input: Input) -> Woke {
        Woke {
            input: Some(input),
            said: Vec::new(),
        }
    }
}

/// What a process of `pack` said, one line of the run's error stream per line, after its pack.
fn said(pack: &TypeName, text: &str) -> Vec<String> {
    text.lines()
        .map(|line| format!("{}: {line}", pack.as_str()))
        .collect()
}

/// The code command processes of one run, or of one round of an interactive bench.
pub(crate) struct Host {
    programs: Vec<Program>,
    bound: Bound,
    /// The run's clock: the one an output below a measurement is stamped on.
    clock: ClockName,
    peers: Vec<Peer>,
    active: Option<Active>,
    opening: Option<(Invocation, BoxFuture<'static, Result<PackProcess, Fault>>)>,
    /// Processes whose stdin was closed while the run goes on (a final refusal, a new program of
    /// the same pack): reaped by [`Host::reap_closed`] or [`Host::finish`].
    closing: Vec<PackProcess>,
}

impl Host {
    /// The host of the programs the run admitted, each invocation bounded by `bound`, its
    /// outputs below a measurement stamped on the run's `clock`.
    pub(crate) fn new(programs: Vec<Program>, bound: Bound, clock: ClockName) -> Host {
        Host {
            programs,
            bound,
            clock,
            peers: Vec::new(),
            active: None,
            opening: None,
            closing: Vec::new(),
        }
    }

    /// Whether an invocation runs, so that the engine waits for its process.
    pub(crate) fn active(&self) -> bool {
        self.active.is_some()
    }

    /// Under [`Bound::Deadline`], the deadline of the running invocation on the run's clock.
    pub(crate) fn deadline(&self) -> Option<Nanos> {
        match self.bound {
            Bound::Deadline => self.active.as_ref().map(|active| active.launch.deadline),
            Bound::RealTime(_) => None,
        }
    }

    /// Under [`Bound::RealTime`], the real instant past which the running invocation's process
    /// is ended.
    pub(crate) fn due(&self) -> Option<Instant> {
        self.active.as_ref().and_then(|active| active.due)
    }

    /// Carries out one command effect of the engine. `Some` is the input the engine is given
    /// when it could not be carried out: the invocation ends, its outcome not known (`io`). A
    /// final refusal ends the callback's parent; the engine needs no word of how it went.
    pub(crate) fn effect(&mut self, effect: Effect, now: Nanos) -> Option<Input> {
        let (invocation, result) = match effect {
            Effect::Launch(launch) => (launch.invocation, self.start(launch, now)),
            Effect::Answer {
                invocation,
                ticket,
                answer,
            } => {
                let last = matches!(answer, Answer::Final(_));
                let result = self.answer(invocation, ticket, answer);
                if last {
                    return None;
                }
                (invocation, result)
            }
            Effect::Cancel(invocation) => {
                self.retire(invocation, true);
                return None;
            }
        };
        match result {
            Ok(()) => None,
            Err(detail) => Some(self.finished(
                invocation,
                values::lost(UnknownCause::Io, detail),
                true,
                now,
            )),
        }
    }

    /// The next thing a process or the opening of one gives.
    pub(crate) fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Wake> {
        if let Some((id, open)) = &mut self.opening
            && let Poll::Ready(result) = open.as_mut().poll(cx)
        {
            let id = *id;
            self.opening = None;
            return Poll::Ready(Wake::Opened(id, result));
        }
        for peer in &mut self.peers {
            if let Poll::Ready(event) = peer.process.poll(cx) {
                return Poll::Ready(Wake::Peer(peer.pack.clone(), event));
            }
        }
        Poll::Pending
    }

    /// What `wake` means at the instant `now` of the run's clock. A callback is bound against
    /// the run's roles (`role_type` gives the type of a role the run opened); a measured output
    /// is held against the callbacks' values, and an output of a lower origin is stamped `now`.
    pub(crate) fn wake<'r>(
        &mut self,
        wake: Wake,
        now: Nanos,
        registry: &Registry,
        role_type: impl Fn(&Name) -> Option<&'r TypeId>,
    ) -> Woke {
        match wake {
            Wake::Opened(id, process) => {
                if !self.waits_for(id) {
                    // A late opening: the invocation ended meanwhile; dropping it ends the tree.
                    return Woke::default();
                }
                match process
                    .map_err(|fault| fault.detail)
                    .and_then(|process| self.opened(id, process, now))
                {
                    Ok(()) => Woke::default(),
                    Err(detail) => Woke::input(self.finished(
                        id,
                        values::lost(UnknownCause::Io, detail),
                        true,
                        now,
                    )),
                }
            }
            Wake::Peer(pack, ProcessEvent::Diagnostic(text)) => Woke {
                input: None,
                said: said(&pack, &text),
            },
            Wake::Peer(pack, ProcessEvent::Detail(fault)) => Woke {
                input: None,
                said: said(&pack, &fault.detail),
            },
            Wake::Peer(pack, ProcessEvent::Closed(Fault { detail, .. })) => {
                self.peers.retain(|peer| peer.pack != pack);
                let Some(id) = self
                    .active
                    .as_ref()
                    .filter(|active| active.launch.pack == pack)
                    .map(|active| active.launch.invocation)
                else {
                    return Woke::default();
                };
                Woke::input(self.finished(
                    id,
                    values::lost(UnknownCause::ReplyLost, detail),
                    true,
                    now,
                ))
            }
            Wake::Peer(pack, ProcessEvent::Callback(request)) => {
                let Some(active) = self.active.as_ref().filter(|active| {
                    active.launch.invocation == request.invocation && active.launch.pack == pack
                }) else {
                    // The connection's exchange takes a callback only under the command it
                    // runs, so this one has no parent the engine waits for: it is refused as
                    // under a closed parent. A refusal that cannot be written is said; the
                    // connection that failed ends as `Closed`.
                    let mut woke = Woke::default();
                    if let Some(peer) = self.peers.iter_mut().find(|peer| peer.pack == pack)
                        && let Err(detail) = peer.process.answer(
                            request.invocation,
                            request.ticket,
                            Err((ErrorKind::Rejected, "parent_closed")),
                        )
                    {
                        woke.said
                            .push(format!("{}: {}", pack.as_str(), detail.detail));
                    }
                    return woke;
                };
                // A computed command reaches no device (ADR 0059): the host refuses each of its
                // callbacks itself with the contract's word, before any binding; nothing reaches
                // the engine, the guard or a device, and the call goes on waiting for its result
                // (`hbs_wire.md`, "P2-C", rule 3).
                let computed = matches!(
                    registry.command(&active.launch.command.name),
                    CommandLookup::Found(def)
                        if def.id == active.launch.command && hbs_catalog::is_computed(def)
                );
                let result = if computed {
                    Err(None)
                } else {
                    values::callback(request.body, &active.launch, registry, role_type)
                        .map_err(Some)
                };
                match result {
                    Ok(body) => Woke::input(Input::Command(Box::new(command::Input::Callback {
                        invocation: request.invocation,
                        ticket: request.ticket,
                        body,
                        now,
                    }))),
                    Err(detail) => {
                        let refused = match detail {
                            Some(detail) => Answer::Rejected(Detail {
                                kind: "rejected".to_owned(),
                                text: Some(detail),
                            }),
                            None => Answer::RefusedComputed,
                        };
                        match self.answer(request.invocation, request.ticket, refused) {
                            Ok(()) => Woke::default(),
                            Err(detail) => Woke::input(self.finished(
                                request.invocation,
                                values::lost(UnknownCause::Io, detail),
                                true,
                                now,
                            )),
                        }
                    }
                }
            }
            // Only the process of a Python or CSV test gives these (`packs::program`).
            Wake::Peer(_, ProcessEvent::Outlined { .. } | ProcessEvent::Ended { .. }) => {
                Woke::default()
            }
            Wake::Peer(pack, ProcessEvent::Finished { invocation, result }) => {
                let Some(active) = self.active.as_ref().filter(|active| {
                    active.launch.invocation == invocation && active.launch.pack == pack
                }) else {
                    return Woke::default();
                };
                let (reply, close) = match result {
                    Ok((done, raw)) => match values::finished_on(
                        &active.launch,
                        done,
                        registry,
                        &active.evidence,
                        now,
                        self.clock,
                    ) {
                        Ok(reply) => (reply, false),
                        Err(error) => (
                            values::lost(
                                UnknownCause::NotUnderstood,
                                format!("{}: {raw}", error.detail),
                            ),
                            true,
                        ),
                    },
                    Err(CompletionError::Remote(kind, raw)) => {
                        let detail = Detail {
                            kind: kind.as_str().to_owned(),
                            text: Some(raw),
                        };
                        let reply = match kind {
                            ErrorKind::NotSent => CallReply::NotSent { detail },
                            ErrorKind::Rejected
                            | ErrorKind::OutOfRange
                            | ErrorKind::Unsupported => CallReply::AdapterRejected { detail },
                            ErrorKind::Io | ErrorKind::OutcomeUnknown => CallReply::Unknown {
                                cause: UnknownCause::AdapterSaidUnknown,
                                detail,
                            },
                        };
                        (reply, false)
                    }
                    Err(CompletionError::Malformed(raw)) => {
                        (values::lost(UnknownCause::NotUnderstood, raw), true)
                    }
                    Err(CompletionError::Lost(fault)) => {
                        (values::lost(UnknownCause::ReplyLost, fault.detail), true)
                    }
                };
                Woke::input(self.finished(invocation, reply, close, now))
            }
        }
    }

    /// The running invocation past its bound ([`Host::deadline`] or [`Host::due`]); `None`
    /// when none runs.
    /// - [`Bound::Deadline`]: the engine is given the invocation's end at `now`, past its own
    ///   deadline. The process is not retired here: the engine answers a callback it still owes
    ///   and cancels the invocation, and that cancel retires it.
    /// - [`Bound::RealTime`]: the process is ended (the opening dropped, the connection closed
    ///   and dropped, which ends the process tree it owns), a line says so, and the engine is
    ///   told the outcome is not known by the deadline, with the limit as the reason the record
    ///   keeps. Whatever the process writes after the limit is not taken.
    pub(crate) fn expire(&mut self, now: Nanos) -> Option<Woke> {
        let limit = match self.bound {
            Bound::Deadline => {
                let invocation = self.active.as_ref()?.launch.invocation;
                return Some(Woke::input(Input::Command(Box::new(
                    command::Input::Finished {
                        invocation,
                        reply: values::lost(
                            UnknownCause::Deadline,
                            "command deadline elapsed".into(),
                        ),
                        now,
                    },
                ))));
            }
            Bound::RealTime(limit) => millis(limit),
        };
        let active = self.active.take()?;
        self.opening = None;
        if let Some(index) = self
            .peers
            .iter()
            .position(|peer| peer.pack == active.launch.pack)
        {
            let mut ended = self.peers.remove(index).process;
            ended.close();
            drop(ended);
        }
        Some(Woke {
            input: Some(Input::Command(Box::new(command::Input::Finished {
                invocation: active.launch.invocation,
                reply: values::lost(
                    UnknownCause::Deadline,
                    format!(
                        "the command process did not end within {limit} of real time and was ended"
                    ),
                ),
                now,
            }))),
            said: vec![crate::console_format!(
                "hbs: {}: the command process did not end within {limit} of real time and was ended",
                "hbs: {}: 명령 프로세스가 실제 시간 {limit} 안에 끝나지 않아 끝냈다",
                active.launch.command.as_text()
            )],
        })
    }

    /// The processes whose stdin was closed while the run went on, each awaited up to `reap`;
    /// one that has not exited by then is ended with its tree. The bench does this at the end of
    /// each round.
    pub(crate) fn reap_closed(&mut self, reap: Duration) {
        for process in self.closing.drain(..) {
            process.reap_closed(reap);
        }
    }

    /// The end of a simulation run: every process's stdin closed, each awaited up to `reap`; one
    /// that has not exited by then is ended with its tree when its connection is dropped.
    pub(crate) fn finish(mut self, reap: Duration) {
        self.opening = None;
        for mut peer in self.peers.drain(..) {
            peer.process.close();
            peer.process.reap_closed(reap);
        }
        self.reap_closed(reap);
    }

    fn waits_for(&self, id: Invocation) -> bool {
        self.active
            .as_ref()
            .is_some_and(|active| active.launch.invocation == id)
    }

    /// The program of `launch` started: on its pack's open connection when the program is the
    /// same, else on a new one (its opening polled by [`Host::poll`]). Two processes of one
    /// pack never run together.
    fn start(&mut self, launch: Launch, now: Nanos) -> Result<(), String> {
        if self.active.is_some() {
            return Err("another command is already active".into());
        }
        let program = self
            .programs
            .iter()
            .find(|program| program.pack == launch.pack && program.command == launch.command)
            .ok_or("command has no admitted program")?
            .launch
            .clone();
        let run = values::run(&launch, now).map_err(|fault| fault.detail)?;
        let due = match self.bound {
            Bound::Deadline => None,
            Bound::RealTime(limit) => Some(
                Instant::now()
                    .checked_add(limit)
                    .ok_or("the command's real-time limit is not representable")?,
            ),
        };
        let invocation = launch.invocation;
        let pack = launch.pack.clone();
        self.active = Some(Active {
            launch,
            evidence: Vec::new(),
            due,
        });
        if let Some(index) = self.peers.iter().position(|peer| peer.pack == pack) {
            if self.peers[index].program == program {
                return self.peers[index]
                    .process
                    .start(invocation, &run)
                    .map_err(|fault| fault.detail);
            }
            // A new executable declaration of the same pack gets a fresh connection.
            let mut old = self.peers.remove(index).process;
            old.close();
            self.closing.push(old);
        }
        self.opening = Some((invocation, Box::pin(PackProcess::open(program))));
        Ok(())
    }

    /// A process opened for the invocation `id`: its command is started on it.
    fn opened(
        &mut self,
        id: Invocation,
        mut process: PackProcess,
        now: Nanos,
    ) -> Result<(), String> {
        let active = self
            .active
            .as_ref()
            .filter(|active| active.launch.invocation == id)
            .ok_or("late command initialization")?;
        let program = self
            .programs
            .iter()
            .find(|program| {
                program.command == active.launch.command && program.pack == active.launch.pack
            })
            .ok_or("command declaration expired")?;
        let run = values::run(&active.launch, now).map_err(|fault| fault.detail)?;
        process.start(id, &run).map_err(|fault| fault.detail)?;
        self.peers.push(Peer {
            pack: program.pack.clone(),
            program: program.launch.clone(),
            process,
        });
        Ok(())
    }

    /// The engine's answer to the callback `ticket` of `invocation`, written to its process. A
    /// final refusal closes that connection; the process is reaped with the closed ones.
    fn answer(
        &mut self,
        invocation: Invocation,
        ticket: u64,
        answer: Answer,
    ) -> Result<(), String> {
        let active = self
            .active
            .as_mut()
            .filter(|active| active.launch.invocation == invocation)
            .ok_or("command callback is closed")?;
        let index = self
            .peers
            .iter()
            .position(|peer| peer.pack == active.launch.pack)
            .ok_or("command process is closed")?;
        let body = match answer {
            Answer::Final(terminal) => {
                let (kind, why) = match &terminal {
                    Terminal::IdentityMismatch => (ErrorKind::Rejected, "identity_mismatch"),
                    Terminal::NotSent(detail) => (ErrorKind::NotSent, detail.kind.as_str()),
                    Terminal::Unknown(detail) => (ErrorKind::OutcomeUnknown, detail.kind.as_str()),
                };
                let result = self.peers[index]
                    .process
                    .answer(invocation, ticket, Err((kind, why)))
                    .map_err(|fault| fault.detail);
                // Detach this parent before the next event can be dispatched: its accepted
                // refusal drains while the run goes on (on a bench, with equipment safing).
                let mut process = self.peers.swap_remove(index).process;
                process.close();
                self.closing.push(process);
                return result;
            }
            Answer::Empty => hbs_wire::device::Empty {}
                .encode()
                .map_err(|error| format!("{error:?}"))?,
            Answer::Rejected(detail) => {
                return self.peers[index]
                    .process
                    .answer(invocation, ticket, Err((ErrorKind::Rejected, &detail.kind)))
                    .map_err(|fault| fault.detail);
            }
            // A computed command's callback (ADR 0059): refused with the contract's word,
            // whether the host saw it first or the engine did.
            Answer::RefusedComputed => {
                return self.peers[index]
                    .process
                    .answer(
                        invocation,
                        ticket,
                        Err((ErrorKind::Rejected, CALLBACK_REFUSED_COMPUTED)),
                    )
                    .map_err(|fault| fault.detail);
            }
            Answer::Invoked { reply, lost } => {
                let failure = match &reply {
                    CallReply::NotSent { detail } => Some((ErrorKind::NotSent, detail)),
                    CallReply::Unknown { detail, .. } => Some((ErrorKind::OutcomeUnknown, detail)),
                    CallReply::AdapterRejected { detail } => Some((ErrorKind::Rejected, detail)),
                    _ => None,
                };
                if let Some((kind, detail)) = failure {
                    return self.peers[index]
                        .process
                        .answer(
                            invocation,
                            ticket,
                            Err((kind, detail.text.as_deref().unwrap_or(&detail.kind))),
                        )
                        .map_err(|fault| fault.detail);
                }
                // An aggregate that lost samples is no evidence of a measured output.
                if let Some(values) = reply.values().filter(|_| !lost) {
                    if active.evidence.len().saturating_add(values.len()) > EVIDENCE_MAX {
                        return Err("command observation evidence limit".into());
                    }
                    active.evidence.extend(values.iter().cloned());
                }
                values::invoked(&reply)
                    .map_err(|fault| fault.detail)?
                    .encode()
                    .map_err(|error| format!("{error:?}"))?
            }
        };
        self.peers[index]
            .process
            .answer(invocation, ticket, Ok(&body))
            .map_err(|fault| fault.detail)
    }

    /// The input that ends `invocation` with `reply`; the invocation is retired, its pack's
    /// connection closed when `close`.
    fn finished(
        &mut self,
        invocation: Invocation,
        reply: CallReply,
        close: bool,
        now: Nanos,
    ) -> Input {
        self.retire(invocation, close);
        Input::Command(Box::new(command::Input::Finished {
            invocation,
            reply,
            now,
        }))
    }

    /// `id` no longer runs: its opening is dropped, and its pack's connection closed and dropped
    /// when `close` (which ends the process tree the connection owns).
    fn retire(&mut self, id: Invocation, close: bool) {
        if !self.waits_for(id) {
            return;
        }
        let Some(active) = self.active.take() else {
            return;
        };
        self.opening = None;
        if close {
            self.peers.retain_mut(|peer| {
                if peer.pack == active.launch.pack {
                    peer.process.close();
                    false
                } else {
                    true
                }
            });
        }
    }
}
