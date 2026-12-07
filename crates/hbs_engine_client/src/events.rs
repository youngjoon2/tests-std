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
    ///
    /// The transport's end observed outside the event stream (a write that could not be made,
    /// a reply lost with the transport) does not end the events at once: every line the RPC
    /// already received, `run.finished` among them, goes to the caller first, and then the one
    /// `Ended` with that first end (FX-CREDIT). Any other end ends them at once.
    pub fn next_event(&mut self) -> BoxFuture<'_, Result<Option<ClientEvent>, ClientError>> {
        Box::pin(async move {
            loop {
                if self.ended {
                    return Ok(None);
                }
                let (stopping, draining) = {
                    let state = self.session.lock();
                    (state.stopping(), state.end.is_some())
                };
                if let Some(end) = stopping {
                    self.ended = true;
                    return Ok(Some(ClientEvent::Ended(end)));
                }
                let event = if draining {
                    self.events.next().await
                } else {
                    match select(self.events.next(), self.session.ended.clone()).await {
                        Either::Left((event, _)) => event,
                        Either::Right((end, next)) => {
                            if !self.session.lock().drain {
                                return self.end(end);
                            }
                            next.await
                        }
                    }
                };
                return match event {
                    Some(Event::Stderr(bytes)) => Ok(Some(ClientEvent::Stderr(bytes))),
                    Some(Event::StderrDropped(loss)) => Ok(Some(ClientEvent::StderrDropped(loss))),
                    Some(Event::Message(message)) => self.message(message).await,
                    // A write of this client failed: the write side ended, and what the engine
                    // wrote before its end is still read (FX-CREDIT). The write's own receipt
                    // says the same failure to its writer.
                    Some(Event::Fault(error)) if error.kind == hbs_rpc::ErrorKind::Write => {
                        self.session
                            .transport_ended(EngineEnd::Transport(EndReason::Fault(error)));
                        continue;
                    }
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
                            // An error's detail has no language: the count's English words
                            // (`DropCount::said`), not its `Debug` form (FU3-ENG F4).
                            detail: format!(
                                "unexpected dropped control events: {}",
                                count.said(|english, _| english)
                            ),
                            path: None,
                            excerpt: Vec::new(),
                        })))
                    }
                    None => {
                        let reason = self.session.lock().connection.end_reason();
                        self.end(EngineEnd::transport_end(reason))
                    }
                };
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
        // Once the transport's end was observed nothing more is written: the batch, received
        // before that end, goes to the caller without its credit (FX-CREDIT).
        if self.session.lock().end.is_some() {
            return Ok(Some(event));
        }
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
            // The credit could not be written because the write side had ended (`Closed`: the
            // transport ended or its input was closed; `Write`: the write failed). That refusal
            // is the session's end, after the lines already received: the batch goes to the
            // caller now and `run.finished`, if it came, after it. No credit is sent again
            // (FX-CREDIT, FX-START report request 1).
            Err(ClientError::Transport(error))
                if matches!(
                    error.kind,
                    hbs_rpc::ErrorKind::Closed | hbs_rpc::ErrorKind::Write
                ) =>
            {
                self.session
                    .transport_ended(EngineEnd::Transport(EndReason::Fault(error)));
                Ok(Some(event))
            }
            // A credit the live transport refused (its lane full) ends the control at once.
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
        if let Some(end) = state.stopping() {
            return Err(ClientError::Ended(end));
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
                    || debug
                        .inspection
                        .as_ref()
                        .is_some_and(|inspection| !valued_as_asked(state.valued, inspection))
                {
                    return Err(codec::unexpected(message));
                }
                state.debug_token = Some(debug.token);
                state.halt_at_failure =
                    debug.state == crate::Known::Known(crate::DebugState::AtFailure);
                state.halt_clocked = matches!(debug.state, crate::Known::Known(s) if s.is_halt())
                    .then_some(debug.at.is_some());
                Ok(ClientEvent::Debug(std::sync::Arc::new(debug)))
            }
            // FX-LIVE fix round 1: the halt's inspection again, at the halt's own token, for a
            // start that asked for it. Any other token (an older one, a newer one the client has
            // not seen), a token that is not a halt, an observer's interval without the halt's
            // clock: the protocol's end with the line.
            Some(c::Method::DebugInspection) => {
                let again: c::DebugInspection = codec::body(message, "params")?;
                let clocked = state.halt_clocked;
                if !state.debug
                    || !state.inspected
                    || again.run != active.run
                    || state.debug_token != Some(again.token)
                    || clocked.is_none()
                    || (clocked == Some(false)
                        && again.inspection.observers.iter().any(|o| o.from.is_some()))
                    || !valued_as_asked(state.valued, &again.inspection)
                    || (again.inspection.stopped_by.is_some() && !state.halt_at_failure)
                {
                    return Err(codec::unexpected(message));
                }
                Ok(ClientEvent::Inspection(std::sync::Arc::new(again)))
            }
            // FX-ASK2: the active run asks the caller's person. Its tokens grow, and an asking
            // ends before the next one: an asking of another run, a token not past the last one,
            // or one while another is open is the protocol's end with the line.
            Some(c::Method::PersonAsked) => {
                let asked: c::PersonAsked = codec::body(message, "params")?;
                if asked.run != active.run
                    || asked.token <= state.person_last
                    || state.person_open.is_some()
                {
                    return Err(codec::unexpected(message));
                }
                state.person_last = asked.token;
                state.person_open = Some(asked.token);
                Ok(ClientEvent::Person(std::sync::Arc::new(asked)))
            }
            // The end of the asking open, and only of it.
            Some(c::Method::PersonEnded) => {
                let ended: c::PersonEnded = codec::body(message, "params")?;
                if ended.run != active.run || state.person_open != Some(ended.token) {
                    return Err(codec::unexpected(message));
                }
                state.person_open = None;
                Ok(ClientEvent::PersonEnded(ended))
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
                // No asking outlives its run (FX-ASK2): its end comes first.
                if finished.run != active.run
                    || finished.target != active.target
                    || finished.directory != active.directory
                    || state.person_open.is_some()
                {
                    return Err(codec::unexpected(message));
                }
                state.active = None;
                state.debug = false;
                state.debug_token = None;
                state.monitored = false;
                state.inspected = false;
                state.valued = false;
                state.halt_at_failure = false;
                state.halt_clocked = None;
                state.person_last = 0;
                Ok(ClientEvent::Finished(finished))
            }
            _ => Err(codec::unexpected(message)),
        }
    }
}

/// UXR-C4: an inspection carries the names exactly when its start asked for the values, and a
/// stopping verdict only then. A missing stopping verdict at a failure is no fault: the engine
/// gave no cause (the model shows `알 수 없음`).
fn valued_as_asked(valued: bool, inspection: &crate::Inspection) -> bool {
    if valued {
        inspection.bindings.is_some()
    } else {
        inspection.bindings.is_none() && inspection.stopped_by.is_none()
    }
}
