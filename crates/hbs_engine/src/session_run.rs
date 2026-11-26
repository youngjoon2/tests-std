//! Driving private session transitions from timestamped host facts.

use crate::arming::{Arming, Operation, Pending as ArmingPending};
use crate::guard;
use crate::run::{Context, Pending, Run, Stage, unexpected};
use crate::session::{Session, after, reason};
use crate::{
    CallCause, CallReply, CallSerial, Effect, EngineError, ExchangeOutcome, Invalidation,
    SafetyEffect, SafetyInput, SessionControl,
};
use hbs_record::{ArmEvent, ArmState, ControlLostEvent, EventBody, RevocationReason};
use hbs_schema::{Detail, Name, Nanos, TimeSpan};

fn arm_refused(cx: &Context, now: Nanos, detail: Detail, out: &mut Vec<Effect>) {
    out.push(Effect::Record(EventBody::Arm(ArmEvent {
        state: ArmState::Refused,
        reason: Some(detail),
        at: now,
        clock: cx.clock(),
    })));
}

impl Run {
    pub(crate) fn session_mut(&mut self) -> Result<&mut Session, EngineError> {
        self.session
            .as_mut()
            .ok_or_else(|| unexpected("this input requires an opened arming session"))
    }

    fn session_time(&mut self, now: Nanos) -> Result<(), EngineError> {
        if now < self.now {
            return Err(unexpected("session time moved backwards"));
        }
        self.now = now;
        Ok(())
    }

