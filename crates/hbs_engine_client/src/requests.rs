use crate::state::{Session, Transition};
use crate::{
    ClientError, EngineControl, EngineEnd, Initialized, Known, PeerInfo, ProtocolFault, Reply,
    StartOutcome, StartRequest, StopRequested, codec,
};
use futures::{
    FutureExt,
    future::{Either, select},
};
use hbs_rpc::{EndReason, Lane, Message, PendingResponse, RequestError};
use hbs_wire::{control as c, device::Body};
use std::sync::{Arc, Weak};

pub(crate) fn done<T: Send + 'static>(result: Result<T, ClientError>) -> Reply<T> {
    Box::pin(async move { result })
}

/// What a start asks for besides its run: the run's monitor (FX-SIMMON) and the inspection of
/// each halt of a debug run (FX-LIVE).
#[derive(Clone, Copy)]
struct Asked {
    monitored: bool,
    inspected: bool,
    /// The names and the stopping verdict of each halt (`values`, UXR-C4).
    valued: bool,
}

fn owner(weak: Weak<Session>) -> Result<Arc<Session>, ClientError> {
    weak.upgrade()
        .ok_or(ClientError::Ended(EngineEnd::Transport(
            EndReason::OwnerDropped,
        )))
}

pub(crate) fn failed(session: &Session, error: ClientError) -> ClientError {
    if let ClientError::Protocol(fault) = &error {
        session.end(EngineEnd::Protocol(fault.clone()));
    }
    error
}

async fn response(session: &Session, pending: PendingResponse) -> Result<Message, ClientError> {
    let answer = match select(pending, session.ended.clone()).await {
        Either::Left((answer, _)) => answer,
        // The transport's end observed outside the event stream leaves this request its own
        // answer or its loss with the transport (FX-CREDIT); any other end is the answer now.
        Either::Right((end, pending)) => {
            if !session.lock().drain {
                return Err(ClientError::Ended(end));
            }
            pending.await
        }
    };
    match answer {
        Ok(message) => {
            if let Some(end) = session.lock().stopping() {
                return Err(ClientError::Ended(end));
            }
            Ok(message)
        }
        Err(RequestError::NoResponse(reason)) => Err(ClientError::Ended(
            session.transport_ended(EngineEnd::Transport(reason)),
        )),
    }
}

fn request<T: Body>(
    session: &Session,
    method: c::Method,
    body: &T,
    lane: Lane,
) -> Result<PendingResponse, ClientError> {
    let raw = codec::encode(body)?;
    session
        .lock()
        .connection
        .request_in(lane, method.as_str(), Some(&raw))
        .map_err(ClientError::Transport)
}

impl EngineControl {
    /// The independent protocol and declared targets must be accepted before running.
    pub fn handshake(&mut self, client: PeerInfo) -> Reply<Initialized> {
        self.initialize(client, None)
    }

    /// Request the bench controls in the stage-four handshake.
    pub fn handshake_bench(&mut self, client: PeerInfo) -> Reply<Initialized> {
        self.initialize(client, Some(true))
    }

    fn initialize(&mut self, client: PeerInfo, bench_control: Option<bool>) -> Reply<Initialized> {
        {
            let state = self.session.lock();
            if let Some(end) = &state.end {
                return done(Err(ClientError::Ended(end.clone())));
            }
            if state.closed || state.attempted_handshake {
                return done(Err(ClientError::NotReady));
            }
        }
        let pending = match request(
            &self.session,
            c::Method::Initialize,
            &c::Initialize {
                protocol: c::CONTROL_PROTOCOL,
                client,
                bench_control,
            },
            Lane::Normal,
        ) {
            Ok(pending) => pending,
            Err(error) => return done(Err(error)),
        };
        self.session.lock().attempted_handshake = true;
        let weak = Arc::downgrade(&self.session);
        let reply: Reply<Initialized> = Box::pin(async move {
            let session = owner(weak)?;
            let result = async {
                let message = response(&session, pending).await?;
                let initialized: Initialized = codec::reply(&message)?;
                if initialized.protocol != c::CONTROL_PROTOCOL {
                    return Err(ClientError::Protocol(ProtocolFault::Version {
                        expected: c::CONTROL_PROTOCOL,
                        received: initialized.protocol,
                    }));
                }
                if initialized.targets.is_empty()
                    || (bench_control != Some(true)
                        && initialized
                            .targets
                            .contains(&Known::Known(c::Target::Bench)))
                    || initialized
                        .targets
                        .iter()
                        .any(|target| matches!(target, Known::Unrecognized(_)))
                {
                    return Err(codec::unexpected(&message));
                }
                Ok(initialized)
            }
            .await;
            let result = result.map_err(|error| failed(&session, error));
            let mut state = session.lock();
            if let Ok(initialized) = &result {
                state.targets.clone_from(&initialized.targets);
            }
            state.ready = result.is_ok();
            state.transition = None;
            result
        });
        let shared = reply.shared();
        self.session.lock().transition = Some(Transition::Handshake(shared.clone()));
        Box::pin(shared)
    }

