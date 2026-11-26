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
    pub(crate) transition: Option<Transition>,
    pub(crate) end: Option<EngineEnd>,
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
                transition: None,
                end: None,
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
                self.state.clear_poison();
                state
            }
        }
    }

    pub(crate) fn end(&self, reason: EngineEnd) -> EngineEnd {
        self.lock().end(reason)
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
}