    pub(crate) fn safety_input(
        &mut self,
        cx: &Context,
        input: SafetyInput,
    ) -> Result<Vec<Effect>, EngineError> {
        let mut out = Vec::new();
        match input {
            SafetyInput::SessionOpened { now, session } => {
                if !cx.config.requires_arming()
                    || !matches!(self.stage, Stage::Unstarted)
                    || self.session.is_some()
                {
                    return Err(unexpected(
                        "SessionOpened applies once to an unstarted rehearsal session",
                    ));
                }
                self.session_time(now)?;
                let mut session = Session::new(cx, session)?;
                self.opened = session.opened.clone();
                session.store_plans(now, &mut out)?;
                self.session = Some(session);
            }
            SafetyInput::PlanStored {
                now,
                device,
                revision,
                outcome,
            } => {
                self.session_time(now)?;
                self.plan_result(cx, &device, revision, outcome, &mut out)?;
                self.session_mut()?.store_plans(now, &mut out)?;
            }
            SafetyInput::Arm { now, request } => {
                self.session_time(now)?;
                if !matches!(
                    self.pending,
                    Pending::Nothing | Pending::Wait { .. } | Pending::Person { .. }
                ) || self.authorization.is_some()
                    || self.safety.is_some()
                {
                    return Err(unexpected("arming cannot overlap another device exchange"));
                }
                let session = self.session_mut()?;
                if session.armed() || session.arming.is_some() {
                    return Err(unexpected("the session is armed or already arming"));
                }
                match Arming::new(cx, session, request) {
                    Ok(arming) => session.arming = Some(Box::new(arming)),
                    Err(detail) => arm_refused(cx, now, detail, &mut out),
                }
                self.advance_arming(cx, &mut out)?;
            }
            SafetyInput::HealthResult {
                device,
                outcome,
                healthy,
                detail,
                at,
            } => {
                if self.safety.is_some() {
                    arm_refused(
                        cx,
                        at.end,
                        reason(
                            "arming_interrupted",
                            format!(
                                "health result {}: {outcome:?}; healthy={healthy:?}; {detail:?}",
                                device.as_str()
                            ),
                        ),
                        &mut out,
                    );
                    self.interrupted_health(cx, device, at, &mut out)?;
                    return Ok(out);
                }
                let arming = self
                    .session_mut()?
                    .arming
                    .as_mut()
                    .ok_or_else(|| unexpected("no health check is pending"))?;
                let Some(ArmingPending::Health {
                    device: pending,
                    sent,
                }) = &arming.pending
                else {
                    return Err(unexpected("no health check is pending"));
                };
                if *pending != device || at.start < *sent || at.end < at.start || at.end < self.now
                {
                    return Err(unexpected("health reply does not match its check"));
                }
                self.now = at.end;
                let arming = self
                    .session_mut()?
                    .arming
                    .as_mut()
                    .ok_or_else(|| unexpected("arming disappeared"))?;
                arming.pending = None;
                arming.notes.push(format!(
                    "{}: health={healthy:?}; {outcome:?}; {detail:?}",
                    device.as_str()
                ));
                if outcome != ExchangeOutcome::Done || healthy != Some(true) {
                    arming.fail(reason(
                        "health_unconfirmed",
                        format!("{}: {outcome:?}; {detail:?}", device.as_str()),
                    ));
                }
                self.advance_arming(cx, &mut out)?;
            }
            SafetyInput::FingerprintChanged { now, fingerprint } => {
                self.session_time(now)?;
                if self.session_mut()?.fingerprint(fingerprint) {
                    self.session_mut()?.revoke(
                        cx,
                        now,
                        RevocationReason::FingerprintChanged,
                        &mut out,
                    );
                    self.session_mut()?.invalidate_all()?;
                    self.emergency =
                        Some(reason("fingerprint_changed", "safety declarations changed"));
                }
            }
            SafetyInput::JournalResult {
                serial,
                now,
                result,
            } => {
                self.session_time(now)?;
                self.journal_result(cx, serial, now, result, &mut out)?;
            }
            SafetyInput::Safed {
                device,
                outcome,
                channels,
                at,
            } => self.session_safed(cx, device, outcome, channels, at, &mut out)?,
            SafetyInput::AdapterEnded {
                now,
                connection,
                outcome,
            } => {
                self.session_time(now)?;
                self.adapter_ended(cx, connection, outcome, &mut out)?;
            }
            SafetyInput::Restarted {
                now,
                connection,
                outcome,
                devices,
            } => {
                self.session_time(now)?;
                self.restarted(cx, connection, outcome, devices, &mut out)?;
            }
            SafetyInput::RecordFailed { now, detail } => {
                self.session_time(now)?;
                self.record_failed = true;
                self.emergency = Some(detail);
            }
            SafetyInput::ControlLost { now, reason: loss } => {
                self.session_time(now)?;
                let (step, engine_release) = match &self.stage {
                    crate::run::Stage::Walking(walk) => (
                        crate::walk::control_loss_step(walk, cx)?,
                        crate::walk::release_scope(walk),
                    ),
                    _ => (None, None),
                };
                let cleanup = engine_release.is_some()
                    || step
                        .as_ref()
                        .is_some_and(|step| step.path.contains(&hbs_schema::ScopeSeg::Teardown));
                out.push(Effect::Record(EventBody::ControlLost(ControlLostEvent {
                    reason: loss,
                    step,
                    engine_release,
                    at: now,
                    clock: cx.clock(),
                })));
                self.control
                    .end(hbs_record::NotRunReason::ControlLost, self.now);
                if cleanup {
                    // Cleanup is already bounded by its one absolute deadline. A control
                    // loss marks that cleanup but still lets its remaining releases run.
                    if let Some(session) = &mut self.session {
                        session.revoke(cx, now, RevocationReason::SafetyRequested, &mut out);
                    }
                    self.control.stops = self.control.stops.max(1);
                    // Nobody is left to resume a pause, and the revocation dropped its limit:
                    // the cleanup goes on at once (design 7, control EOF; FR-FNA-1).
                    self.end_pause(cx, &mut out);
                } else {
                    self.emergency = Some(reason("control_lost", loss.as_str()));
                    self.emergency_end = Some(hbs_record::NotRunReason::ControlLost);
                }
            }
            SafetyInput::Suspend { now } => {
                self.session_time(now)?;
                if let Some(session) = &mut self.session {
                    session.revoke(cx, now, RevocationReason::Suspended, &mut out);
                }
                self.control
                    .end(hbs_record::NotRunReason::Suspended, self.now);
                self.emergency = Some(reason("suspended", "host is suspending"));
                self.emergency_end = Some(hbs_record::NotRunReason::Suspended);
            }
            SafetyInput::Invalidated {
                now,
                device,
                reason: invalidation,
            } => {
                self.session_time(now)?;
                let session = self
                    .session
                    .as_mut()
                    .ok_or_else(|| unexpected("invalidation requires a session"))?;
                let state = session
                    .devices
                    .iter_mut()
                    .find(|d| d.description.name == device)
                    .ok_or_else(|| unexpected("invalidation names no device"))?;
                state.generation = state
                    .generation
                    .checked_add(1)
                    .ok_or_else(|| unexpected("device freshness generation exhausted"))?;
                if invalidation == Invalidation::UsbReattached {
                    let detail = reason(
                        "usb_reattached",
                        format!(
                            "{}: previous channel identity is no longer known",
                            device.as_str()
                        ),
                    );
                    state.unavailable = Some(detail.clone());
                    for role in &state.description.roles {
                        if state.plan.iter().any(|entry| {
                            role.endpoint == entry.endpoint
                                && role.channels.contains(&entry.channel)
                        }) {
                            self.ended.retain(|ended| *ended != role.role);
                            for channel in &role.channels {
                                out.push(Effect::Record(EventBody::EndState(
                                    hbs_record::EndStateEvent {
                                        role: role.role.clone(),
                                        channel: channel.clone(),
                                        state: hbs_record::EndState::Unknown,
                                        reason: Some(detail.clone()),
                                    },
                                )));
                            }
                            self.ended.push(role.role.clone());
                        }
                    }
                    out.push(Effect::Record(EventBody::Fault(hbs_record::FaultEvent {
                        kind: hbs_record::FaultKind::PortLost,
                        detail: Some(detail),
                        at: Some(now),
                        clock: Some(cx.clock()),
                    })));
                }
                self.identified = false;
                if matches!(
                    invalidation,
                    Invalidation::Reconnected | Invalidation::UsbReattached
                ) {
                    self.session_mut()?
                        .revoke(cx, now, RevocationReason::ConnectionLost, &mut out);
                    self.emergency = Some(reason(
                        "connection_changed",
                        format!("{}: {invalidation:?}", device.as_str()),
                    ));
                }
            }
            SafetyInput::ConnectionFailed {
                now,
                connection,
                failure,
                outstanding,
                detail,
            } => {
                self.session_time(now)?;
                self.connection_failed(cx, connection, failure, outstanding, detail, &mut out)?;
            }
            SafetyInput::Control { now, control } => {
                self.session_time(now)?;
                self.control(cx, control, &mut out)?;
            }
            SafetyInput::Console { now, event } => {
                self.session_time(now)?;
                let control = if matches!(
                    event,
                    crate::ConsoleEvent::Interrupt | crate::ConsoleEvent::Break
                ) {
                    SessionControl::Stop
                } else {
                    SessionControl::Safety
                };
                self.control(cx, control, &mut out)?;
            }
            SafetyInput::KickRejected {
                now,
                device,
                detail,
            } => {
                let connection = self
                    .session_mut()?
                    .devices
                    .iter()
                    .find(|d| d.description.name == device)
                    .ok_or_else(|| unexpected("kick refusal names no device"))?
                    .description
                    .connection
                    .clone();
                // A queued refusal carries the notification's send time.
                self.now = self.now.max(now);
                self.begin_scoped_safety(cx, Some(detail), None, Some(&connection), &mut out)?;
            }
            SafetyInput::Wake { now } => {
                self.session_time(now)?;
                self.session_wake(cx, &mut out)?;
            }
        }
        self.advance(cx, &mut out)?;
        Ok(out)
    }

