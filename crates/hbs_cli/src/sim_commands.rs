//! The code commands of a simulation run (FR judgment D-8, `hbs_cli.md` "시뮬레이션 실행의
//! `host_only` 코드 명령"). The run admits a command that declares `sim = "host_only"` by the
//! bench's rule (`packs::command::selected`: a pack the person permitted on this PC); this module
//! runs its process as the bench does (argv, one connection per pack, `hbs_link`'s
//! [`PackProcess`]) and carries what the engine and the process say to each other. The session
//! (`session.rs`) waits for the process only while the engine waits for it: a callback `Invoke`
//! becomes the engine's guarded `Call` to the twin and a callback `Wait` the engine's virtual
//! wait, both through the session's exchanges with the simulator.
//!
//! One invocation may take [`PROCESS_LIMIT`] of real time from its launch. The simulation's
//! clock is virtual and does not move while a process does not answer, so the real clock bounds
//! it: past the limit the process is ended and the engine is told the command's outcome is not
//! known, for that reason, which the record keeps on the line.

use std::io::Write;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use futures::future::BoxFuture;
use hbs_catalog::{CommandId, CommandKind, CommandLookup, Registry};
use hbs_engine::command::{self, Answer, Effect, Invocation, Launch, Terminal};
use hbs_engine::{CallReply, Input, Observed, UnknownCause};
use hbs_link::command::{CompletionError, PackProcess, PackProgram, ProcessEvent};
use hbs_plan::PlanRole;
use hbs_schema::{ClockName, Detail, Name, Nanos, TypeName};
use hbs_wire::device::{Body, ErrorKind};

use crate::packs::command::{Program, values};
use crate::text::{millis, say};

/// The real time one invocation of a code command may take in a simulation run, from its launch
/// to its end: the time a bench gives it, the engine's call deadline [`crate::CALL_DEADLINE_MS`]
/// (the `deadline_ms` the process is told), here on the real clock. A code constant, no option.
pub(crate) const PROCESS_LIMIT: Duration = Duration::from_millis(crate::CALL_DEADLINE_MS);

/// How many values of device callbacks one invocation keeps as the evidence its measured
/// outputs are held against: the bound of the bench's host.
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

/// The open connection of one pack.
struct Peer {
    pack: TypeName,
    program: PackProgram,
    process: PackProcess,
}

/// The invocation the engine waits for.
struct Active {
    launch: Launch,
    /// The values the device callbacks of this invocation gave.
    evidence: Vec<Observed>,
    /// The real instant past which the process is ended ([`PROCESS_LIMIT`] after the launch).
    due: Instant,
}

/// What woke the host.
pub(crate) enum Wake {
    Opened(Invocation, Result<PackProcess, String>),
    Peer(TypeName, ProcessEvent),
}