    /// Queue once; losing a valid start reply after admission never permits retransmission.
    pub fn start(&mut self, start: StartRequest) -> Reply<StartOutcome> {
        let asked = Asked {
            monitored: start.monitor == Some(true),
            inspected: false,
            valued: false,
        };
        self.start_with(start.target.clone(), c::Method::Start, asked, &start)
    }

    pub fn start_debug(&mut self, start: c::DebugStart) -> Reply<StartOutcome> {
        let asked = Asked {
            monitored: start.start.monitor == Some(true),
            inspected: start.inspect == Some(true),
            valued: start.values == Some(true),
        };
        self.start_with(
            start.start.target.clone(),
            c::Method::DebugStart,
            asked,
            &start,
        )
    }

    /// `asked`: what the start subscribes besides its run, taken from its `Started` until its
    /// `run.finished`.
    fn start_with(
        &mut self,
        target: Known<c::Target>,
        method: c::Method,
        asked: Asked,
        body: &impl Body,
    ) -> Reply<StartOutcome> {
        {
            let state = self.session.lock();
            if let Err(error) = state.available() {
                return done(Err(error));
            }
            if state.transition.is_some() {
                return done(Err(ClientError::NotReady));
            }
        }
        if !self.session.lock().targets.contains(&target) {
            return done(Err(ClientError::Protocol(ProtocolFault::Body {
                error: hbs_wire::WireError::Unencodable {
                    detail: "target was not accepted in the handshake".into(),
                },
                raw: String::new(),
            })));
        }
        let pending = match request(&self.session, method, body, Lane::Normal) {
            Ok(pending) => pending,
            Err(error) => return done(Err(error)),
        };
        let weak = Arc::downgrade(&self.session);
        let reply: Reply<StartOutcome> = Box::pin(async move {
            let session = match owner(weak) {
                Ok(session) => session,
                Err(ClientError::Ended(reason)) => {
                    return Ok(StartOutcome::OutcomeUnknown { reason });
                }
                Err(error) => return Err(error),
            };
            let result = async {
                let message = response(&session, pending).await?;
                match codec::reply::<c::StartReply>(&message)? {
                    c::StartReply::Started(started) => {
                        let mut state = session.lock();
                        if started.target != target || state.active.is_some() {
                            return Err(codec::unexpected(&message));
                        }
                        state.active = Some(started.clone());
                        state.debug = method == c::Method::DebugStart;
                        state.debug_token = None;
                        state.monitored = asked.monitored;
                        state.inspected = asked.inspected;
                        state.valued = asked.valued;
                        state.halt_at_failure = false;
                        state.halt_clocked = None;
                        state.person_last = 0;
                        state.person_open = None;
                        Ok(StartOutcome::Started(started))
                    }
                    c::StartReply::NotStarted(value) if value.target == target => {
                        Ok(StartOutcome::NotStarted(value))
                    }
                    _ => Err(codec::unexpected(&message)),
                }
            }
            .await;
            session.lock().transition = None;
            match result {
                Err(ClientError::Remote(error))
                    if error.data.kind == Known::Known(c::ErrorKind::OutcomeUnknown) =>
                {
                    Ok(StartOutcome::OutcomeUnknown {
                        reason: session.end(EngineEnd::Remote(error)),
                    })
                }
                Err(ClientError::Protocol(fault)) => Ok(StartOutcome::OutcomeUnknown {
                    reason: session.end(EngineEnd::Protocol(fault)),
                }),
                Err(ClientError::Ended(reason)) => Ok(StartOutcome::OutcomeUnknown { reason }),
                other => other,
            }
        });
        let shared = reply.shared();
        self.session.lock().transition = Some(Transition::Start(shared.clone()));
        Box::pin(shared)
    }