    pub(crate) fn arming_reply(
        &mut self,
        cx: &Context,
        serial: CallSerial,
        reply: CallReply,
        at: TimeSpan,
    ) -> Result<Vec<Effect>, EngineError> {
        let now = self.now;
        let arming = self
            .session_mut()?
            .arming
            .as_mut()
            .ok_or_else(|| unexpected("no arming call is pending"))?;
        let Some(ArmingPending::Call {
            serial: pending,
            sent,
            operation,
        }) = &arming.pending
        else {
            return Err(unexpected("no arming call is pending"));
        };
        if *pending != serial || at.start < *sent || at.end < at.start || at.end < now {
            return Err(unexpected("arming reply does not match its call"));
        }
        let operation = operation.clone();
        arming.pending = None;
        let watchdog = arming.answer(cx, operation, &reply)?;
        self.now = at.end;
        let mut out = Vec::new();
        if let Some(role) = watchdog {
            self.session_mut()?
                .start_watchdog_kicks(&role, at.end, &mut out)?;
        }
        self.advance_arming(cx, &mut out)?;
        self.advance(cx, &mut out)?;
        Ok(out)
    }

    fn advance_arming(&mut self, cx: &Context, out: &mut Vec<Effect>) -> Result<(), EngineError> {
        loop {
            let Some(session) = self.session.as_mut() else {
                return Ok(());
            };
            let Some(mut arming) = session.arming.take() else {
                return Ok(());
            };
            if arming.pending.is_some() {
                session.arming = Some(arming);
                return Ok(());
            }
            let Some(operation) = arming.next() else {
                if let Some(mut detail) = arming.failure {
                    session.stop_kicks();
                    detail.text = Some(arming.notes.join("; "));
                    arm_refused(cx, self.now, detail, out);
                    // Failed restoration never confers authority; safety work follows in the
                    // session safety controller even if the arming refusal cannot be recorded.
                    if arming.restoration_failed {
                        self.emergency = Some(reason(
                            "protection_restore_failed",
                            "protection restoration was not confirmed",
                        ));
                    }
                } else {
                    session.arm_complete(
                        matches!(self.stage, Stage::Unstarted),
                        cx,
                        self.now,
                        reason("arming_checks", arming.notes.join("; ")),
                        out,
                    )?;
                    for role in arming.approved_watchdogs() {
                        session.start_watchdog_kicks(role, self.now, out)?;
                    }
                }
                return Ok(());
            };
            if let Operation::Health(device) = operation {
                arming.pending = Some(ArmingPending::Health {
                    device: device.clone(),
                    sent: self.now,
                });
                session.arming = Some(arming);
                let connection = &session
                    .devices
                    .iter()
                    .find(|d| d.description.name == device)
                    .ok_or_else(|| unexpected("health device disappeared"))?
                    .description
                    .connection;
                let deadline_ms = session
                    .description
                    .connections
                    .iter()
                    .find(|c| c.name == *connection)
                    .ok_or_else(|| unexpected("health has no connection"))?
                    .request_deadline_ms;
                out.push(Effect::Safety(SafetyEffect::Health { device }));
                out.push(Effect::Safety(SafetyEffect::WakeAt {
                    at: after(self.now, deadline_ms)?,
                }));
                return Ok(());
            }
            let (index, read, restore) = match &operation {
                Operation::Read { check, restore, .. } => (*check, true, *restore),
                Operation::Write { check, restore } => (*check, false, *restore),
                Operation::Health(_) => return Err(unexpected("health was not dispatched")),
            };
            let check = &arming.checks[index];
            let ask = cx.ask(&self.opened, Some(session), &check.role)?;
            let cleared = if read {
                let reading = check
                    .reading
                    .as_ref()
                    .ok_or_else(|| unexpected("readback was not declared"))?;
                guard::read(&ask, reading, &[], CallCause::Arming, None)
            } else {
                let verb = ask
                    .kind
                    .verb(&check.verb)
                    .ok_or_else(|| unexpected("protection action was not declared"))?;
                guard::arming(&ask, verb, arming.arguments(index, restore))
            };
            let cleared = match cleared {
                Ok(cleared) => cleared,
                Err(error) => {
                    arming.fail(reason(
                        "protection_unconfirmed",
                        format!("guard: {error:?}"),
                    ));
                    session.arming = Some(arming);
                    continue;
                }
            };
            let device = session
                .device(&check.role)
                .ok_or_else(|| unexpected("arming role has no device"))?;
            let deadline_ms = session
                .description
                .connections
                .iter()
                .find(|c| c.name == device.description.connection)
                .ok_or_else(|| unexpected("arming connection missing"))?
                .request_deadline_ms;
            self.calls = self
                .calls
                .checked_add(1)
                .ok_or_else(|| unexpected("call serial exhausted"))?;
            let serial = CallSerial(self.calls);
            arming.pending = Some(ArmingPending::Call {
                serial,
                sent: self.now,
                operation,
            });
            session.arming = Some(arming);
            out.push(Effect::Call {
                call: cleared.call(serial),
                deadline_ms,
            });
            out.push(Effect::Safety(SafetyEffect::WakeAt {
                at: after(self.now, deadline_ms)?,
            }));
            return Ok(());
        }
    }