/// The code command processes of one simulation session.
pub(crate) struct Host {
    programs: Vec<Program>,
    limit: Duration,
    peers: Vec<Peer>,
    active: Option<Active>,
    opening: Option<(Invocation, BoxFuture<'static, Result<PackProcess, String>>)>,
    /// Processes that were given a final refusal: their stdin is closed and they are reaped at
    /// the end of the session.
    closing: Vec<PackProcess>,
}

impl Host {
    /// The host of the programs the run admitted, each invocation bounded by `limit`.
    pub(crate) fn new(programs: Vec<Program>, limit: Duration) -> Host {
        Host {
            programs,
            limit,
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

    /// The real instant past which the running invocation's process is ended.
    pub(crate) fn due(&self) -> Option<Instant> {
        self.active.as_ref().map(|active| active.due)
    }

    /// Carries out one command effect of the engine. `Some` is the input the engine is given
    /// when it could not be carried out: the invocation ends, its outcome not known (`io`).
    pub(crate) fn effect(&mut self, effect: Effect, now: Nanos) -> Option<Input> {
        let (invocation, result) = match effect {
            Effect::Launch(launch) => (launch.invocation, self.start(launch, now)),
            Effect::Answer {
                invocation,
                ticket,
                answer,
            } => {
                // A final refusal ends the callback's parent; the engine needs no word of how
                // it went (the bench's rule).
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

    /// What `wake` means for the engine at the virtual instant `now`: `Some` is its input. A
    /// callback is bound against the plan's roles (`roles`); a measured output is held against
    /// the callbacks' values, and an output of a lower origin is stamped `now` on the run's
    /// `clock`. The process's own words go to `err`, each line after its pack.
    pub(crate) fn wake(
        &mut self,
        wake: Wake,
        now: Nanos,
        registry: &Registry,
        roles: &[PlanRole],
        clock: ClockName,
        err: &mut dyn Write,
    ) -> Option<Input> {
        match wake {
            Wake::Opened(id, process) => {
                if !self.waits_for(id) {
                    // A late opening: the invocation ended meanwhile; dropping it ends the tree.
                    return None;
                }
                match process.and_then(|process| self.opened(id, process, now)) {
                    Ok(()) => None,
                    Err(detail) => {
                        Some(self.finished(id, values::lost(UnknownCause::Io, detail), true, now))
                    }
                }
            }
            Wake::Peer(pack, ProcessEvent::Diagnostic(text) | ProcessEvent::Detail(text)) => {
                for line in text.lines() {
                    say(err, &format!("{}: {line}", pack.as_str()));
                }
                None
            }
            Wake::Peer(pack, ProcessEvent::Closed(detail)) => {
                self.peers.retain(|peer| peer.pack != pack);
                let id = self
                    .active
                    .as_ref()
                    .filter(|active| active.launch.pack == pack)?
                    .launch
                    .invocation;
                Some(self.finished(id, values::lost(UnknownCause::ReplyLost, detail), true, now))
            }
            Wake::Peer(pack, ProcessEvent::Callback(request)) => {
                let Some(active) = self.active.as_ref().filter(|active| {
                    active.launch.invocation == request.invocation && active.launch.pack == pack
                }) else {
                    // The connection's exchange takes a callback only under the command it
                    // runs, so this one has no parent the engine waits for: it is refused as
                    // under a closed parent. A refusal that cannot be written is said; the
                    // connection that failed ends as `Closed`.
                    if let Some(peer) = self.peers.iter_mut().find(|peer| peer.pack == pack)
                        && let Err(detail) = peer.process.answer(
                            request.invocation,
                            request.ticket,
                            Err((ErrorKind::Rejected, "parent_closed")),
                        )
                    {
                        say(err, &format!("{}: {detail}", pack.as_str()));
                    }
                    return None;
                };
                let role_type = |role: &Name| {
                    roles
                        .iter()
                        .find(|planned| planned.role == *role)
                        .map(|planned| &planned.type_id)
                };
                match values::callback(request.body, &active.launch, registry, role_type) {
                    Ok(body) => Some(Input::Command(Box::new(command::Input::Callback {
                        invocation: request.invocation,
                        ticket: request.ticket,
                        body,
                        now,
                    }))),
                    Err(detail) => {
                        let refused = Answer::Rejected(Detail {
                            kind: "rejected".to_owned(),
                            text: Some(detail),
                        });
                        match self.answer(request.invocation, request.ticket, refused) {
                            Ok(()) => None,
                            Err(detail) => Some(self.finished(
                                request.invocation,
                                values::lost(UnknownCause::Io, detail),
                                true,
                                now,
                            )),
                        }
                    }
                }
            }
            Wake::Peer(pack, ProcessEvent::Finished { invocation, result }) => {
                let active = self.active.as_ref().filter(|active| {
                    active.launch.invocation == invocation && active.launch.pack == pack
                })?;
                let (reply, close) = match result {
                    Ok((done, raw)) => match values::finished_on(
                        &active.launch,
                        done,
                        registry,
                        &active.evidence,
                        now,
                        clock,
                    ) {
                        Ok(reply) => (reply, false),
                        Err(error) => (
                            values::lost(UnknownCause::NotUnderstood, format!("{error}: {raw}")),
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
                    Err(CompletionError::Lost(detail)) => {
                        (values::lost(UnknownCause::ReplyLost, detail), true)
                    }
                };
                Some(self.finished(invocation, reply, close, now))
            }
        }
    }

    /// The running invocation past its real-time limit: its process is ended (the opening
    /// dropped, the connection closed and dropped, which ends the process tree it owns), the
    /// console says so on `err`, and the engine is told the outcome is not known by the
    /// deadline, with the limit as the reason the record keeps.
    pub(crate) fn expire(&mut self, now: Nanos, err: &mut dyn Write) -> Option<Input> {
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
        let limit = millis(self.limit);
        say(
            err,
            &crate::console_format!(
                "hbs: {}: the command process did not end within {limit} of real time and was ended",
                "hbs: {}: 명령 프로세스가 실제 시간 {limit} 안에 끝나지 않아 끝냈다",
                active.launch.command.as_text()
            ),
        );
        Some(Input::Command(Box::new(command::Input::Finished {
            invocation: active.launch.invocation,
            reply: values::lost(
                UnknownCause::Deadline,
                format!(
                    "the command process did not end within {limit} of real time and was ended"
                ),
            ),
            now,
        })))
    }

    /// The end of the session: every process's stdin closed, each awaited up to `reap`; one
    /// that has not exited by then is ended with its tree when its connection is dropped.
    pub(crate) fn finish(mut self, reap: Duration) {
        self.opening = None;
        for mut peer in self.peers.drain(..) {
            peer.process.close();
            peer.process.reap_closed(reap);
        }
        for process in self.closing.drain(..) {
            process.reap_closed(reap);
        }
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
        let run = values::run(&launch, now)?;
        let due = Instant::now()
            .checked_add(self.limit)
            .ok_or("the command's real-time limit is not representable")?;
        let invocation = launch.invocation;
        let pack = launch.pack.clone();
        self.active = Some(Active {
            launch,
            evidence: Vec::new(),
            due,
        });
        if let Some(index) = self.peers.iter().position(|peer| peer.pack == pack) {
            if self.peers[index].program == program {
                return self.peers[index].process.start(invocation, &run);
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
        process.start(id, &values::run(&active.launch, now)?)?;
        self.peers.push(Peer {
            pack: program.pack.clone(),
            program: program.launch.clone(),
            process,
        });
        Ok(())
    }

    /// The engine's answer to the callback `ticket` of `invocation`, written to its process. A
    /// final refusal closes that connection; the process is reaped at the end of the session.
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
                    .answer(invocation, ticket, Err((kind, why)));
                let mut process = self.peers.swap_remove(index).process;
                process.close();
                self.closing.push(process);
                return result;
            }
            Answer::Empty => hbs_wire::device::Empty {}
                .encode()
                .map_err(|error| format!("{error:?}"))?,
            Answer::Rejected(detail) => {
                return self.peers[index].process.answer(
                    invocation,
                    ticket,
                    Err((ErrorKind::Rejected, &detail.kind)),
                );
            }
            Answer::Invoked(reply) => {
                let failure = match &reply {
                    CallReply::NotSent { detail } => Some((ErrorKind::NotSent, detail)),
                    CallReply::Unknown { detail, .. } => Some((ErrorKind::OutcomeUnknown, detail)),
                    CallReply::AdapterRejected { detail } => Some((ErrorKind::Rejected, detail)),
                    _ => None,
                };
                if let Some((kind, detail)) = failure {
                    return self.peers[index].process.answer(
                        invocation,
                        ticket,
                        Err((kind, detail.text.as_deref().unwrap_or(&detail.kind))),
                    );
                }
                if let CallReply::Done { values } = &reply {
                    if active.evidence.len().saturating_add(values.len()) > EVIDENCE_MAX {
                        return Err("command observation evidence limit".into());
                    }
                    active.evidence.extend(values.iter().cloned());
                }
                values::invoked(&reply)?
                    .encode()
                    .map_err(|error| format!("{error:?}"))?
            }
        };
        self.peers[index]
            .process
            .answer(invocation, ticket, Ok(&body))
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