    pub fn debug_control(&mut self, control: c::DebugControl) -> Reply<StopRequested> {
        {
            let state = self.session.lock();
            if let Err(e) = state.available() {
                return done(Err(e));
            }
            if !state.debug
                || state.debug_token != Some(control.token)
                || state
                    .active
                    .as_ref()
                    .is_none_or(|run| run.run != control.run)
            {
                return done(Err(ClientError::NotReady));
            }
        }
        self.simple(c::Method::DebugControl, &control, Lane::Normal)
    }

    /// FX-ASK2: the caller's person's answer to the asking open of the active run (`yes` or `no`
    /// to an `ask`, `confirmed` to an `operator`), or `timeout` once the caller measured the
    /// asking's limit in real time. Only the asking open now: an answer of an older or another
    /// asking is not sent. The reply is the engine's acceptance; the asking's end comes as
    /// [`crate::ClientEvent::PersonEnded`].
    pub fn answer_person(&mut self, answer: c::PersonAnswer) -> Reply<StopRequested> {
        {
            let state = self.session.lock();
            if let Err(e) = state.available() {
                return done(Err(e));
            }
            if state.person_open != Some(answer.token)
                || state
                    .active
                    .as_ref()
                    .is_none_or(|run| run.run != answer.run)
            {
                return done(Err(ClientError::NotReady));
            }
        }
        self.simple(c::Method::PersonAnswer, &answer, Lane::Normal)
    }

    /// Urgent acceptance only. The Finished event, not this reply, ends the run.
    pub fn stop(&mut self, run: &str) -> Reply<StopRequested> {
        {
            let state = self.session.lock();
            if let Err(error) = state.available() {
                return done(Err(error));
            }
            if !state
                .active
                .as_ref()
                .is_some_and(|active| active.run == run)
            {
                return done(Err(ClientError::NotReady));
            }
        }
        self.simple(
            c::Method::Stop,
            &c::Stop {
                run: run.to_owned(),
            },
            Lane::Urgent,
        )
    }

    /// Exactly one flow notification per call, driven only by the caller.
    pub fn heartbeat(&self) -> Reply<()> {
        if let Err(error) = self.session.lock().available() {
            return done(Err(error));
        }
        notify(&self.session, c::Method::Heartbeat, &c::Heartbeat {})
    }

    /// The engine decides whether it is idle. A busy reply is retained as Remote.
    pub fn shutdown(&mut self) -> Reply<()> {
        if let Err(error) = self.session.lock().available() {
            return done(Err(error));
        }
        let reply: Reply<c::ShutdownAccepted> =
            self.simple(c::Method::Shutdown, &c::Shutdown {}, Lane::Normal);
        Box::pin(async move { reply.await.map(|_| ()) })
    }

    pub(super) fn simple<T: Body + Send + 'static>(
        &self,
        method: c::Method,
        body: &impl Body,
        lane: Lane,
    ) -> Reply<T> {
        self.simple_if(method, body, lane, |_| true)
    }

    /// [`EngineControl::simple`] that takes only an answer `taken` takes: any other is an answer
    /// this request cannot have, a protocol end with its raw line.
    pub(super) fn simple_if<T: Body + Send + 'static>(
        &self,
        method: c::Method,
        body: &impl Body,
        lane: Lane,
        taken: impl FnOnce(&T) -> bool + Send + 'static,
    ) -> Reply<T> {
        let pending = match request(&self.session, method, body, lane) {
            Ok(pending) => pending,
            Err(error) => return done(Err(error)),
        };
        let session = self.session.clone();
        Box::pin(async move {
            let result = response(&session, pending).await.and_then(|message| {
                let answer = codec::reply(&message)?;
                if taken(&answer) {
                    Ok(answer)
                } else {
                    Err(codec::unexpected(&message))
                }
            });
            result.map_err(|error| failed(&session, error))
        })
    }
}

pub(crate) fn notify(session: &Arc<Session>, method: c::Method, body: &impl Body) -> Reply<()> {
    let raw = match codec::encode(body) {
        Ok(raw) => raw,
        Err(error) => return done(Err(error)),
    };
    let receipt = session
        .lock()
        .connection
        .notify_in(Lane::Flow, method.as_str(), Some(&raw));
    let receipt = match receipt {
        Ok(receipt) => receipt,
        Err(error) => return done(Err(ClientError::Transport(error))),
    };
    let session = session.clone();
    Box::pin(async move {
        receipt.await.map_err(|error| {
            // A queued frame that could not be written: the write side ended (a failed or a
            // discarded write). The lines already received still go to the caller (FX-CREDIT).
            session.transport_ended(EngineEnd::Transport(EndReason::Fault(error.clone())));
            ClientError::Transport(error)
        })
    })
}