    pub(crate) fn plan_result(
        &mut self,
        cx: &Context,
        device: &Name,
        revision: u64,
        outcome: ExchangeOutcome,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        self.session_mut()?.stored(device, revision, &outcome)?;
        let state = self
            .session_mut()?
            .devices
            .iter()
            .find(|d| d.description.name == *device)
            .ok_or_else(|| unexpected("stored device disappeared"))?;
        let (outcome, detail) = crate::run::exchange_of(outcome);
        for role in &state.description.roles {
            let plan: Vec<_> = state
                .plan
                .iter()
                .filter(|entry| {
                    role.endpoint == entry.endpoint && role.channels.contains(&entry.channel)
                })
                .map(crate::SessionPlanEntry::record)
                .collect();
            let nothing = if plan.is_empty() {
                match &cx.role(&role.role)?.safe {
                    crate::fit::SafeFit::Nothing(position) => {
                        Some(hbs_record::SafeNothing::Position(position.clone()))
                    }
                    crate::fit::SafeFit::NoneDeclared => {
                        Some(hbs_record::SafeNothing::NoneDeclared)
                    }
                    _ => None,
                }
            } else {
                None
            };
            out.push(Effect::Record(EventBody::SafePlan(
                hbs_record::SafePlanEvent {
                    role: role.role.clone(),
                    revision,
                    plan,
                    nothing,
                    outcome,
                    detail: detail.clone(),
                },
            )));
        }
        if self.authorization.is_some()
            && let Some(detail) = detail
        {
            self.control
                .end(hbs_record::NotRunReason::SafePlanUnstored, self.now);
            self.emergency = Some(detail);
            self.emergency_end = Some(hbs_record::NotRunReason::SafePlanUnstored);
        }
        Ok(())
    }

