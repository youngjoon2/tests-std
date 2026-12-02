//! Foreground state changes are fenced by the session generation. Blocking startup and
//! receipt decoding run on the background executor; only the foreground sends heartbeats.
use super::*;
use gpui::AppContext;
use hbs_engine_client::{ClientError, ControlEvents, HEARTBEAT_INTERVAL_MS, PeerInfo, launch};
use std::time::Duration;

impl Station {
    fn publish(&mut self, state: SessionState, cx: &mut Context<Self>) {
        if matches!(
            state,
            SessionState::ControlEnded(_) | SessionState::Ending | SessionState::Ended(_)
        ) {
            self.bench_control_lost(&state);
        }
        Arc::make_mut(&mut self.snapshot).session = state;
        cx.emit(StationEvent::Changed(self.snapshot()));
    }

    pub fn start_session(&mut self, cx: &mut Context<Self>) -> Result<(), StationError> {
        if !matches!(
            self.snapshot.session,
            SessionState::Idle | SessionState::Ended(_)
        ) {
            return Err(StationError::SessionBusy);
        }
        let place = self
            .place
            .clone()
            .ok_or(StationError::Unavailable(EngineUnavailable::NoPlace))?;
        let generation = self
            .snapshot
            .generation
            .checked_add(1)
            .ok_or(StationError::GenerationExhausted)?;
        let snapshot = Arc::make_mut(&mut self.snapshot);
        self.abandoned = false;
        snapshot.generation = generation;
        snapshot.bench.start_generation(generation);
        snapshot.engine = Ok(place.clone());
        self.publish(SessionState::Starting, cx);
        let opening = cx.background_spawn(async move {
            // Preserve the OS reason for a missing explicitly configured file. No executable search.
            if let Err(error) = std::fs::metadata(place.path())
                && error.kind() == std::io::ErrorKind::NotFound
            {
                return Err(EngineUnavailable::Missing { path: place.0 });
            }
            launch(place.path())
                .await
                .map_err(|error| EngineUnavailable::SpawnFailed {
                    path: place.0,
                    error: Arc::new(error),
                })
        });
        cx.spawn(async move |this, cx| {
            let opened = opening.await;
            let _ = this.update(cx, |station, cx| {
                if station.snapshot.generation != generation {
                    return;
                }
                match opened {
                    Ok((control, events)) => station.attached(generation, control, events, cx),
                    Err(reason) => {
                        Arc::make_mut(&mut station.snapshot).engine = Err(reason.clone());
                        station.publish(SessionState::Ended(SessionEnd::Unavailable(reason)), cx);
                    }
                }
            });
        })
        .detach();
        Ok(())
    }

