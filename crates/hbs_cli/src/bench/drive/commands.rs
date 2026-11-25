//! Code packs use an owned process tree, separate from equipment. The bench
//! loop polls its control and safety lanes while a pack starts, runs or waits.
use super::{CliError, Drive, Output, error};
use crate::packs::command::Program;
use crate::packs::command::values;
use futures::future::BoxFuture;
use hbs_engine::{
    CallReply, UnknownCause,
    command::{Answer, Effect, Input, Invocation, Launch},
};
use hbs_link::command::{PackProcess, ProcessEvent};
use hbs_schema::{Nanos, TypeName};
use hbs_wire::device::Body;
use std::task::{Context, Poll};
struct Peer {
    pack: TypeName,
    program: hbs_link::command::PackProgram,
    process: PackProcess,
}
struct Active {
    launch: Launch,
    evidence: Vec<hbs_engine::Observed>,
}
pub(in crate::bench) enum Wake {
    Opened(Invocation, Result<PackProcess, String>),
    Peer(TypeName, ProcessEvent),
}
pub(super) struct Host {
    programs: Vec<Program>,
    peers: Vec<Peer>,
    final_reply: Option<PackProcess>,
    active: Option<Active>,
    opening: Option<(Invocation, BoxFuture<'static, Result<PackProcess, String>>)>,
}
impl Host {
    pub(super) fn new(programs: Vec<Program>) -> Self {
        Self {
            programs,
            peers: Vec::new(),
            final_reply: None,
            active: None,
            opening: None,
        }
    }
    pub(super) fn deadline(&self) -> Option<Nanos> {
        self.active.as_ref().map(|a| a.launch.deadline)
    }
    pub(super) fn poll(&mut self, cx: &mut Context<'_>) -> Poll<Wake> {
        if let Some((id, open)) = &mut self.opening
            && let Poll::Ready(result) = open.as_mut().poll(cx)
        {
            let id = *id;
            self.opening = None;
            return Poll::Ready(Wake::Opened(id, result));
        }
        for peer in &mut self.peers {
            if let Poll::Ready(result) = peer.process.poll(cx) {
                return Poll::Ready(Wake::Peer(peer.pack.clone(), result));
            }
        }
        Poll::Pending
    }
    fn start(&mut self, launch: Launch, now: Nanos) -> Result<(), String> {
        if self.active.is_some() {
            return Err("another command is already active".into());
        }
        let p = self
            .programs
            .iter()
            .find(|p| p.pack == launch.pack && p.command == launch.command)
            .ok_or("command has no admitted program")?;
        let ready = values::run(&launch, now)?;
        if let Some(index) = self.peers.iter().position(|peer| peer.pack == launch.pack) {
            if self.peers[index].program == p.launch {
                self.peers[index].process.start(launch.invocation, &ready)?;
                self.active = Some(Active {
                    launch,
                    evidence: Vec::new(),
                });
                return Ok(());
            }
            // A new executable declaration of the same pack gets a fresh identity
            // handshake. Two processes of one pack are never active together.
            self.peers.remove(index).process.close();
        }
        self.opening = Some((
            launch.invocation,
            Box::pin(PackProcess::open(p.launch.clone())),
        ));
        self.active = Some(Active {
            launch,
            evidence: Vec::new(),
        });
        Ok(())
    }
    fn opened(&mut self, id: Invocation, mut proc: PackProcess, now: Nanos) -> Result<(), String> {
        let active = self
            .active
            .as_ref()
            .filter(|a| a.launch.invocation == id)
            .ok_or("late command initialization")?;
        let p = self
            .programs
            .iter()
            .find(|p| p.command == active.launch.command && p.pack == active.launch.pack)
            .ok_or("command declaration expired")?;
        proc.start(id, &values::run(&active.launch, now)?)?;
        self.peers.push(Peer {
            pack: p.pack.clone(),
            program: p.launch.clone(),
            process: proc,
        });
        Ok(())
    }
    fn answer(&mut self, id: Invocation, ticket: u64, answer: Answer) -> Result<(), String> {
        let active = self
            .active
            .as_mut()
            .filter(|a| a.launch.invocation == id)
            .ok_or("command callback is closed")?;
        let index = self
            .peers
            .iter()
            .position(|p| p.pack == active.launch.pack)
            .ok_or("command process is closed")?;
        let p = &mut self.peers[index];
        use hbs_wire::device::ErrorKind;
        let body = match answer {
            Answer::Final(terminal) => {
                use hbs_engine::command::Terminal;
                let (kind, why) = match &terminal {
                    Terminal::IdentityMismatch => (ErrorKind::Rejected, "identity_mismatch"),
                    Terminal::NotSent(d) => (ErrorKind::NotSent, d.kind.as_str()),
                    Terminal::Unknown(d) => (ErrorKind::OutcomeUnknown, d.kind.as_str()),
                };
                let result = p.process.answer(id, ticket, Err((kind, why)));
                // Detach this parent before the next event can be dispatched. Its
                // accepted refusal drains concurrently with equipment safing.
                let mut process = self.peers.swap_remove(index).process;
                process.close();
                self.final_reply = Some(process);
                return result;
            }
            Answer::Empty => hbs_wire::device::Empty {}
                .encode()
                .map_err(|e| format!("{e:?}"))?,
            Answer::Rejected(d) => {
                return p
                    .process
                    .answer(id, ticket, Err((ErrorKind::Rejected, &d.kind)));
            }
            Answer::Invoked(reply) => {
                let failure = match &reply {
                    CallReply::NotSent { detail } => Some((ErrorKind::NotSent, detail)),
                    CallReply::Unknown { detail, .. } => Some((ErrorKind::OutcomeUnknown, detail)),
                    CallReply::AdapterRejected { detail } => Some((ErrorKind::Rejected, detail)),
                    _ => None,
                };
                if let Some((kind, detail)) = failure {
                    return p.process.answer(
                        id,
                        ticket,
                        Err((kind, detail.text.as_deref().unwrap_or(&detail.kind))),
                    );
                }
                if let CallReply::Done { values } = &reply {
                    if active.evidence.len().saturating_add(values.len()) > 1024 {
                        return Err("command observation evidence limit".into());
                    }
                    active.evidence.extend(values.iter().cloned());
                }
                values::invoked(&reply)?
                    .encode()
                    .map_err(|e| format!("{e:?}"))?
            }
        };
        p.process.answer(id, ticket, Ok(&body))
    }
    pub(super) fn finish_round(&mut self) {
        if let Some(process) = self.final_reply.take() {
            process.reap_closed(crate::HostLimits::PRODUCT.reap);
        }
    }
    fn retire(&mut self, id: Invocation, close: bool) {
        if self
            .active
            .as_ref()
            .is_some_and(|a| a.launch.invocation == id)
            && let Some(active) = self.active.take()
        {
            self.opening = None;
            if close {
                self.peers.retain_mut(|p| {
                    if p.pack == active.launch.pack {
                        p.process.close();
                        false
                    } else {
                        true
                    }
                });
            }
        }
    }
}
impl Drive<'_, '_, '_> {
    pub(super) fn command_effect(&mut self, effect: Effect, now: Nanos) -> Result<(), CliError> {
        let terminal = matches!(
            &effect,
            Effect::Answer {
                answer: Answer::Final(_),
                ..
            }
        ) || (self.record_error.is_some()
            && matches!(
                &effect,
                Effect::Answer {
                    answer: Answer::Empty,
                    ..
                }
            ));
        let (id, result) = match effect {
            Effect::Launch(_) if self.record_error.is_some() => return Ok(()),
            Effect::Answer {
                invocation,
                ticket,
                answer: Answer::Empty,
            } if self.record_error.is_some() => {
                let answer =
                    Answer::Final(hbs_engine::command::Terminal::NotSent(hbs_schema::Detail {
                        kind: "record_failed".into(),
                        text: None,
                    }));
                (invocation, self.commands.answer(invocation, ticket, answer))
            }
            Effect::Launch(l) => {
                let id = l.invocation;
                (id, self.commands.start(l, now))
            }
            Effect::Answer {
                invocation,
                ticket,
                answer,
            } => (invocation, self.commands.answer(invocation, ticket, answer)),
            Effect::Cancel(id) => {
                self.commands.retire(id, true);
                return Ok(());
            }
        };
        if let Err(detail) = result
            && !terminal
        {
            self.command_finished(id, values::lost(UnknownCause::Io, detail), true, now)?;
        }
        Ok(())
    }
    fn command_finished(
        &mut self,
        id: Invocation,
        reply: CallReply,
        close: bool,
        now: Nanos,
    ) -> Result<(), CliError> {
        self.commands.retire(id, close);
        self.input(hbs_engine::Input::Command(Box::new(Input::Finished {
            invocation: id,
            reply,
            now,
        })))
    }
    pub(super) fn command_expired(&mut self, now: Nanos) -> Result<(), CliError> {
        let id = self
            .commands
            .active
            .as_ref()
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No code command to expire",
                    "만료할 코드 명령 없음"
                ))
            })?
            .launch
            .invocation;
        // Let the engine settle the outstanding callback and enqueue its terminal
        // reply before retiring the process that owns that request.
        self.input(hbs_engine::Input::Command(Box::new(Input::Finished {
            invocation: id,
            reply: values::lost(UnknownCause::Deadline, "command deadline elapsed".into()),
            now,
        })))
    }
    pub(super) fn command_event(&mut self, wake: Wake, now: Nanos) -> Result<(), CliError> {
        match wake {
            Wake::Opened(id, process) => {
                if self
                    .commands
                    .active
                    .as_ref()
                    .is_some_and(|a| a.launch.invocation == id)
                    && let Err(detail) = process.and_then(|p| self.commands.opened(id, p, now))
                {
                    self.command_finished(id, values::lost(UnknownCause::Io, detail), true, now)?;
                }
            }
            Wake::Peer(pack, ProcessEvent::Diagnostic(detail) | ProcessEvent::Detail(detail)) => {
                let writer: &mut dyn std::io::Write = match &mut self.host {
                    Output::Cli(h) => h.err,
                    Output::Live(l) => &mut l.diagnostics,
                };
                crate::bench::line(writer, format!("{}: {}", pack.as_str(), detail))?;
            }
            Wake::Peer(pack, ProcessEvent::Closed(detail)) => {
                self.commands.peers.retain(|p| p.pack != pack);
                if let Some(a) = self
                    .commands
                    .active
                    .as_ref()
                    .filter(|a| a.launch.pack == pack)
                {
                    self.command_finished(
                        a.launch.invocation,
                        values::lost(UnknownCause::ReplyLost, detail),
                        true,
                        now,
                    )?;
                }
            }
            Wake::Peer(pack, ProcessEvent::Callback(request)) => {
                let Some(a) =
                    self.commands.active.as_ref().filter(|a| {
                        a.launch.invocation == request.invocation && a.launch.pack == pack
                    })
                else {
                    return Err(error(hbs_schema::human_text!(
                        "The callback connection differs from the active command",
                        "활성 명령과 콜백 연결이 다름"
                    )));
                };
                match values::callback(request.body, &a.launch, self.registry, |name| {
                    self.bound
                        .routes
                        .iter()
                        .find(|r| &r.role == name)
                        .map(|r| &r.type_id)
                }) {
                    Ok(body) => {
                        self.input(hbs_engine::Input::Command(Box::new(Input::Callback {
                            invocation: request.invocation,
                            ticket: request.ticket,
                            body,
                            now,
                        })))?
                    }
                    Err(detail) => self.command_effect(
                        Effect::Answer {
                            invocation: request.invocation,
                            ticket: request.ticket,
                            answer: Answer::Rejected(super::detail("rejected", detail)),
                        },
                        now,
                    )?,
                }
            }
            Wake::Peer(pack, ProcessEvent::Finished { invocation, result }) => {
                let Some(a) = self
                    .commands
                    .active
                    .as_ref()
                    .filter(|a| a.launch.invocation == invocation && a.launch.pack == pack)
                else {
                    return Ok(());
                };
                use hbs_link::command::CompletionError as C;
                use hbs_wire::device::ErrorKind;
                let (reply, close) = match result {
                    Ok((done, raw)) => {
                        match values::finished(&a.launch, done, self.registry, &a.evidence, now) {
                            Ok(reply) => (reply, false),
                            Err(e) => (
                                values::lost(UnknownCause::NotUnderstood, format!("{e}: {raw}")),
                                true,
                            ),
                        }
                    }
                    Err(C::Remote(kind, raw)) => {
                        let detail = super::detail(kind.as_str(), raw);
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
                    Err(C::Malformed(raw)) => {
                        (values::lost(UnknownCause::NotUnderstood, raw), true)
                    }
                    Err(C::Lost(detail)) => (values::lost(UnknownCause::ReplyLost, detail), true),
                };
                self.command_finished(invocation, reply, close, now)?;
            }
        }
        Ok(())
    }
}
