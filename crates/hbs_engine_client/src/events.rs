use crate::{
    ClientError, ClientEvent, ControlEvents, EngineEnd, Finished, Progress, codec, requests,
};
use futures::{
    StreamExt,
    future::{BoxFuture, Either, select},
};
use hbs_rpc::{EndReason, Event, Message, MessageKind};
use hbs_wire::control as c;

impl ControlEvents {
    /// The caller drives both the RPC event stream and any already received start answer.
    pub fn next_event(&mut self) -> BoxFuture<'_, Result<Option<ClientEvent>, ClientError>> {
        Box::pin(async move {
            if self.ended {
                return Ok(None);
            }
            if let Some(end) = self.session.lock().end.clone() {
                self.ended = true;
                return Ok(Some(ClientEvent::Ended(end)));
            }
            let event = match select(self.events.next(), self.session.ended.clone()).await {
                Either::Left((event, _)) => event,
                Either::Right((end, _)) => return self.end(end),
            };
            match event {
                Some(Event::Stderr(bytes)) => Ok(Some(ClientEvent::Stderr(bytes))),
                Some(Event::StderrDropped(loss)) => Ok(Some(ClientEvent::StderrDropped(loss))),
                Some(Event::Message(message)) => self.message(message).await,
                Some(Event::Fault(error)) => {
                    self.end(EngineEnd::Transport(EndReason::Fault(error)))
                }
                Some(Event::Ended(reason)) => {
                    // RPC puts earlier replies in their futures before it publishes EOF.
                    let transition = self.session.lock().transition.clone();
                    if let Some(transition) = transition {
                        transition.finish().await;
                    }
                    self.end(EngineEnd::Transport(reason))
                }
                Some(Event::Dropped(count)) => {
                    self.end(EngineEnd::Transport(EndReason::Fault(hbs_rpc::Error {
                        kind: hbs_rpc::ErrorKind::QueueFull,
                        operation: "engine events".into(),
                        detail: format!("unexpected dropped control events: {count:?}"),
                        path: None,
                        excerpt: Vec::new(),
                    })))
                }
                None => {
                    let reason = self.session.lock().connection.end_reason();
                    self.end(EngineEnd::transport_end(reason))
                }
            }
        })
    }

    fn end(&mut self, reason: EngineEnd) -> Result<Option<ClientEvent>, ClientError> {
        let end = self.session.end(reason);
        self.ended = true;
        Ok(Some(ClientEvent::Ended(end)))
    }

    async fn message(&mut self, message: Message) -> Result<Option<ClientEvent>, ClientError> {
        // Resolve shared reply processing even when another executor is polling the
        // returned future, or the caller dropped it. No new request or private pump.
        let transition = self.session.lock().transition.clone();
        if let Some(transition) = transition {
            transition.finish().await;
        }
        let event = match self.decode(&message) {
            Ok(event) => event,
            Err(error) => return self.protocol(error),
        };
        let credit = match &event {
            ClientEvent::Progress(progress) => requests::notify(
                &self.session,
                c::Method::Credit,
                &c::Credit {
                    run: progress.run.clone(),
                },
            ),
            // The batch's own session names the credit's method (FX-SIMMON): a bench
            // connection's goes back on `bench.monitor_credit`, a simulation run's on
            // `run.monitor_credit`.
            ClientEvent::Monitor(batch) => requests::notify(
                &self.session,
                match batch.session {
                    c::MonitorSession::Bench(_) => c::Method::MonitorCredit,
                    c::MonitorSession::Run(_) => c::Method::RunMonitorCredit,
                },
                &c::MonitorCredit {
                    session: batch.session.clone(),
                    sequence: batch.sequence,
                },
            ),
            _ => return Ok(Some(event)),
        };
        match credit.await {
            Ok(()) => Ok(Some(event)),
            Err(ClientError::Transport(error)) => {
                self.end(EngineEnd::Transport(EndReason::Fault(error)))
            }
            Err(error) => self.protocol(error),
        }
    }

    fn protocol(&mut self, error: ClientError) -> Result<Option<ClientEvent>, ClientError> {
        match error {
            ClientError::Protocol(fault) => self.end(EngineEnd::Protocol(fault)),
            ClientError::Ended(reason) => self.end(reason),
            other => Err(other),
        }
    }

    fn decode(&self, message: &Message) -> Result<ClientEvent, ClientError> {
        let MessageKind::Notification { method } = &message.kind else {
            return Err(codec::unexpected(message));
        };
        let mut state = self.session.lock();
        if let Some(end) = &state.end {
            return Err(ClientError::Ended(end.clone()));
        }
        if c::Method::parse(method) == Some(c::Method::MonitorChanged) {
            if !state.ready
                || !state
                    .targets
                    .contains(&crate::Known::Known(crate::Target::Bench))
            {
                return Err(codec::unexpected(message));
            }
            let update: c::MonitorUpdate = codec::body(message, "params")?;
            if !matches!(update.session, c::MonitorSession::Bench(n) if n != 0)
                || update.sequence == 0
            {
                return Err(codec::unexpected(message));
            }
            return Ok(ClientEvent::Monitor(std::sync::Arc::new(update)));
        }
        // FX-SIMMON: the monitor of the active simulation run whose start subscribed it. The
        // engine sends every batch of a run before its `run.finished`.
        if c::Method::parse(method) == Some(c::Method::RunMonitorChanged) {
            let update: c::MonitorUpdate = codec::body(message, "params")?;
            let subscribed = state.monitored
                && match (&update.session, &state.active) {
                    (c::MonitorSession::Run(run), Some(active)) => *run == active.run,
                    _ => false,
                };
            if !subscribed || update.sequence == 0 {
                return Err(codec::unexpected(message));
            }
            return Ok(ClientEvent::Monitor(std::sync::Arc::new(update)));
        }
        if c::Method::parse(method) == Some(c::Method::BenchChanged) {
            let observation: c::BenchObservation = codec::body(message, "params")?;
            if !state.ready
                || !state
                    .targets
                    .contains(&crate::Known::Known(crate::Target::Bench))
                || observation.revision.is_none()
            {
                return Err(codec::unexpected(message));
            }
            return Ok(ClientEvent::Bench(std::sync::Arc::new(observation)));
        }
        let Some(active) = &state.active else {
            return Err(codec::unexpected(message));
        };
        match c::Method::parse(method) {
            Some(c::Method::DebugChanged) => {
                let debug: c::DebugChanged = codec::body(message, "params")?;
                // FX-LIVE: an inspection comes only to a start that asked for it.
                if !state.debug
                    || debug.run != active.run
                    || debug.target != active.target
                    || state.debug_token.is_some_and(|n| n >= debug.token)
                    || (debug.inspection.is_some() && !state.inspected)
                {
                    return Err(codec::unexpected(message));
                }
                state.debug_token = Some(debug.token);
                Ok(ClientEvent::Debug(std::sync::Arc::new(debug)))
            }
            Some(c::Method::Progress) => {
                let progress: Progress = codec::body(message, "params")?;
                if progress.run != active.run || progress.target != active.target {
                    return Err(codec::unexpected(message));
                }
                Ok(ClientEvent::Progress(progress))
            }
            Some(c::Method::Finished) => {
                let finished: Finished = codec::body(message, "params")?;
                if finished.run != active.run
                    || finished.target != active.target
                    || finished.directory != active.directory
                {
                    return Err(codec::unexpected(message));
                }
                state.active = None;
                state.debug = false;
                state.debug_token = None;
                state.monitored = false;
                state.inspected = false;
                Ok(ClientEvent::Finished(finished))
            }
            _ => Err(codec::unexpected(message)),
        }
    }
}