    fn attached(
        &mut self,
        generation: u64,
        mut control: EngineControl,
        events: ControlEvents,
        cx: &mut Context<Self>,
    ) {
        let control_end = control.control_end();
        let exit = control.process_exit();
        let handshake = if self.abandoned {
            control.close();
            None
        } else {
            Some(control.handshake_bench(PeerInfo {
                name: "hbstudio".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            }))
        };
        let handle = Rc::new(RefCell::new(control));
        self.control = Some(handle.clone());

        self.observe_lifetime(generation, control_end, exit, cx);

        // Continue draining even after stdout closes: accepted progress, Finished and stderr
        // can still be queued. Advancing the generation discards those older publications.
        cx.spawn(async move |this, cx| {
            let mut events = events;
            loop {
                let (again, next) = cx
                    .background_spawn(async move {
                        let next = events.next_event().await;
                        (events, next)
                    })
                    .await;
                events = again;
                let event = match next {
                    Ok(Some(event)) => event,
                    Ok(None) => break,
                    Err(error) => {
                        let _ = this.update(cx, |s, cx| s.client_failed(generation, error, cx));
                        break;
                    }
                };
                if this
                    .update(cx, |s, cx| {
                        if s.snapshot.generation == generation {
                            if matches!(
                                event,
                                ClientEvent::Monitor(_)
                                    | ClientEvent::Debug(_)
                                    | ClientEvent::Finished(_)
                                    | ClientEvent::Ended(_)
                            ) && Arc::make_mut(&mut s.snapshot)
                                .observe_monitor(generation, &event)
                            {
                                cx.emit(StationEvent::Changed(s.snapshot()));
                            }
                            if let ClientEvent::Bench(report) = &event
                                && Arc::make_mut(&mut s.snapshot)
                                    .bench
                                    .observed(report.clone())
                            {
                                cx.emit(StationEvent::Changed(s.snapshot()));
                            }
                            cx.emit(StationEvent::Control {
                                generation,
                                event: Arc::new(event),
                            });
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        let Some(handshake) = handshake else { return };
        cx.spawn(async move |this, cx| {
            let result = handshake.await;
            let _ = this.update(cx, |s, cx| {
                if s.snapshot.generation != generation || s.abandoned {
                    return;
                }
                match result {
                    Ok(_) if matches!(s.snapshot.session, SessionState::Starting) => {
                        s.bench_port = Some(handle.clone());
                        s.publish(SessionState::Ready, cx);
                        let sender = handle.clone();
                        s.start_heartbeat(generation, move || sender.borrow().heartbeat(), cx);
                        cx.emit(StationEvent::SessionReady {
                            generation,
                            control: handle.clone(),
                        });
                    }
                    Ok(_) if matches!(s.snapshot.session, SessionState::Ending) => {
                        s.shutdown(generation, cx)
                    }
                    Ok(_) => {}
                    Err(error) => s.client_failed(generation, error, cx),
                }
            });
        })
        .detach();
    }

    /// These two independent notifications can arrive in either order.
    fn observe_lifetime(
        &self,
        generation: u64,
        control_end: futures::future::BoxFuture<'static, EngineEnd>,
        exit: hbs_engine_client::Reply<Option<i64>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let reason = control_end.await;
            let _ = this.update(cx, |s, cx| {
                if s.snapshot.generation == generation
                    && !matches!(s.snapshot.session, SessionState::Ended(_))
                {
                    s.heartbeat.take();
                    s.publish(SessionState::ControlEnded(reason), cx);
                }
            });
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let result = exit.await;
            let _ = this.update(cx, |s, cx| {
                if s.snapshot.generation != generation {
                    return;
                }
                match result {
                    Ok(code) => {
                        s.heartbeat.take();
                        s.control.take();
                        let end = code.map_or(SessionEnd::ExitedWithoutCode, |code| {
                            SessionEnd::Exited { code }
                        });
                        s.publish(SessionState::Ended(end), cx);
                    }
                    Err(error) => cx.emit(StationEvent::ClientError { generation, error }),
                }
            });
        })
        .detach();
    }

    fn client_failed(&mut self, generation: u64, error: ClientError, cx: &mut Context<Self>) {
        if self.snapshot.generation != generation {
            return;
        }
        cx.emit(StationEvent::ClientError { generation, error });
        self.heartbeat.take();
        if let Some(control) = &self.control {
            control.borrow().close();
        }
    }
    fn start_heartbeat(
        &mut self,
        generation: u64,
        send: impl Fn() -> hbs_engine_client::Reply<()> + 'static,
        cx: &mut Context<Self>,
    ) {
        let executor = cx.background_executor().clone();
        self.heartbeat_every(
            generation,
            send,
            move || executor.timer(Duration::from_millis(HEARTBEAT_INTERVAL_MS)),
            cx,
        );
    }

    /// The one foreground heartbeat task of `generation`: each time `interval` resolves, one
    /// `send` on the foreground while that generation is `Ready`; the first failed send ends
    /// it. The product's interval is the foreground executor's timer (`start_heartbeat`); the
    /// fixture `time_heartbeat` gives a test's (LOAD-3).
    pub(crate) fn heartbeat_every<F: Future<Output = ()> + 'static>(
        &mut self,
        generation: u64,
        send: impl Fn() -> hbs_engine_client::Reply<()> + 'static,
        interval: impl Fn() -> F + 'static,
        cx: &mut Context<Self>,
    ) {
        self.heartbeat = Some(cx.spawn(async move |this, cx| {
            loop {
                interval().await;
                let reply = this.update(cx, |s, _| {
                    if s.snapshot.generation != generation
                        || !matches!(s.snapshot.session, SessionState::Ready)
                    {
                        return None;
                    }
                    Some(send())
                });
                let Ok(Some(reply)) = reply else { break };
                if let Err(error) = reply.await {
                    let _ = this.update(cx, |s, cx| s.client_failed(generation, error, cx));
                    break;
                }
            }
        }));
    }

    pub fn abandon_session(&mut self, cx: &mut Context<Self>) -> Result<(), StationError> {
        if self.abandoned
            || matches!(
                self.snapshot.session,
                SessionState::Idle | SessionState::Ended(_)
            )
        {
            return Ok(());
        }
        self.abandoned = true;
        self.heartbeat.take();
        if let Some(handle) = &self.control {
            handle.borrow().close();
        }
        if matches!(
            self.snapshot.session,
            SessionState::Starting | SessionState::Ready
        ) {
            self.publish(SessionState::Ending, cx);
        }
        Ok(())
    }
    pub fn end_session(&mut self, cx: &mut Context<Self>) -> Result<(), StationError> {
        let ready = matches!(self.snapshot.session, SessionState::Ready);
        if !ready && !matches!(self.snapshot.session, SessionState::Starting) {
            return Err(StationError::NoSession);
        }
        self.heartbeat.take();
        self.publish(SessionState::Ending, cx);
        if ready {
            self.shutdown(self.snapshot.generation, cx);
        }
        Ok(())
    }
    fn shutdown(&self, generation: u64, cx: &mut Context<Self>) {
        let Some(control) = &self.control else { return };
        let reply = control.borrow_mut().shutdown();
        cx.spawn(async move |this, cx| {
            let result = reply.await;
            let _ = this.update(cx, |s, cx| {
                if s.snapshot.generation != generation {
                    return;
                }
                if let Err(error) = result {
                    cx.emit(StationEvent::ClientError { generation, error });
                }
                if let Some(handle) = &s.control {
                    handle.borrow().close();
                }
            });
        })
        .detach();
    }
}
impl Drop for Station {
    fn drop(&mut self) {
        if let Some(handle) = self.control.take() {
            handle.borrow().close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::channel::oneshot;
    use gpui::TestAppContext;
    use hbs_engine_client::EndReason;

    #[gpui::test]
    fn virtual_intervals_send_once_only_while_ready(cx: &mut TestAppContext) {
        use std::cell::Cell;

        let station = cx.new(|cx| Station::new(None, cx));
        let count = Rc::new(Cell::new(0));
        let executor = cx.executor();
        let period = Duration::from_millis(HEARTBEAT_INTERVAL_MS);
        let last_ms = Duration::from_millis(1);
        executor.advance_clock(4 * period);
        cx.run_until_parked();
        assert!(station.read_with(cx, |s, _| s.heartbeat.is_none()));
        assert_eq!(count.get(), 0);

        let sink = count.clone();
        station.update(cx, |s, cx| {
            s.publish(SessionState::Ready, cx);
            s.start_heartbeat(
                0,
                move || {
                    sink.set(sink.get() + 1);
                    Box::pin(futures::future::ready(Ok(())))
                },
                cx,
            );
        });
        cx.run_until_parked();
        for elapsed in 1..=4 {
            executor.advance_clock(period - last_ms);
            cx.run_until_parked();
            assert_eq!(count.get(), elapsed - 1);
            executor.advance_clock(last_ms);
            cx.run_until_parked();
            assert_eq!(count.get(), elapsed);
        }
        station
            .update(cx, |s, cx| s.abandon_session(cx))
            .unwrap_or_else(|error| panic!("abandon test session: {error:?}"));
        assert!(station.read_with(cx, |s, _| s.heartbeat.is_none()));
        executor.advance_clock(4 * period);
        cx.run_until_parked();
        assert_eq!(count.get(), 4);
    }

    #[gpui::test]
    fn eof_alone_never_reports_an_exit_or_replaces_a_newer_observation(cx: &mut TestAppContext) {
        for eof_first in [true, false] {
            let station = cx.new(|cx| Station::new(None, cx));
            let (send_eof, eof) = oneshot::channel();
            let (send_exit, exit) = oneshot::channel();
            station.update(cx, |s, cx| {
                s.publish(SessionState::Ready, cx);
                s.observe_lifetime(
                    0,
                    Box::pin(
                        async move { eof.await.unwrap_or_else(|e| panic!("control signal: {e}")) },
                    ),
                    Box::pin(
                        async move { exit.await.unwrap_or_else(|e| panic!("OS signal: {e}")) },
                    ),
                    cx,
                );
            });
            let reason = EngineEnd::Transport(EndReason::StdoutClosed);
            if eof_first {
                assert!(send_eof.send(reason.clone()).is_ok());
                cx.run_until_parked();
                assert_eq!(
                    station.read_with(cx, |s, _| s.snapshot()).session,
                    SessionState::ControlEnded(reason)
                );
                assert!(send_exit.send(Ok(Some(17))).is_ok());
            } else {
                assert!(send_exit.send(Ok(Some(17))).is_ok());
                cx.run_until_parked();
                assert!(send_eof.send(reason).is_ok());
            }
            cx.run_until_parked();
            assert_eq!(
                station.read_with(cx, |s, _| s.snapshot()).session,
                SessionState::Ended(SessionEnd::Exited { code: 17 })
            );
        }
    }
}
