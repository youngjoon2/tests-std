//! One bounded safety sequence per connection. Every transition consumes a host fact.

use crate::fit::SafeFit;
use crate::run::{CallLine, Context, Pending, Run, Stage, exchange_of, unexpected};
use crate::session::{after, reason};
use crate::{
    CallCause, CallReply, CallSerial, Effect, EngineError, ExchangeOutcome, JournalChange,
    JournalSettlement, RunEnd, SafeChannelResult, SafetyEffect, SessionDevice, SessionSafeResult,
    T1_MS, T2_MS,
};
use hbs_record::{
    ConnectionAction, ConnectionEvent, EndState, EndStateEvent, EventBody, Flow, LadderEvent,
    LadderStep, ReadCause, RevocationReason, SafeChannelLine, SafeEvent,
};
use hbs_schema::{Detail, Name, Nanos, TimeSpan};
use std::collections::VecDeque;

#[derive(Clone, Debug)]
enum Phase {
    Ready {
        at: Nanos,
    },
    Cancelled {
        serial: CallSerial,
        sent: Nanos,
        line: Option<CallLine>,
        until: Nanos,
    },
    Health {
        device: Name,
        sent: Nanos,
        until: Nanos,
    },
    Stream {
        pending: Pending,
        until: Nanos,
    },
    Safe {
        device: Name,
        sent: Nanos,
        until: Nanos,
    },
    Confirm {
        device: Name,
        roles: Vec<Name>,
        channels: Vec<SessionSafeResult>,
        until: Nanos,
    },
    Reading {
        device: Name,
        roles: Vec<Name>,
        channels: Vec<SessionSafeResult>,
        role: Name,
        serial: CallSerial,
        sent: Nanos,
        until: Nanos,
        line: CallLine,
    },
    WaitT1 {
        until: Nanos,
    },
    Ending {
        until: Nanos,
    },
    Restarting {
        until: Nanos,
    },
    Restoring {
        until: Nanos,
    },
    WaitT2 {
        until: Nanos,
    },
    /// The ladder closed this connection's channels unknown at the deadline of its
    /// `end_adapter` or `restart_safe_only` step, and the host's one answer to that step is
    /// still owed. It comes late (the link bounds the attempt); the run ends after it, so that
    /// the record holds it and no adapter it opened is left running (ENG-LATE).
    Late {
        owed: Owed,
    },
    /// A late restart opened the connection. The engine sends it nothing and has asked the host
    /// to end its adapter; that end's answer is owed (ENG-LATE).
    Closing,
    Done,
}

/// The step whose answer a [`Phase::Late`] lane still owes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owed {
    End,
    Restart,
}

#[derive(Clone, Debug)]
struct Lane {
    connection: Name,
    devices: Vec<Name>,
    next: usize,
    phase: Phase,
    restarted: bool,
    request_ms: u64,
    cause: Option<Detail>,
    round_origin: Option<Nanos>,
    confirmations: VecDeque<(Name, Vec<Name>, Vec<SessionSafeResult>)>,
    confirmation_until: Option<Nanos>,
    /// The T2 end of a safe request of the restarted round that did not end `done`: the lane
    /// waits for it after its other devices, then ends the rest unknown.
    failed_until: Option<Nanos>,
}

/// The cause kind of a device whose adapter the ladder ended with none open since
/// (`hbs_engine.md` 17.9.1, ENG-LATE fix round 1).
pub(crate) const ADAPTER_ENDED: &str = "adapter_ended";

#[derive(Clone, Debug)]
pub(crate) struct Safety {
    lanes: Vec<Lane>,
    abnormal: bool,
    /// Flow for the scopes still open while pending exchanges settle.
    leave_flow: Flow,
}

fn mark(
    cx: &Context,
    connection: &Name,
    step: LadderStep,
    now: Nanos,
    deadline: Option<Nanos>,
    detail: Option<Detail>,
    out: &mut Vec<Effect>,
) {
    out.push(Effect::Record(EventBody::Ladder(LadderEvent {
        connection: connection.as_str().to_owned(),
        step,
        at: now,
        deadline,
        clock: cx.clock(),
        detail,
    })));
}

fn valid_span(now: Nanos, sent: Nanos, at: TimeSpan) -> Result<(), EngineError> {
    if at.start < sent || at.end < at.start || at.end < now {
        Err(unexpected(
            "safety reply interval does not match the pending request",
        ))
    } else {
        Ok(())
    }
}

fn lost_outcome(
    outstanding: crate::Outstanding,
    detail: Detail,
) -> Result<ExchangeOutcome, EngineError> {
    match outstanding {
        crate::Outstanding::NotWritten => Ok(ExchangeOutcome::NotSent { detail }),
        crate::Outstanding::Written(
            cause @ (crate::UnknownCause::Deadline | crate::UnknownCause::ReplyLost),
        ) => Ok(ExchangeOutcome::Unknown { cause, detail }),
        _ => Err(unexpected("invalid loss cause for a pending request")),
    }
}

impl Run {
    pub(crate) fn begin_safety(
        &mut self,
        cx: &Context,
        detail: Option<Detail>,
        end: Option<hbs_record::NotRunReason>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        self.begin_scoped_safety(cx, detail, end, None, out)
    }

