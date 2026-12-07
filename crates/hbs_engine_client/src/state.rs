use crate::{ClientError, EngineEnd, Initialized, Reply, StartOutcome, Started};
use futures::{FutureExt, channel::oneshot, future::Shared};
use hbs_rpc::{Connection, EndReason};
use std::sync::{Arc, Mutex, MutexGuard};

pub(crate) type SharedReply<T> = Shared<Reply<T>>;

#[derive(Clone)]
pub(crate) enum Transition {
    Handshake(SharedReply<Initialized>),
    Start(SharedReply<StartOutcome>),
}
impl Transition {
    pub(crate) async fn finish(self) {
        match self {
            Self::Handshake(reply) => {
                let _ = reply.await;
            }
            Self::Start(reply) => {
                let _ = reply.await;
            }
        }
    }
}

pub(crate) struct State {
    pub(crate) connection: Connection,
    pub(crate) attempted_handshake: bool,
    pub(crate) ready: bool,
    pub(crate) targets: Vec<crate::Known<crate::Target>>,
    pub(crate) closed: bool,
    pub(crate) active: Option<Started>,
    pub(crate) debug: bool,
    pub(crate) debug_token: Option<u64>,
    /// The active run's start asked for its monitor (FX-SIMMON): its `run.monitor` batches are
    /// expected until its `run.finished`.
    pub(crate) monitored: bool,
    /// The active debug run's start asked for the inspection of each halt (FX-LIVE): only then
    /// may an observation carry one.
    pub(crate) inspected: bool,
    /// The active debug run's start asked for the names and the stopping verdict of each halt
    /// (`values`, UXR-C4): then every inspection carries the names, and only then may one carry
    /// them or a stopping verdict.
    pub(crate) valued: bool,
    /// The run is held at `debug_token` at a failure (UXR-C4): only then may the halt's
    /// inspection again carry a stopping verdict.
    pub(crate) halt_at_failure: bool,
    /// The run is held at `debug_token` (its observation was a halt), and whether that
    /// observation had a clock: a halt's inspection again (`run.debug_inspection`, FX-LIVE fix
    /// round 1) comes only at it, and an observer's interval needs that clock.
    pub(crate) halt_clocked: Option<bool>,
    /// The active run's askings of a person line (FX-ASK2): the last token it asked and the
    /// asking open now. Each asking ends before the next one and before `run.finished`.
    pub(crate) person_last: u64,
    pub(crate) person_open: Option<u64>,
    pub(crate) transition: Option<Transition>,
    pub(crate) end: Option<EngineEnd>,
    /// The first end is the transport's, observed outside the event stream (FX-CREDIT): a write
    /// of this client that could not be made because the write side had ended, or a reply lost
    /// with the transport. Every line the RPC already received still goes to the event consumer,
    /// and then the one `Ended` with that first end.
    pub(crate) drain: bool,
    end_sender: Option<oneshot::Sender<EngineEnd>>,
}

pub(crate) struct Session {
    state: Mutex<State>,
    pub(crate) ended: Shared<futures::future::BoxFuture<'static, EngineEnd>>,
}

impl Session {
    pub(crate) fn new(connection: Connection) -> Arc<Self> {
        let (sender, receiver) = oneshot::channel();
        Arc::new(Self {
            state: Mutex::new(State {
                connection,
                attempted_handshake: false,
                ready: false,
                targets: Vec::new(),
                closed: false,
                active: None,
                debug: false,
                debug_token: None,
                monitored: false,
                inspected: false,
                valued: false,
                halt_at_failure: false,
                person_last: 0,
                person_open: None,
                halt_clocked: None,
                transition: None,
                end: None,
                drain: false,
                end_sender: Some(sender),
            }),
            ended: async move {
                receiver
                    .await
                    .unwrap_or(EngineEnd::Transport(EndReason::OwnerDropped))
            }
            .boxed()
            .shared(),
        })
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        match self.state.lock() {
            Ok(state) => state,
            Err(poison) => {
                let mut state = poison.into_inner();
                state.end(EngineEnd::Transport(EndReason::Fault(hbs_rpc::Error {
                    kind: hbs_rpc::ErrorKind::Worker,
                    operation: "engine client state".into(),
                    detail: "state lock was poisoned; control is unusable".into(),
                    path: None,
                    excerpt: Vec::new(),
                })));
                // Nothing more is read from a state a panic left behind.
                state.drain = false;
                self.state.clear_poison();
                state
            }
        }
    }

    pub(crate) fn end(&self, reason: EngineEnd) -> EngineEnd {
        self.lock().end(reason)
    }

    /// The transport's end observed outside the event stream ([`State::drain`]).
    pub(crate) fn transport_ended(&self, reason: EngineEnd) -> EngineEnd {
        self.lock().transport_ended(reason)
    }

    pub(crate) fn close(&self) {
        let mut state = self.lock();
        state.closed = true;
        state.connection.close_stdin();
    }
}

impl State {
    pub(crate) fn available(&self) -> Result<(), ClientError> {
        if let Some(end) = &self.end {
            return Err(ClientError::Ended(end.clone()));
        }
        if self.closed || !self.ready {
            return Err(ClientError::NotReady);
        }
        Ok(())
    }

    pub(crate) fn end(&mut self, reason: EngineEnd) -> EngineEnd {
        if let Some(end) = &self.end {
            return end.clone();
        }
        self.end = Some(reason.clone());
        self.connection.close_stdin();
        if let Some(sender) = self.end_sender.take() {
            let _ = sender.send(reason.clone());
        }
        reason
    }

    /// The first end, as [`State::end`], when it is the transport's observed outside the event
    /// stream: the lines the RPC already received are still delivered ([`State::drain`]). An end
    /// recorded before keeps its own way.
    pub(crate) fn transport_ended(&mut self, reason: EngineEnd) -> EngineEnd {
        if self.end.is_none() {
            self.drain = true;
        }
        self.end(reason)
    }

    /// The end that stops the event consumer at once: one recorded that is not the transport's
    /// observed outside the event stream.
    pub(crate) fn stopping(&self) -> Option<EngineEnd> {
        self.end.clone().filter(|_| !self.drain)
    }
}
