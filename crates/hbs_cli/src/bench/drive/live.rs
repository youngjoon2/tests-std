use super::*;
use crate::bench::service::Response;
use hbs_engine::SessionControl;

impl Drive<'_, '_, '_> {
    pub(super) fn finish_round(&mut self) -> Result<bool, CliError> {
        self.commands.finish_round();
        let Output::Live(live) = &mut self.host else {
            return Ok(true);
        };
        self.commands = super::commands::Host::new(Vec::new());
        let was_run = live.running.is_some();
        if let Some(error) = &self.record_error {
            if !was_run {
                for end in self.engine.bench_channel_ends() {
                    crate::bench::observation::record(
                        &mut live.report,
                        &EventBody::EndState(end.clone()),
                    );
                    if matches!(
                        end.state,
                        hbs_record::EndState::Confirmed | hbs_record::EndState::Commanded
                    ) {
                        self.bound
                            .possibly_live
                            .retain(|c| c.role != end.role || c.channel != end.channel);
                    }
                }
            }
            if let Some(active) = live.manual.take() {
                live.env.mail.reply(active.id, Response::refusal(error));
            }
        } else {
            live.finish_manual(true)?;
        }
        if was_run && (!self.streams.is_empty() || self.pending.iter().any(|p| p.stream.is_some()))
        {
            live.retired_stream_messages.get_or_insert(0);
        }
        let failure = self
            .record_error
            .as_ref()
            .map(|_| "record_failed".to_owned());
        live.finish_run(self.record_error.take())?;
        let result = crate::bench::observation::final_state(&live.report);
        live.report.state = Known::Known(result);
        // [Close connection] ends at the best state the channels can reach (judgment D-10):
        // confirmed, or commanded where the device cannot confirm. The state stays as found.
        let reached = matches!(
            result,
            c::BenchPhase::SafeConfirmed | c::BenchPhase::SafeCommanded
        );
        let connected_after = !live.shutdown && !(live.closing && reached) && failure.is_none();
        if !connected_after {
            if let Some(detail) = failure {
                live.report.detail = Some(detail);
                if was_run {
                    live.report.state = Known::Known(c::BenchPhase::SafeUnconfirmed);
                }
            }
            return Ok(true);
        }
        self.effects
            .extend(self.engine.return_to_bench().map_err(CliError::Engine)?);
        if was_run && live.armed && live.urgent.is_none() && result == c::BenchPhase::SafeConfirmed
        {
            live.report.state = Known::Known(c::BenchPhase::Armed);
        }
        let now = self.equipment.link.now().map_err(CliError::Link)?;
        live.report.idle_time = self
            .engine
            .bench_idle_deadline()
            .map(|at| c::BenchIdleTime {
                observed_ns: now.0,
                deadline_ns: at.0,
            });
        live.publish()?;
        if let Some(id) = live.urgent.take() {
            live.reply(id);
        }
        if let Some(id) = live.normal.take() {
            live.reply(id);
        }
        live.closing = false;
        self.emergency = false;
        self.refused = false;
        self.wait = None;
        self.timers.clear();
        self.streams.clear();
        Ok(false)
    }
    pub(super) fn mail(&mut self, incoming: Mail) -> Result<(), CliError> {
        let now = self.now()?;
        let Output::Live(live) = &mut self.host else {
            return Err(error(hbs_schema::human_text!(
                "No session is connected to the bench request",
                "벤치 요청에 연결된 세션 없음"
            )));
        };
        let req = match incoming {
            Mail::Lost(reason) => {
                if live.shutdown {
                    return Ok(());
                }
                live.shutdown = true;
                live.begin_safety()?;
                return self.input(safety(SafetyInput::ControlLost { now, reason }));
            }
            Mail::Request(req) => *req,
        };
        let Request { id, command } = req;
        if command.session().is_none() {
            live.env.mail.reply(
                id,
                Response::Error(c::ErrorKind::Busy, Some("bench_connected".into()), None),
            );
            return Ok(());
        }
        if command.session() != Some(live.report.session) {
            let e = crate::bench::invalid(
                "stale_session",
                hbs_schema::human_text!(
                    "The bench generation of the request differs from the current connection",
                    "요청의 벤치 세대가 현재 연결과 다름"
                ),
            );
            if let Command::Start { bridge, .. } = command {
                live.env.mail.started_request(&id);
                crate::engine_control::finish_run(&bridge, Err(e), &mut live.diagnostics);
            } else {
                live.env.mail.reject(id, e);
            }
            return Ok(());
        }
        match command {
            Command::Manual(_) | Command::Arm(_) | Command::Permit(_) | Command::Start { .. } => {
                live.prepare(Request { id, command }, self.bound)
            }
            Command::Safe(_) | Command::Close(_) => {
                if live.urgent.is_some() {
                    live.env.mail.reply(
                        id,
                        Response::Error(c::ErrorKind::Busy, Some("safety_pending".into()), None),
                    );
                    return Ok(());
                }
                live.closing = matches!(command, Command::Close(_));
                live.urgent = Some(id);
                live.begin_safety()?;
                self.input(safety(SafetyInput::Control {
                    now,
                    control: SessionControl::Safety,
                }))
            }
            Command::Observe(connection) => {
                live.observing = true;
                live.env.mail.reply(id, Response::Monitoring(connection));
                Ok(())
            }
            Command::Keep(_) => {
                if live.busy() || !live.armed {
                    live.env.mail.reject(
                        id,
                        crate::bench::invalid(
                            "not_idle_armed",
                            hbs_schema::human_text!(
                                "No idle armed bench to keep",
                                "유지할 유휴 무장 없음"
                            ),
                        ),
                    );
                    return Ok(());
                }
                live.normal = Some(id.clone());
                if let Err(e) = self.input(safety(SafetyInput::Control {
                    now,
                    control: SessionControl::KeepArmed,
                })) && let Output::Live(l) = &mut self.host
                {
                    l.normal = None;
                    l.env.mail.reject(id, e);
                }
                Ok(())
            }
            _ => {
                live.env.mail.reply(
                    id,
                    Response::Error(c::ErrorKind::Busy, Some("bench_connected".into()), None),
                );
                Ok(())
            }
        }
    }
    pub(super) fn verified(&mut self, outcome: Result<Verified, CliError>) -> Result<(), CliError> {
        let now = self.now()?;
        let Output::Live(live) = &mut self.host else {
            return Err(error(hbs_schema::human_text!(
                "No bench to take the check result",
                "검사 결과를 받을 벤치 없음"
            )));
        };
        let (id, bridge, cancelled) = live.prepared()?.finish()?;
        let cancelled = cancelled || live.shutdown || live.urgent.is_some();
        if let Ok(Verified::SelectionChanged(e, next)) = outcome {
            // Replacing the opened configuration requires a new generation and a new saved plan.
            live.report.fingerprint = None;
            live.report.detail = crate::bench::service::control_error(&e).1;
            live.publish()?;
            if let Some(bridge) = bridge {
                crate::engine_control::finish_run(&bridge, Err(e), &mut live.diagnostics);
            } else {
                live.env.mail.reject(id, e);
            }
            if live.armed && !cancelled {
                live.begin_safety()?;
                let change = match next {
                    Some(fingerprint) => SafetyInput::FingerprintChanged { now, fingerprint },
                    None => SafetyInput::Control {
                        now,
                        control: SessionControl::Safety,
                    },
                };
                self.input(safety(change))?;
            }
            return Ok(());
        }
        if let Some(bridge) = bridge {
            let result = match outcome {
                Ok(Verified::Run(crate::run::RunOutcome::Prepared(mut run))) => {
                    let commands = std::mem::take(&mut run.prepared.commands);
                    match live.attach(
                        &mut self.engine,
                        *run,
                        bridge.clone(),
                        self.bound,
                        cancelled,
                    ) {
                        Ok(false) => return Ok(()),
                        Ok(true) => {
                            self.commands = super::commands::Host::new(commands);
                            let opened = self
                                .bound
                                .session
                                .devices
                                .iter()
                                .flat_map(|d| d.roles.iter().cloned())
                                .collect();
                            let started = self.input(Input::Started { now, opened });
                            if let Err(e) = started {
                                return self.storage_failed(e);
                            }
                            return Ok(());
                        }
                        Err(e) => {
                            crate::engine_control::finish_run(
                                &bridge,
                                Err(error(crate::text::bench_error(&e))),
                                &mut live.diagnostics,
                            );
                            return self.storage_failed(e);
                        }
                    }
                }
                Ok(Verified::Run(crate::run::RunOutcome::Finished(code))) => Ok(code),
                Err(e) => Err(e),
                _ => Err(error(hbs_schema::human_text!(
                    "The run input and the check result differ",
                    "실행 입력과 검사 결과가 다름"
                ))),
            };
            crate::engine_control::finish_run(&bridge, result, &mut live.diagnostics);
            return Ok(());
        }
        if let Ok(Verified::ManualRecordFailed(error)) = outcome {
            live.env.mail.reply(id, Response::refusal(&error));
            return self.storage_failed(error);
        }
        if let Ok(Verified::Manual(mut prepared)) = outcome {
            let admission = if cancelled {
                Err(crate::bench::invalid(
                    "preparation_cancelled",
                    cancelled_check(),
                ))
            } else {
                live.manual_position(&prepared.request)
            };
            if let Err(e) = admission {
                prepared.cancel(
                    hbs_record::BenchRefusalKind::SelectionRejected,
                    &crate::bench::localized(&e),
                )?;
                live.env.mail.reject(id, e);
                return Ok(());
            }
            prepared.call.now = now;
            let effects = match self
                .engine
                .handle(Input::Manual(Box::new(prepared.call.clone())))
            {
                Ok(effects) => effects,
                Err(e) => {
                    let e = CliError::Engine(e);
                    prepared.cancel(
                        hbs_record::BenchRefusalKind::SelectionRejected,
                        &crate::bench::localized(&e),
                    )?;
                    live.env.mail.reject(id, e);
                    return Ok(());
                }
            };
            let admitted = self.engine.manual_intervention_pending()
                || effects.iter().any(
                    |e| matches!(e,Effect::Record(EventBody::Manual(m)) if m.is_intervention()),
                );
            let has_manual = self.engine.manual_pending()
                || effects
                    .iter()
                    .any(|e| matches!(e, Effect::Record(EventBody::Manual(_))));
            self.effects.extend(effects);
            if !has_manual {
                let expired = hbs_schema::human_text!(
                    "The bench time limit expired before the manual request",
                    "수동 요청 전에 벤치 기한 만료"
                );
                prepared.cancel(hbs_record::BenchRefusalKind::ArmLost, &expired)?;
                live.env.mail.reject(id, error(expired));
                return Ok(());
            }
            match prepared.attach(live, id.clone(), admitted) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    live.env.mail.reject(id, error(crate::bench::localized(&e)));
                    return self.storage_failed(e);
                }
            }
        }
        if cancelled {
            live.env.mail.reject(
                id,
                crate::bench::invalid("preparation_cancelled", cancelled_check()),
            );
            return Ok(());
        }
        match outcome {
            Ok(Verified::ManualDenied(e)) => live.env.mail.reject(id, e),
            Ok(Verified::Arm(data)) => {
                let request = match crate::bench::interactive::approval(&data) {
                    Ok(req) => req,
                    Err(e) => {
                        live.env.mail.reject(id, e);
                        return Ok(());
                    }
                };
                live.normal = Some(id.clone());
                if let Err(e) = self.input(safety(SafetyInput::Arm { now, request }))
                    && let Output::Live(l) = &mut self.host
                {
                    l.normal = None;
                    l.env.mail.reject(id, e);
                }
            }
            Ok(Verified::Permit(data)) => {
                match live.permit(&self.engine, self.store, &self.equipment.owner, now, data) {
                    Ok(()) => live.reply(id),
                    Err(e) => live.env.mail.reject(id, e),
                }
            }
            Err(e) => {
                live.env.mail.reject(id, e);
                if live.armed {
                    live.begin_safety()?;
                    self.input(safety(SafetyInput::Control {
                        now,
                        control: SessionControl::Safety,
                    }))?;
                }
            }
            _ => live.env.mail.reject(
                id,
                error(hbs_schema::human_text!(
                    "The request and the check result differ",
                    "요청과 검사 결과가 다름"
                )),
            ),
        }
        Ok(())
    }
}

/// The refusal of a request whose input check a safety request or a disarm made void.
fn cancelled_check() -> hbs_schema::language::LocalizedText {
    hbs_schema::human_text!(
        "A safety request or a disarm during the input check",
        "입력 검사 중 안전 요청 또는 무장 해제"
    )
}