    /// The safety sequence of the run, for `detail` when something ended the run. `end` is the
    /// end the place that set it named and accepted there (a "make safe", a lost control side,
    /// a suspend, ...); without one, `detail` is an error that ended the run, accepted here as
    /// `run_error` (FX-ENG4; FX-ENG5: named, so that an end accepted after the run's end is not
    /// taken for an error of its own).
    pub(crate) fn begin_scoped_safety(
        &mut self,
        cx: &Context,
        detail: Option<Detail>,
        end: Option<hbs_record::NotRunReason>,
        affected: Option<&Name>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        // An error that ends the run with its safety sequence; the ends that have a reason of
        // their own said it before they came here (FX-ENG4). Its `run_end` line, when it is the
        // run's end or a later end that cut the walk, before anything of the sequence (FX-END,
        // FX-ENG5).
        if detail.is_some() {
            if end.is_none() {
                self.control
                    .end(hbs_record::NotRunReason::RunError, self.now);
            }
            self.say_end(cx, out)?;
        }
        if let Some(safety) = &mut self.safety {
            if let (Some(connection), Some(cause)) = (affected, &detail)
                && let Some(lane) = safety
                    .lanes
                    .iter_mut()
                    .find(|lane| lane.connection == *connection)
            {
                lane.cause = Some(cause.clone());
            }
            if detail.is_some() {
                safety.abnormal = true;
                if let Some(session) = &mut self.session {
                    session.revoke(cx, self.now, RevocationReason::SafetyRequested, out);
                }
            }
            return Ok(());
        }
        self.interrupt_manual(cx, detail.as_ref(), out);
        if let Some(mut active) = self.command.take() {
            let cause = detail
                .clone()
                .unwrap_or_else(|| reason("interrupted", "command interrupted by safety"));
            let terminal = if matches!(self.pending, Pending::Call { .. }) {
                crate::command::Terminal::Unknown(cause)
            } else {
                crate::command::Terminal::NotSent(cause)
            };
            active.close_device_callback(terminal, out);
            crate::command::send(
                out,
                crate::command::Effect::Cancel(active.launch.invocation),
            );
        }
        self.completed_release_ends(cx, out)?;
        let Some(session) = self.session.as_mut() else {
            return self.simulator_safety(cx, out);
        };
        let abnormal = detail.is_some() || self.control.stops != 0;
        if detail.is_some() {
            session.revoke(cx, self.now, RevocationReason::SafetyRequested, out);
        }
        let arming = session.arming.take();
        if arming.is_some() {
            out.push(Effect::Record(EventBody::Arm(hbs_record::ArmEvent {
                state: hbs_record::ArmState::Refused,
                reason: Some(
                    detail
                        .as_ref()
                        .filter(|d| d.kind == "arming_deadline")
                        .cloned()
                        .unwrap_or_else(|| {
                            reason(
                                "arming_interrupted",
                                "safety interrupted arming; outstanding results remain unknown",
                            )
                        }),
                ),
                at: self.now,
                clock: cx.clock(),
            })));
        }
        if let Some(authorization) = self.authorization.take() {
            let cause = detail.clone().unwrap_or_else(|| {
                reason(
                    "interrupted",
                    "safety interrupted authorization before send",
                )
            });
            out.push(authorization.not_sent(cx, self.now, cause));
        }
        let mut pending = std::mem::replace(&mut self.pending, Pending::Nothing);
        let mut lanes = Vec::new();
        for connection in &session.description.connections {
            let lane_cause = detail
                .as_ref()
                .filter(|_| affected.is_none_or(|name| *name == connection.name))
                .cloned();
            let mut devices: Vec<_> = session
                .devices
                .iter()
                .filter(|d| d.description.connection == connection.name)
                .collect();
            devices.sort_by_key(|d| d.plan.iter().map(|e| e.delay_ms).min());
            let names = devices.iter().map(|d| d.description.name.clone()).collect();
            let mut phase = Phase::Ready { at: self.now };
            if let Pending::Call { line, .. } = &pending {
                let role = line.role();
                if session
                    .device(role)
                    .is_some_and(|d| d.description.connection == connection.name)
                {
                    let grace = devices
                        .iter()
                        .flat_map(|d| &d.plan)
                        .map(|e| e.grace_ms)
                        .max()
                        .unwrap_or(0);
                    let Pending::Call { serial, sent, line } =
                        std::mem::replace(&mut pending, Pending::Nothing)
                    else {
                        return Err(unexpected("pending call disappeared"));
                    };
                    let until = after(self.now, connection.request_deadline_ms.max(T1_MS))?
                        .max(after(sent, grace)?);
                    out.push(Effect::Safety(SafetyEffect::Cancel {
                        connection: connection.name.clone(),
                        serial,
                    }));
                    mark(
                        cx,
                        &connection.name,
                        LadderStep::Cancel,
                        self.now,
                        Some(until),
                        lane_cause.clone(),
                        out,
                    );
                    mark(
                        cx,
                        &connection.name,
                        LadderStep::WaitT1,
                        self.now,
                        Some(until),
                        None,
                        out,
                    );
                    phase = Phase::Cancelled {
                        serial,
                        sent,
                        line: Some(line),
                        until,
                    };
                }
            }
            if let Pending::Subscribe { stream, .. } | Pending::Mark { stream, .. } = &pending {
                let here = self
                    .streams
                    .get(stream.0.saturating_sub(1) as usize)
                    .and_then(|s| session.device(&s.role))
                    .is_some_and(|d| d.description.connection == connection.name);
                if here {
                    let until = after(self.now, connection.request_deadline_ms.max(T1_MS))?;
                    phase = Phase::Stream {
                        pending: std::mem::replace(&mut pending, Pending::Nothing),
                        until,
                    };
                    mark(
                        cx,
                        &connection.name,
                        LadderStep::WaitT1,
                        self.now,
                        Some(until),
                        lane_cause.clone(),
                        out,
                    );
                }
            }
            if let Some(arming) = &arming {
                match &arming.pending {
                    Some(crate::arming::Pending::Call {
                        serial,
                        sent,
                        operation,
                    }) => {
                        let index = match operation {
                            crate::arming::Operation::Read { check, .. }
                            | crate::arming::Operation::Write { check, .. } => *check,
                            crate::arming::Operation::Health(_) => {
                                return Err(unexpected("arming health cannot be a verb call"));
                            }
                        };
                        if session
                            .device(&arming.checks[index].role)
                            .is_some_and(|device| device.description.connection == connection.name)
                        {
                            let until = after(self.now, connection.request_deadline_ms.max(T1_MS))?;
                            out.push(Effect::Safety(SafetyEffect::Cancel {
                                connection: connection.name.clone(),
                                serial: *serial,
                            }));
                            mark(
                                cx,
                                &connection.name,
                                LadderStep::Cancel,
                                self.now,
                                Some(until),
                                None,
                                out,
                            );
                            mark(
                                cx,
                                &connection.name,
                                LadderStep::WaitT1,
                                self.now,
                                Some(until),
                                None,
                                out,
                            );
                            phase = Phase::Cancelled {
                                serial: *serial,
                                sent: *sent,
                                line: None,
                                until,
                            };
                        }
                    }
                    Some(crate::arming::Pending::Health { device, sent })
                        if devices.iter().any(|d| d.description.name == *device) =>
                    {
                        phase = Phase::Health {
                            device: device.clone(),
                            sent: *sent,
                            until: after(self.now, connection.request_deadline_ms.max(T1_MS))?,
                        };
                    }
                    _ => {}
                }
            }
            lanes.push(Lane {
                connection: connection.name.clone(),
                devices: names,
                next: 0,
                phase,
                restarted: false,
                request_ms: connection.request_deadline_ms,
                cause: lane_cause,
                round_origin: None,
                confirmations: VecDeque::new(),
                confirmation_until: None,
                failed_until: None,
            });
        }
        self.safety = Some(Safety {
            lanes,
            abnormal,
            leave_flow: Flow::StoppedOnError,
        });
        self.close_gone_lanes(cx, out)
    }

    /// A connection whose adapter an earlier ladder of this bench session ended, with none open
    /// since, gets no request: its lane closes its channels unknown at once, the cause the
    /// device's (ENG-LATE fix round 1).
    fn close_gone_lanes(&mut self, cx: &Context, out: &mut Vec<Effect>) -> Result<(), EngineError> {
        let Some(mut safety) = self.safety.take() else {
            return Ok(());
        };
        for lane in &mut safety.lanes {
            let gone = self.session.as_ref().and_then(|session| {
                session
                    .devices
                    .iter()
                    .filter(|d| d.description.connection == lane.connection)
                    .find_map(|d| d.adapter_gone.clone())
            });
            if let Some(gone) = gone {
                lane.cause = Some(gone);
                self.unknown_lane(cx, lane, out)?;
                lane.phase = Phase::Done;
            }
        }
        self.safety = Some(safety);
        Ok(())
    }