    fn session_wake(&mut self, cx: &Context, out: &mut Vec<Effect>) -> Result<(), EngineError> {
        let now = self.now;
        if self.session.is_none() {
            if self.control.cancel_at.is_some_and(|at| now >= at) {
                self.control.cancel_at = None;
                let detail = reason("deadline", "simulator interruption deadline expired");
                if matches!(self.pending, Pending::SafePlan { .. }) {
                    self.control.simulator_safety = false;
                    self.port_lost(
                        cx,
                        detail,
                        now,
                        crate::Outstanding::Written(crate::UnknownCause::Deadline),
                        out,
                    )?;
                } else if matches!(
                    self.pending,
                    Pending::Call { .. } | Pending::Subscribe { .. } | Pending::Mark { .. }
                ) {
                    let pending = std::mem::replace(&mut self.pending, Pending::Nothing);
                    self.lost_exchange(
                        cx,
                        pending,
                        crate::Outstanding::Written(crate::UnknownCause::Deadline),
                        detail,
                        out,
                    )?;
                }
            } else if !self.control.simulator_safety {
                return Err(unexpected("the simulator has no safety wake pending"));
            }
            return Ok(());
        }
        let expired: Vec<_> = self
            .session_mut()?
            .devices
            .iter()
            .filter(|device| device.storing && device.store_until.is_some_and(|at| now >= at))
            .map(|device| (device.description.name.clone(), device.revision))
            .collect();
        for (device, revision) in expired {
            self.plan_result(
                cx,
                &device,
                revision,
                ExchangeOutcome::Unknown {
                    cause: crate::UnknownCause::Deadline,
                    detail: reason("deadline", "safe plan storage result did not arrive"),
                },
                out,
            )?;
        }
        let session = self.session_mut()?;
        if session.idle_at.is_some_and(|at| now >= at)
            || session.pause_at.is_some_and(|at| now >= at)
        {
            let why = if session.pause_at.is_some_and(|at| now >= at) {
                RevocationReason::PauseExpired
            } else {
                RevocationReason::IdleExpired
            };
            session.revoke(cx, now, why, out);
            let end = crate::control::expired(why);
            self.control.end(end, self.now);
            self.emergency = Some(reason(why.as_str(), "session duration expired"));
            self.emergency_end = Some(end);
            return Ok(());
        }
        if session.kick_at.is_some_and(|at| now >= at) {
            for device in &session.devices {
                if device.kicks_enabled {
                    out.push(Effect::Safety(SafetyEffect::Kick {
                        device: device.description.name.clone(),
                    }));
                }
            }
            session.kick_at = Some(after(now, crate::KICK_PERIOD_MS)?);
        }
        if let Some(at) = [session.idle_at, session.pause_at, session.kick_at]
            .into_iter()
            .flatten()
            .min()
        {
            out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
        }
        if let Some(arming) = session.arming.as_mut() {
            let deadline = match &arming.pending {
                Some(ArmingPending::Health { sent, device }) => {
                    let description = session
                        .devices
                        .iter()
                        .find(|d| d.description.name == *device)
                        .ok_or_else(|| unexpected("health device disappeared"))?;
                    let connection = session
                        .description
                        .connections
                        .iter()
                        .find(|c| c.name == description.description.connection)
                        .ok_or_else(|| unexpected("health connection disappeared"))?;
                    Some((
                        after(*sent, connection.request_deadline_ms)?,
                        connection.name.clone(),
                    ))
                }
                Some(ArmingPending::Call {
                    sent, operation, ..
                }) => {
                    let index = match operation {
                        Operation::Read { check, .. } | Operation::Write { check, .. } => *check,
                        Operation::Health(_) => return Err(unexpected("health is not a call")),
                    };
                    let role = &arming.checks[index].role;
                    let device = session
                        .devices
                        .iter()
                        .find(|d| d.description.roles.iter().any(|r| r.role == *role))
                        .ok_or_else(|| unexpected("arming role disappeared"))?;
                    let connection = session
                        .description
                        .connections
                        .iter()
                        .find(|c| c.name == device.description.connection)
                        .ok_or_else(|| unexpected("arming connection disappeared"))?;
                    Some((
                        after(*sent, connection.request_deadline_ms)?,
                        connection.name.clone(),
                    ))
                }
                None => None,
            };
            if let Some((_, device)) = deadline.filter(|(at, _)| now >= *at) {
                self.emergency = Some(reason("arming_deadline", device.as_str()));
            }
        }
        Ok(())
    }
}