    fn commanded_release_end(
        &mut self,
        cx: &Context,
        role: &Name,
        channels: &[SessionSafeResult],
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let channel = self.session_channel(role)?;
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| unexpected("release lost its session"))?;
        if !session.device(role).is_some_and(|device| {
            device.plan.iter().any(|entry| {
                entry.endpoint == channel.endpoint.as_str() && entry.channel == channel.channel
            })
        }) {
            return Ok(());
        }
        let result = channels.iter().find(|item| {
            item.endpoint == channel.endpoint.as_str() && item.channel == channel.channel
        });
        let state = crate::judge::unconfirmed(true, result.and_then(|item| item.commanded));
        out.push(Effect::Record(EventBody::EndState(EndStateEvent {
            role: role.clone(),
            channel: channel.channel.clone(),
            state,
            reason: result.and_then(|item| item.reason.clone()),
        })));
        self.ended.push(role.clone());
        if state == EndState::Commanded {
            self.journal
                .enqueue(channel, JournalChange::Settle(JournalSettlement::Commanded));
        }
        let now = self.now;
        self.session_mut()?
            .revoke(cx, now, RevocationReason::SafetyRequested, out);
        Ok(())
    }

    fn settle_ends(&mut self, before: usize, out: &[Effect]) -> Result<(), EngineError> {
        let ends: Vec<_> = out[before..]
            .iter()
            .filter_map(|e| match e {
                Effect::Record(EventBody::EndState(end)) => Some(end.clone()),
                _ => None,
            })
            .collect();
        for end in ends {
            // A declared confirmation must be observed. A successful safe-only send on a
            // restarted adapter cannot substitute for that read. A channel the device cannot
            // confirm settles at commanded, the best it reaches (section 17.10); a failure and
            // an unknown keep their intent.
            let settlement = match end.state {
                EndState::Confirmed => Some(JournalSettlement::Confirmed),
                EndState::Commanded => Some(JournalSettlement::Commanded),
                _ => None,
            };
            if let Some(settlement) = settlement {
                self.journal.enqueue(
                    self.session_channel(&end.role)?,
                    JournalChange::Settle(settlement),
                );
            }
        }
        Ok(())
    }

    fn unknown_lane(
        &mut self,
        cx: &Context,
        lane: &Lane,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| unexpected("safety session disappeared"))?;
        for name in &lane.devices {
            let device = session
                .devices
                .iter()
                .find(|d| d.description.name == *name)
                .ok_or_else(|| unexpected("safety device disappeared"))?;
            for role in &device.description.roles {
                if self.ended.contains(&role.role)
                    || !device.plan.iter().any(|entry| {
                        role.endpoint == entry.endpoint && role.channels.contains(&entry.channel)
                    })
                {
                    continue;
                }
                for channel in &role.channels {
                    out.push(Effect::Record(EventBody::EndState(EndStateEvent {
                        role: role.role.clone(),
                        channel: channel.clone(),
                        state: EndState::Unknown,
                        reason: lane.cause.clone(),
                    })));
                }
                self.ended.push(role.role.clone());
            }
        }
        mark(
            cx,
            &lane.connection,
            LadderStep::Unknown,
            self.now,
            None,
            lane.cause.clone(),
            out,
        );
        Ok(())
    }

    fn escalate_lane(
        &mut self,
        cx: &Context,
        lane: &mut Lane,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let now = self.now;
        self.session_mut()?
            .revoke(cx, now, RevocationReason::SafetyRequested, out);
        if lane.restarted {
            let until = after(self.now, lane.request_ms.max(T2_MS))?;
            mark(
                cx,
                &lane.connection,
                LadderStep::WaitT2,
                self.now,
                Some(until),
                lane.cause.clone(),
                out,
            );
            lane.phase = Phase::WaitT2 { until };
        } else {
            let until = after(self.now, lane.request_ms)?;
            mark(
                cx,
                &lane.connection,
                LadderStep::EndAdapter,
                self.now,
                Some(until),
                lane.cause.clone(),
                out,
            );
            out.push(Effect::Safety(SafetyEffect::EndAdapter {
                connection: lane.connection.clone(),
            }));
            lane.phase = Phase::Ending { until };
            // From here no adapter of the connection is open until an on-time safe-only restart
            // reopens it (ENG-LATE fix round 1).
            let gone = reason(
                ADAPTER_ENDED,
                format!(
                    "the safety ladder ended the adapter of connection {}",
                    lane.connection.as_str()
                ),
            );
            for device in &mut self.session_mut()?.devices {
                if device.description.connection == lane.connection {
                    device.adapter_gone = Some(gone.clone());
                }
            }
        }
        Ok(())
    }

    pub(crate) fn advance_safety(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Some(mut safety) = self.safety.take() else {
            return Ok(());
        };
        for lane in &mut safety.lanes {
            loop {
                match std::mem::replace(&mut lane.phase, Phase::Done) {
                    Phase::Ready { at } if self.now >= at => {
                        let Some(name) = lane.devices.get(lane.next) else {
                            if let Some((device, roles, channels)) = lane.confirmations.pop_front()
                            {
                                let until = *lane.confirmation_until.get_or_insert(after(
                                    self.now,
                                    lane.request_ms
                                        .max(if lane.restarted { T2_MS } else { T1_MS }),
                                )?);
                                lane.phase = Phase::Confirm {
                                    device,
                                    roles,
                                    channels,
                                    until,
                                };
                                continue;
                            }
                            if let Some(until) = lane.failed_until.take() {
                                lane.phase = Phase::WaitT2 { until };
                                continue;
                            }
                            break;
                        };
                        let session = self
                            .session
                            .as_ref()
                            .ok_or_else(|| unexpected("safety session disappeared"))?;
                        let device = session
                            .devices
                            .iter()
                            .find(|d| d.description.name == *name)
                            .ok_or_else(|| unexpected("safety device disappeared"))?;
                        if device.plan.is_empty()
                            || device.unavailable.is_some()
                            || device.adapter_gone.is_some()
                        {
                            lane.next += 1;
                            lane.phase = Phase::Ready { at: self.now };
                            continue;
                        }
                        if device.storing {
                            lane.phase = Phase::Restoring {
                                until: after(self.now, lane.request_ms)?,
                            };
                            break;
                        }
                        if !device.stored {
                            lane.cause = Some(reason("safe_plan_unstored", name.as_str()));
                            self.escalate_lane(cx, lane, out)?;
                            break;
                        }
                        let origin = *lane.round_origin.get_or_insert(self.now);
                        let offset = device
                            .plan
                            .iter()
                            .map(|entry| entry.delay_ms.max(entry.grace_ms))
                            .max()
                            .ok_or_else(|| unexpected("nonempty safe plan has no offset"))?;
                        let due = after(origin, offset)?.max(self.now);
                        let until = after(
                            due,
                            lane.request_ms
                                .max(if lane.restarted { T2_MS } else { T1_MS }),
                        )?;
                        mark(
                            cx,
                            &lane.connection,
                            LadderStep::Safe,
                            self.now,
                            Some(until),
                            lane.cause.clone(),
                            out,
                        );
                        out.push(Effect::Safety(SafetyEffect::Safe {
                            device: name.clone(),
                            deadline_ms: until.0.saturating_sub(self.now.0).div_ceil(1_000_000),
                        }));
                        lane.phase = Phase::Safe {
                            device: name.clone(),
                            sent: self.now,
                            until,
                        };
                        break;
                    }
                    Phase::Confirm {
                        device,
                        mut roles,
                        channels,
                        until,
                    } => {
                        let Some(role) = roles.first().cloned() else {
                            lane.phase = Phase::Ready { at: self.now };
                            continue;
                        };
                        roles.remove(0);
                        // A role an earlier round already ended keeps that one end state line:
                        // the restarted round safes its device again but reads only the rest.
                        if self.ended.contains(&role) {
                            lane.phase = Phase::Confirm {
                                device,
                                roles,
                                channels,
                                until,
                            };
                            continue;
                        }
                        let SafeFit::Reach { confirm, .. } = &cx.role(&role)?.safe else {
                            self.commanded_release_end(cx, &role, &channels, out)?;
                            lane.phase = Phase::Confirm {
                                device,
                                roles,
                                channels,
                                until,
                            };
                            continue;
                        };
                        let hbs_plan::ObservedSource::Reading(reading) = &confirm.source else {
                            return Err(unexpected("safe confirmation is not a reading"));
                        };
                        let checked = crate::guard::read(
                            &cx.ask(&self.opened, self.session.as_ref(), &role)?,
                            &reading.reading,
                            &[],
                            CallCause::SafeConfirm,
                            None,
                        );
                        let line = CallLine::Read {
                            step: None,
                            role: role.clone(),
                            reading: reading.reading.clone(),
                            cause: ReadCause::SafeConfirm,
                            args: Vec::new(),
                            handle: None,
                        };
                        let unavailable = matches!(
                            &checked,
                            Err(crate::guard::Refusal::Refused(
                                hbs_record::RefusalError::GroupNotOffered { .. }
                            ))
                        );
                        if let Ok(cleared) = checked {
                            if self.now >= until {
                                self.escalate_lane(cx, lane, out)?;
                                break;
                            }
                            let serial = self.serial()?;
                            let remaining_ms =
                                until.0.saturating_sub(self.now.0).div_ceil(1_000_000);
                            out.push(Effect::Call {
                                call: cleared.call(serial),
                                deadline_ms: lane.request_ms.min(remaining_ms),
                            });
                            lane.phase = Phase::Reading {
                                device,
                                roles,
                                channels,
                                role,
                                serial,
                                sent: self.now,
                                until,
                                line,
                            };
                            break;
                        }
                        let before = out.len();
                        self.end_states(
                            cx,
                            &role,
                            None,
                            true,
                            &plain_channels(
                                &channels,
                                self.session_channel(&role)?.endpoint.as_str(),
                            ),
                            out,
                        )?;
                        preserve_reasons(
                            &mut out[before..],
                            &channels,
                            self.session_channel(&role)?.endpoint.as_str(),
                        );
                        if unavailable && !lane.restarted && out[before..].iter().any(|effect| matches!(effect, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Commanded)) {
                            self.journal.enqueue(self.session_channel(&role)?, JournalChange::Settle(JournalSettlement::Commanded));
                        }
                        let now = self.now;
                        self.session_mut()?
                            .revoke(cx, now, RevocationReason::SafetyRequested, out);
                        lane.phase = Phase::Confirm {
                            device,
                            roles,
                            channels,
                            until,
                        };
                    }
                    Phase::Cancelled {
                        serial,
                        sent,
                        line,
                        until,
                    } if self.now >= until => {
                        self.journal.completed_image(serial, false);
                        if let Some(line) = line {
                            out.push(Effect::Record(line.lost(
                                self.now,
                                Some(TimeSpan {
                                    start: sent,
                                    end: self.now,
                                }),
                                cx.clock(),
                                hbs_record::LineOutcome::Unknown,
                                reason(
                                    "deadline",
                                    "cancel did not produce a call result before T1",
                                ),
                            )));
                        }
                        self.escalate_lane(cx, lane, out)?;
                        break;
                    }
                    Phase::Stream { pending, until } if self.now >= until => {
                        let sent = match &pending {
                            Pending::Subscribe { sent, .. } | Pending::Mark { sent, .. } => *sent,
                            _ => return Err(unexpected("interrupted stream disappeared")),
                        };
                        self.stream_exchange_end(
                            cx,
                            pending,
                            ExchangeOutcome::Unknown {
                                cause: crate::UnknownCause::Deadline,
                                detail: reason("deadline", "interrupted stream exchange timed out"),
                            },
                            None,
                            Some(TimeSpan {
                                start: sent,
                                end: self.now,
                            }),
                            out,
                        )?;
                        self.escalate_lane(cx, lane, out)?;
                        break;
                    }
                    Phase::Health { until, .. } if self.now >= until => {
                        self.escalate_lane(cx, lane, out)?;
                        break;
                    }
                    Phase::Safe {
                        device,
                        sent,
                        until,
                    } if self.now >= until => {
                        let detail = reason("deadline", "safe request result did not arrive");
                        self.failed_safe(
                            cx,
                            &device,
                            ExchangeOutcome::Unknown {
                                cause: crate::UnknownCause::Deadline,
                                detail: detail.clone(),
                            },
                            Some(TimeSpan {
                                start: sent,
                                end: self.now,
                            }),
                            out,
                        )?;
                        lane.cause = Some(detail);
                        self.escalate_lane(cx, lane, out)?;
                        break;
                    }
                    Phase::Reading {
                        line, sent, until, ..
                    } if self.now >= until => {
                        out.push(Effect::Record(line.lost(
                            self.now,
                            Some(TimeSpan {
                                start: sent,
                                end: self.now,
                            }),
                            cx.clock(),
                            hbs_record::LineOutcome::Unknown,
                            reason("deadline", "safe confirmation timed out"),
                        )));
                        if lane.restarted {
                            self.unknown_lane(cx, lane, out)?;
                            lane.phase = Phase::Done;
                        } else {
                            self.escalate_lane(cx, lane, out)?;
                        }
                        break;
                    }
                    Phase::WaitT1 { until } if self.now >= until => {
                        self.escalate_lane(cx, lane, out)?;
                        break;
                    }
                    Phase::Restoring { until } => {
                        let session = self
                            .session
                            .as_ref()
                            .ok_or_else(|| unexpected("safety session disappeared"))?;
                        if session
                            .devices
                            .iter()
                            .filter(|d| d.description.connection == lane.connection)
                            .all(|d| d.stored)
                        {
                            lane.phase = Phase::Ready { at: self.now };
                            continue;
                        }
                        if self.now >= until {
                            let storing: Vec<_> = session
                                .devices
                                .iter()
                                .filter(|d| {
                                    d.description.connection == lane.connection && d.storing
                                })
                                .map(|d| (d.description.name.clone(), d.revision))
                                .collect();
                            for (device, revision) in storing {
                                self.plan_result(
                                    cx,
                                    &device,
                                    revision,
                                    ExchangeOutcome::Unknown {
                                        cause: crate::UnknownCause::Deadline,
                                        detail: reason(
                                            "deadline",
                                            "safe plan restoration result did not arrive",
                                        ),
                                    },
                                    out,
                                )?;
                            }
                            lane.cause = Some(reason(
                                "safe_plan_unstored",
                                "saved plans were not acknowledged",
                            ));
                            self.escalate_lane(cx, lane, out)?;
                        } else {
                            lane.phase = Phase::Restoring { until };
                        }
                        break;
                    }
                    // The ladder gives up at the deadline of its end or restart step and the
                    // channels end unknown then. The host's answer to that step is still owed
                    // and comes late (ENG-LATE): the lane waits for it.
                    Phase::Ending { until } if self.now >= until => {
                        self.unknown_lane(cx, lane, out)?;
                        lane.phase = Phase::Late { owed: Owed::End };
                        break;
                    }
                    Phase::Restarting { until } if self.now >= until => {
                        self.unknown_lane(cx, lane, out)?;
                        lane.phase = Phase::Late {
                            owed: Owed::Restart,
                        };
                        break;
                    }
                    Phase::WaitT2 { until } if self.now >= until => {
                        self.unknown_lane(cx, lane, out)?;
                        break;
                    }
                    other => {
                        lane.phase = other;
                        break;
                    }
                }
            }
        }
        if safety
            .lanes
            .iter()
            .all(|lane| matches!(lane.phase, Phase::Done))
            && self.journal.is_idle()
        {
            self.cut_walk(cx, safety.leave_flow, self.now, out)?;
            self.stage = Stage::Finished;
            out.push(Effect::Finished(if safety.abnormal {
                RunEnd::Interrupted
            } else {
                RunEnd::Completed
            }));
        } else {
            if let Some(at) = safety
                .lanes
                .iter()
                .filter_map(|lane| match lane.phase {
                    Phase::Ready { at } => Some(at),
                    Phase::Cancelled { until, .. }
                    | Phase::Health { until, .. }
                    | Phase::Stream { until, .. }
                    | Phase::Safe { until, .. }
                    | Phase::Reading { until, .. }
                    | Phase::WaitT1 { until }
                    | Phase::Ending { until }
                    | Phase::Restarting { until }
                    | Phase::Restoring { until }
                    | Phase::WaitT2 { until } => Some(until),
                    _ => None,
                })
                .min()
            {
                out.push(Effect::Safety(SafetyEffect::WakeAt { at }));
            }
            self.safety = Some(safety);
        }
        self.journal.advance(out)?;
        Ok(())
    }

    fn failed_safe(
        &mut self,
        cx: &Context,
        device: &Name,
        exchange: ExchangeOutcome,
        at: Option<TimeSpan>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let description = &self
            .session_mut()?
            .devices
            .iter()
            .find(|d| d.description.name == *device)
            .ok_or_else(|| unexpected("failed safe device disappeared"))?
            .description;
        let (outcome, detail) = exchange_of(exchange);
        for role in &description.roles {
            out.push(Effect::Record(EventBody::Safe(SafeEvent {
                role: role.role.clone(),
                t: at,
                clock: at.map(|_| cx.clock()),
                outcome,
                channels: Vec::new(),
                detail: detail.clone(),
                sessions: Vec::new(),
            })));
        }
        Ok(())
    }

    pub(crate) fn session_safed(
        &mut self,
        cx: &Context,
        device: Name,
        outcome: ExchangeOutcome,
        channels: Vec<SessionSafeResult>,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let mut safety = self
            .safety
            .take()
            .ok_or_else(|| unexpected("no session safety sequence is active"))?;
        let lane = safety
            .lanes
            .iter_mut()
            .find(|lane| matches!(&lane.phase, Phase::Safe { device: due, .. } if *due == device))
            .ok_or_else(|| unexpected("safe result names no outstanding device"))?;
        let Phase::Safe { sent, until, .. } = &lane.phase else {
            return Err(unexpected("safe request disappeared"));
        };
        valid_span(self.now, *sent, at)?;
        if channels.iter().enumerate().any(|(i, channel)| {
            channels[..i].iter().any(|earlier| {
                earlier.endpoint == channel.endpoint && earlier.channel == channel.channel
            })
        }) {
            return Err(unexpected("safe result repeats a channel"));
        }
        self.now = at.end;
        let description = self
            .session_mut()?
            .devices
            .iter()
            .find(|d| d.description.name == device)
            .ok_or_else(|| unexpected("safe result device disappeared"))?
            .description
            .clone();
        if channels.iter().any(|channel| {
            !description.roles.iter().any(|role| {
                role.endpoint == channel.endpoint && role.channels.contains(&channel.channel)
            })
        }) {
            return Err(unexpected("safe result names an unopened channel"));
        }
        let done = outcome == ExchangeOutcome::Done;
        let (outcome, detail) = exchange_of(outcome);
        for role in &description.roles {
            let role_channels = channels
                .iter()
                .filter(|c| role.endpoint == c.endpoint && role.channels.contains(&c.channel))
                .map(|c| SafeChannelLine {
                    channel: c.channel.clone(),
                    commanded: c.commanded,
                    reason: c.reason.clone(),
                })
                .collect();
            out.push(Effect::Record(EventBody::Safe(SafeEvent {
                role: role.role.clone(),
                t: Some(at),
                clock: Some(cx.clock()),
                outcome,
                channels: role_channels,
                detail: detail.clone(),
                sessions: Vec::new(),
            })));
        }
        let until = *until;
        if done {
            lane.confirmations.push_back((
                device,
                description.roles.iter().map(|r| r.role.clone()).collect(),
                channels,
            ));
            lane.next += 1;
            lane.phase = Phase::Ready { at: self.now };
        } else if lane.restarted {
            // The restarted round is the ladder's last: the device whose safe request failed
            // waits for T2 and ends unknown, but the next devices of the connection still get
            // their safe requests and confirm reads first (design 7: one device's failure does
            // not block the rest; FR-FNA-6).
            lane.cause = detail;
            lane.failed_until = Some(lane.failed_until.map_or(until, |at| at.max(until)));
            lane.next += 1;
            lane.phase = Phase::Ready { at: self.now };
        } else {
            lane.cause = detail;
            lane.phase = if lane.restarted {
                Phase::WaitT2 { until }
            } else {
                Phase::WaitT1 { until }
            };
        }
        self.safety = Some(safety);
        self.advance_safety(cx, out)
    }

    pub(crate) fn safety_reply(
        &mut self,
        cx: &Context,
        serial: CallSerial,
        reply: CallReply,
        at: TimeSpan,
    ) -> Result<Vec<Effect>, EngineError> {
        let mut safety = self
            .safety
            .take()
            .ok_or_else(|| unexpected("no safety call is pending"))?;
        let lane = safety.lanes.iter_mut().find(|lane| matches!(lane.phase, Phase::Cancelled { serial: due, .. } | Phase::Reading { serial: due, .. } if due == serial))
            .ok_or_else(|| unexpected("safety reply names no pending call"))?;
        let mut out = Vec::new();
        match std::mem::replace(&mut lane.phase, Phase::Done) {
            Phase::Cancelled { sent, line, .. } => {
                valid_span(self.now, sent, at)?;
                self.journal
                    .completed_image(serial, reply.values().is_some());
                if let Some(line) = line {
                    line.record_answer(&reply, at, cx.clock(), &mut out);
                } else {
                    out.push(Effect::Record(EventBody::Arm(hbs_record::ArmEvent {
                        state: hbs_record::ArmState::Refused,
                        reason: Some(reason(
                            "arming_interrupted",
                            format!("pending protection result: {reply:?}"),
                        )),
                        at: at.end,
                        clock: cx.clock(),
                    })));
                }
                lane.phase = Phase::Ready { at: at.end };
            }
            Phase::Reading {
                device,
                roles,
                channels,
                role,
                sent,
                line,
                until,
                ..
            } => {
                valid_span(self.now, sent, at)?;
                let received = line.received(cx, reply)?;
                line.record_answer(&received.reply, at, cx.clock(), &mut out);
                let before = out.len();
                self.end_states(
                    cx,
                    &role,
                    Some(&received),
                    true,
                    &plain_channels(&channels, self.session_channel(&role)?.endpoint.as_str()),
                    &mut out,
                )?;
                let states: Vec<EndState> = out[before..]
                    .iter()
                    .filter_map(|effect| match effect {
                        Effect::Record(EventBody::EndState(end)) => Some(end.state),
                        _ => None,
                    })
                    .collect();
                let confirmed = states.iter().all(|state| *state == EndState::Confirmed);
                // The end state is what the engine read (sections 5.7, 17.9). A read the device
                // answered that cannot confirm (a weak origin, no field, a "not known" word, a
                // release it does not read) is that device's best: another round cannot read
                // more. A failure or an unanswered read climbs the ladder once; on the
                // restarted round the read stands as it is, and the next device of the
                // connection is still confirmed (FR-FNA-6).
                let answered = received.reply.values().is_some();
                let failed = states.contains(&EndState::Failed);
                if confirmed || (answered && !failed) || lane.restarted {
                    self.settle_ends(before, &out)?;
                    if !confirmed {
                        let now = self.now;
                        self.session_mut()?.revoke(
                            cx,
                            now,
                            RevocationReason::SafetyRequested,
                            &mut out,
                        );
                    }
                    lane.phase = Phase::Confirm {
                        device,
                        roles,
                        channels,
                        until,
                    };
                } else {
                    out.truncate(before);
                    self.ended.retain(|ended| *ended != role);
                    lane.cause = Some(reason(
                        "safe_unconfirmed",
                        format!("{}: {:?}", role.as_str(), received.reply),
                    ));
                    lane.phase = if lane.restarted {
                        Phase::WaitT2 { until }
                    } else {
                        Phase::WaitT1 { until }
                    };
                }
            }
            _ => return Err(unexpected("safety call disappeared")),
        }
        self.now = at.end;
        self.safety = Some(safety);
        self.advance_safety(cx, &mut out)?;
        Ok(out)
    }

    pub(crate) fn interrupted_stream(
        &mut self,
        cx: &Context,
        stream: hbs_record::StreamRef,
        outcome: ExchangeOutcome,
        mark_seq: Option<u64>,
        at: TimeSpan,
        marked: bool,
    ) -> Result<Vec<Effect>, EngineError> {
        let mut safety = self
            .safety
            .take()
            .ok_or_else(|| unexpected("no interrupted exchange"))?;
        let lane = safety
            .lanes
            .iter_mut()
            .find(|lane| match &lane.phase {
                Phase::Stream {
                    pending: Pending::Subscribe { stream: due, .. },
                    ..
                } => !marked && *due == stream,
                Phase::Stream {
                    pending: Pending::Mark { stream: due, .. },
                    ..
                } => marked && *due == stream,
                _ => false,
            })
            .ok_or_else(|| unexpected("reply names no interrupted stream exchange"))?;
        let Phase::Stream { pending, .. } = std::mem::replace(&mut lane.phase, Phase::Done) else {
            return Err(unexpected("stream exchange disappeared"));
        };
        let sent = match &pending {
            Pending::Subscribe { sent, .. } | Pending::Mark { sent, .. } => *sent,
            _ => return Err(unexpected("interrupted stream disappeared")),
        };
        valid_span(self.now, sent, at)?;
        let mut out = Vec::new();
        self.stream_exchange_end(cx, pending, outcome, mark_seq, Some(at), &mut out)?;
        self.now = at.end;
        lane.phase = Phase::Ready { at: self.now };
        self.safety = Some(safety);
        self.advance_safety(cx, &mut out)?;
        Ok(out)
    }

    pub(crate) fn interrupted_health(
        &mut self,
        cx: &Context,
        device: Name,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let safety = self
            .safety
            .as_mut()
            .ok_or_else(|| unexpected("no interrupted health check exists"))?;
        let lane = safety
            .lanes
            .iter_mut()
            .find(|lane| matches!(&lane.phase, Phase::Health { device: due, .. } if *due == device))
            .ok_or_else(|| unexpected("health reply names no interrupted check"))?;
        let Phase::Health { sent, .. } = lane.phase else {
            return Err(unexpected("interrupted health disappeared"));
        };
        valid_span(self.now, sent, at)?;
        self.now = at.end;
        lane.phase = Phase::Ready { at: at.end };
        self.advance_safety(cx, out)
    }

    pub(crate) fn adapter_ended(
        &mut self,
        cx: &Context,
        connection: Name,
        outcome: ExchangeOutcome,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let mut safety = self
            .safety
            .take()
            .ok_or_else(|| unexpected("no adapter termination is pending"))?;
        let lane = safety
            .lanes
            .iter_mut()
            .find(|lane| {
                lane.connection == connection
                    && matches!(
                        lane.phase,
                        Phase::Ending { .. } | Phase::Late { owed: Owed::End } | Phase::Closing
                    )
            })
            .ok_or_else(|| unexpected("adapter termination names no pending connection"))?;
        // An answer at or after its step's deadline is late: the ladder gave up at that instant,
        // whichever of the answer and the wake the host passed first (ENG-LATE).
        if let Phase::Ending { until } = lane.phase
            && self.now >= until
        {
            self.unknown_lane(cx, lane, out)?;
            lane.phase = Phase::Late { owed: Owed::End };
        }
        if matches!(lane.phase, Phase::Late { .. } | Phase::Closing) {
            // The adapter's end after the ladder closed the channels unknown: recorded as it is
            // and never followed by a restart. The end states stay.
            let action = if outcome == ExchangeOutcome::Done {
                ConnectionAction::EndedLate
            } else {
                ConnectionAction::EndFailedLate
            };
            late_line(cx, &connection, action, self.now, outcome, out);
            lane.phase = Phase::Done;
            self.safety = Some(safety);
            return self.advance_safety(cx, out);
        }
        let changed_identity = self.session.as_ref().is_some_and(|session| {
            session.devices.iter().any(|device| {
                device.description.connection == connection && device.unavailable.is_some()
            })
        });
        if changed_identity {
            lane.cause = Some(reason(
                "usb_reattached",
                "the previous device route cannot be reopened",
            ));
            self.unknown_lane(cx, lane, out)?;
            lane.phase = Phase::Done;
        } else if outcome == ExchangeOutcome::Done {
            let until = after(self.now, lane.request_ms)?;
            mark(
                cx,
                &connection,
                LadderStep::RestartSafeOnly,
                self.now,
                Some(until),
                None,
                out,
            );
            out.push(Effect::Safety(SafetyEffect::RestartSafeOnly { connection }));
            lane.phase = Phase::Restarting { until };
        } else {
            lane.cause = Some(reason("adapter_end_unconfirmed", format!("{outcome:?}")));
            self.unknown_lane(cx, lane, out)?;
            lane.phase = Phase::Done;
        }
        self.safety = Some(safety);
        self.advance_safety(cx, out)
    }

    pub(crate) fn connection_failed(
        &mut self,
        cx: &Context,
        connection: Name,
        failure: crate::ConnectionFailure,
        outstanding: crate::Outstanding,
        detail: Detail,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| unexpected("connection failure needs session routing"))?;
        if !session
            .description
            .connections
            .iter()
            .any(|c| c.name == connection)
        {
            return Err(unexpected("failure names no opened connection"));
        }
        let pending_here = match &self.pending {
            Pending::Call { line, .. } => {
                let role = line.role();
                session
                    .device(role)
                    .is_some_and(|d| d.description.connection == connection)
            }
            Pending::Subscribe { stream, .. } | Pending::Mark { stream, .. } => self
                .streams
                .get(stream.0.saturating_sub(1) as usize)
                .and_then(|s| session.device(&s.role))
                .is_some_and(|d| d.description.connection == connection),
            _ => false,
        };
        let arming_here = session
            .arming
            .as_ref()
            .and_then(|arming| match &arming.pending {
                Some(crate::arming::Pending::Health { device, .. }) => session
                    .devices
                    .iter()
                    .find(|d| d.description.name == *device),
                Some(crate::arming::Pending::Call {
                    operation:
                        crate::arming::Operation::Read { check, .. }
                        | crate::arming::Operation::Write { check, .. },
                    ..
                }) => session.device(&arming.checks[*check].role),
                _ => None,
            })
            .is_some_and(|d| d.description.connection == connection);
        let storing: Vec<_> = session
            .devices
            .iter()
            .filter(|d| d.description.connection == connection && d.storing)
            .map(|d| (d.description.name.clone(), d.revision))
            .collect();
        let safety_here = self.safety.as_ref().is_some_and(|safety| {
            safety.lanes.iter().any(|lane| {
                lane.connection == connection
                    && matches!(
                        lane.phase,
                        Phase::Cancelled { .. }
                            | Phase::Health { .. }
                            | Phase::Stream { .. }
                            | Phase::Safe { .. }
                            | Phase::Reading { .. }
                    )
            })
        });
        if (pending_here || arming_here || !storing.is_empty() || safety_here)
            == matches!(outstanding, crate::Outstanding::None)
        {
            return Err(unexpected(
                "connection loss must state whether its pending request was written",
            ));
        }
        if pending_here {
            if let Some(active) = &mut self.command {
                let terminal = match outstanding {
                    crate::Outstanding::NotWritten => {
                        crate::command::Terminal::NotSent(detail.clone())
                    }
                    crate::Outstanding::Written(_) => {
                        crate::command::Terminal::Unknown(detail.clone())
                    }
                    crate::Outstanding::None => {
                        return Err(unexpected("missing callback delivery status"));
                    }
                };
                active.close_device_callback(terminal, out);
            }
            let pending = std::mem::replace(&mut self.pending, Pending::Nothing);
            self.lost_exchange(cx, pending, outstanding, detail.clone(), out)?;
        }
        for (device, revision) in storing {
            self.plan_result(
                cx,
                &device,
                revision,
                lost_outcome(outstanding, detail.clone())?,
                out,
            )?;
        }
        let now = self.now;
        self.session_mut()?
            .revoke(cx, now, RevocationReason::ConnectionLost, out);
        self.session_mut()?.invalidate_all()?;
        self.identified = false;
        out.push(Effect::Record(EventBody::Connection(ConnectionEvent {
            connection: connection.as_str().to_owned(),
            action: match failure {
                crate::ConnectionFailure::Closed => ConnectionAction::Lost,
                crate::ConnectionFailure::Unresponsive => ConnectionAction::Unresponsive,
            },
            at: now,
            clock: cx.clock(),
            detail: Some(detail.clone()),
        })));
        out.push(Effect::Record(EventBody::Fault(hbs_record::FaultEvent {
            kind: hbs_record::FaultKind::PortLost,
            detail: Some(detail.clone()),
            at: Some(now),
            clock: Some(cx.clock()),
        })));
        // Only a loss that interrupts the walk owns its leave. A loss during safety
        // cannot replace the original interruption or rewrite an earlier body verdict.
        let interrupted_walk = self.safety.is_none()
            && matches!(&self.stage, Stage::Walking(walk) if !crate::walk::in_cleanup(walk));
        self.control
            .end(hbs_record::NotRunReason::PortLost, self.now);
        self.begin_safety(
            cx,
            Some(detail.clone()),
            Some(hbs_record::NotRunReason::PortLost),
            out,
        )?;
        let mut safety = self
            .safety
            .take()
            .ok_or_else(|| unexpected("connection failure did not enter safety"))?;
        if interrupted_walk {
            safety.leave_flow = Flow::PortLost;
        }
        let lane = safety
            .lanes
            .iter_mut()
            .find(|lane| lane.connection == connection)
            .ok_or_else(|| unexpected("failed connection has no safety lane"))?;
        match &lane.phase {
            Phase::Cancelled {
                serial,
                sent,
                line: Some(line),
                ..
            }
            | Phase::Reading {
                serial, sent, line, ..
            } => {
                self.lost_exchange(
                    cx,
                    Pending::Call {
                        serial: *serial,
                        sent: *sent,
                        line: line.clone(),
                    },
                    outstanding,
                    detail.clone(),
                    out,
                )?;
            }
            Phase::Stream { pending, .. } => {
                self.lost_exchange(cx, pending.clone(), outstanding, detail.clone(), out)?;
            }
            Phase::Safe { device, sent, .. } => {
                let at =
                    matches!(outstanding, crate::Outstanding::Written(_)).then_some(TimeSpan {
                        start: *sent,
                        end: now,
                    });
                self.failed_safe(
                    cx,
                    device,
                    lost_outcome(outstanding, detail.clone())?,
                    at,
                    out,
                )?;
            }
            Phase::Health { .. } | Phase::Cancelled { line: None, .. } => {
                let outcome = lost_outcome(outstanding, detail.clone())?;
                out.push(Effect::Record(EventBody::Arm(hbs_record::ArmEvent {
                    state: hbs_record::ArmState::Refused,
                    reason: Some(reason(
                        "arming_interrupted",
                        format!("pending arming result: {outcome:?}"),
                    )),
                    at: now,
                    clock: cx.clock(),
                })));
            }
            _ => {}
        }
        lane.cause = Some(detail);
        match lane.phase {
            // The channels already ended unknown; the answer the lane owes still comes and
            // still ends it (ENG-LATE).
            Phase::Late { .. } | Phase::Closing => {}
            // The end or the restart the ladder asked for still answers once, late.
            Phase::Ending { .. } => {
                self.unknown_lane(cx, lane, out)?;
                lane.phase = Phase::Late { owed: Owed::End };
            }
            Phase::Restarting { .. } => {
                self.unknown_lane(cx, lane, out)?;
                lane.phase = Phase::Late {
                    owed: Owed::Restart,
                };
            }
            Phase::WaitT2 { .. } => {
                self.unknown_lane(cx, lane, out)?;
                lane.phase = Phase::Done;
            }
            _ if lane.restarted => {
                self.unknown_lane(cx, lane, out)?;
                lane.phase = Phase::Done;
            }
            _ => {
                let until = after(now, lane.request_ms.max(T1_MS))?;
                mark(
                    cx,
                    &connection,
                    LadderStep::WaitT1,
                    now,
                    Some(until),
                    lane.cause.clone(),
                    out,
                );
                lane.phase = Phase::WaitT1 { until };
            }
        }
        safety.abnormal = true;
        self.safety = Some(safety);
        self.advance_safety(cx, out)
    }

    pub(crate) fn lost_exchange(
        &mut self,
        cx: &Context,
        pending: Pending,
        outstanding: crate::Outstanding,
        detail: Detail,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let sent = match &pending {
            Pending::Call { sent, .. }
            | Pending::Subscribe { sent, .. }
            | Pending::Mark { sent, .. } => *sent,
            _ => return Err(unexpected("loss needs a pending device exchange")),
        };
        // A submitted stream exchange records why its answer is unknown. The
        // connection fault separately retains the transport termination detail.
        let detail = match (&pending, outstanding) {
            (
                Pending::Subscribe { .. } | Pending::Mark { .. },
                crate::Outstanding::Written(cause),
            ) => Detail {
                kind: cause.as_str().into(),
                text: None,
            },
            _ => detail,
        };
        let exchange = lost_outcome(outstanding, detail)?;
        let at = matches!(outstanding, crate::Outstanding::Written(_)).then_some(TimeSpan {
            start: sent,
            end: self.now,
        });
        if let Pending::Call { serial, line, .. } = pending {
            self.journal.completed_image(serial, false);
            let (outcome, detail) = exchange_of(exchange);
            let detail = detail.ok_or_else(|| unexpected("lost exchange has no cause"))?;
            if let Some((serial, op)) = line.session() {
                self.session_lost(serial, op, at.is_some())?;
            }
            out.push(Effect::Record(line.lost(
                self.now,
                at,
                cx.clock(),
                outcome,
                detail,
            )));
        } else {
            self.stream_exchange_end(cx, pending, exchange, None, at, out)?;
        }
        Ok(())
    }

    pub(crate) fn restarted(
        &mut self,
        cx: &Context,
        connection: Name,
        outcome: ExchangeOutcome,
        devices: Vec<SessionDevice>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let mut safety = self
            .safety
            .take()
            .ok_or_else(|| unexpected("no safe-only restart is pending"))?;
        let lane = safety
            .lanes
            .iter_mut()
            .find(|lane| {
                lane.connection == connection
                    && matches!(
                        lane.phase,
                        Phase::Restarting { .. }
                            | Phase::Late {
                                owed: Owed::Restart
                            }
                    )
            })
            .ok_or_else(|| unexpected("restart names no pending connection"))?;
        let done = outcome == ExchangeOutcome::Done;
        if !done && !devices.is_empty() {
            return Err(unexpected("failed restart cannot reopen devices"));
        }
        if done
            && (devices.len() != lane.devices.len()
                || lane.devices.iter().any(|name| {
                    devices
                        .iter()
                        .filter(|d| d.name == *name && d.connection == connection)
                        .count()
                        != 1
                }))
        {
            return Err(unexpected(
                "restart must report exactly the connection's devices",
            ));
        }
        // An answer at or after its step's deadline is late: the ladder gave up at that instant,
        // whichever of the answer and the wake the host passed first (ENG-LATE).
        if let Phase::Restarting { until } = lane.phase
            && self.now >= until
        {
            self.unknown_lane(cx, lane, out)?;
            lane.phase = Phase::Late {
                owed: Owed::Restart,
            };
        }
        if matches!(lane.phase, Phase::Late { .. }) {
            // The ladder gave up on this connection: a late result never turns into its
            // success. A failure is recorded as it is. An adapter it opened gets nothing (no
            // plan, no safe request, no read) and is ended at once; the end states stay.
            if done {
                late_line(
                    cx,
                    &connection,
                    ConnectionAction::RestartedLate,
                    self.now,
                    outcome,
                    out,
                );
                let now = self.now;
                let session = self.session_mut()?;
                session.revoke(cx, now, RevocationReason::AdapterRestarted, out);
                session.invalidate_all()?;
                out.push(Effect::Safety(SafetyEffect::EndAdapter {
                    connection: connection.clone(),
                }));
                lane.phase = Phase::Closing;
            } else {
                late_line(
                    cx,
                    &connection,
                    ConnectionAction::RestartFailedLate,
                    self.now,
                    outcome,
                    out,
                );
                lane.phase = Phase::Done;
            }
            self.safety = Some(safety);
            return self.advance_safety(cx, out);
        }
        out.push(Effect::Record(EventBody::Connection(ConnectionEvent {
            connection: connection.as_str().to_owned(),
            action: if done {
                ConnectionAction::Restarted
            } else {
                ConnectionAction::RestartFailed
            },
            at: self.now,
            clock: cx.clock(),
            detail: None,
        })));
        if done {
            let now = self.now;
            let session = self.session_mut()?;
            session.revoke(cx, now, RevocationReason::AdapterRestarted, out);
            session.invalidate_all()?;
            for reopened in devices {
                let state = session
                    .devices
                    .iter_mut()
                    .find(|d| d.description.name == reopened.name)
                    .ok_or_else(|| unexpected("reopened device disappeared"))?;
                if reopened.roles != state.description.roles {
                    return Err(unexpected(
                        "restart changed the endpoint or opened role facts",
                    ));
                }
                state.description = reopened;
                state.identity = crate::SessionIdentity {
                    device: state.description.name.clone(),
                    state: hbs_bench::identity_state(
                        &state.description.expected,
                        &state.description.reported,
                    ),
                    reported: state.description.reported.clone(),
                };
                state.stored = false;
                state.storing = false;
                state.store_until = None;
                state.attempted = false;
                // The restart reopened it in time: the connection has an adapter again.
                state.adapter_gone = None;
            }
            session.store_plans(now, out)?;
            lane.restarted = true;
            lane.next = 0;
            lane.round_origin = None;
            lane.confirmations.clear();
            lane.confirmation_until = None;
            lane.failed_until = None;
            lane.phase = Phase::Restoring {
                until: after(now, lane.request_ms)?,
            };
        } else {
            lane.cause = Some(reason("restart_failed", format!("{outcome:?}")));
            self.unknown_lane(cx, lane, out)?;
            lane.phase = Phase::Done;
        }
        self.safety = Some(safety);
        self.advance_safety(cx, out)
    }
}

/// The `connection` line of a late result of the ladder (ENG-LATE, record version 5): its
/// action, the engine's instant and clock, and the cause the host gave a result that is not
/// done (none for a done one).
fn late_line(
    cx: &Context,
    connection: &Name,
    action: ConnectionAction,
    now: Nanos,
    outcome: ExchangeOutcome,
    out: &mut Vec<Effect>,
) {
    out.push(Effect::Record(EventBody::Connection(ConnectionEvent {
        connection: connection.as_str().to_owned(),
        action,
        at: now,
        clock: cx.clock(),
        detail: exchange_of(outcome).1,
    })));
}

fn plain_channels(channels: &[SessionSafeResult], endpoint: &str) -> Vec<SafeChannelResult> {
    channels
        .iter()
        .filter(|c| c.endpoint == endpoint)
        .map(|c| SafeChannelResult {
            channel: c.channel.clone(),
            commanded: c.commanded,
        })
        .collect()
}

fn preserve_reasons(effects: &mut [Effect], channels: &[SessionSafeResult], endpoint: &str) {
    for effect in effects {
        if let Effect::Record(EventBody::EndState(end)) = effect
            && end.state != EndState::Confirmed
        {
            end.reason = channels
                .iter()
                .find(|channel| channel.endpoint == endpoint && channel.channel == end.channel)
                .and_then(|channel| channel.reason.clone());
        }
    }
}
