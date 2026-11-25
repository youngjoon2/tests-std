//! Durable intentions precede the guarded call. Acknowledgments are independent of RPC ids.

use crate::guard::Cleared;
use crate::run::{CallLine, Context, Run, unexpected};
use crate::session::reason;
use crate::{
    Effect, EngineError, JournalChange, JournalIntent, JournalPlan, JournalSerial, SafetyEffect,
    SessionChannel,
};
use hbs_record::{EventBody, FaultEvent, FaultKind, JournalFailureEvent};
use hbs_schema::{Detail, EffectClass, Name, Nanos, ValueType};
use std::collections::VecDeque;

#[derive(Clone, Debug)]
pub(crate) struct Authorization {
    cleared: Cleared,
    line: CallLine,
    generation: u64,
    intentions: VecDeque<(SessionChannel, JournalIntent)>,
}

impl Authorization {
    pub(crate) fn is_manual(&self) -> bool {
        matches!(self.line, CallLine::Manual(_))
    }
    pub(crate) fn not_sent(self, cx: &Context, now: Nanos, detail: Detail) -> Effect {
        Effect::Record(self.line.lost(
            now,
            None,
            cx.clock(),
            hbs_record::LineOutcome::NotSent,
            detail,
        ))
    }
}

#[derive(Clone, Debug)]
struct Entry {
    serial: JournalSerial,
    channel: SessionChannel,
    change: JournalChange,
}

#[derive(Clone, Debug)]
pub(crate) struct Journal {
    serial: u64,
    pending: Option<Entry>,
    queue: VecDeque<(SessionChannel, JournalChange)>,
    energized: Vec<(SessionChannel, u64)>,
    image_calls: Vec<(crate::CallSerial, SessionChannel)>,
}

impl Journal {
    pub(crate) fn is_idle(&self) -> bool {
        self.pending.is_none() && self.queue.is_empty()
    }

    pub(crate) fn new() -> Self {
        Self {
            serial: 0,
            pending: None,
            queue: VecDeque::new(),
            energized: Vec::new(),
            image_calls: Vec::new(),
        }
    }

    pub(crate) fn enqueue(&mut self, channel: SessionChannel, change: JournalChange) {
        self.queue.push_back((channel, change));
    }

    pub(crate) fn advance(&mut self, out: &mut Vec<Effect>) -> Result<(), EngineError> {
        if self.pending.is_some() {
            return Ok(());
        }
        if let Some((channel, change)) = self.queue.pop_front() {
            self.serial = self
                .serial
                .checked_add(1)
                .ok_or_else(|| unexpected("journal serial exhausted"))?;
            let serial = JournalSerial(self.serial);
            self.pending = Some(Entry {
                serial,
                channel: channel.clone(),
                change: change.clone(),
            });
            out.push(Effect::Safety(SafetyEffect::Journal {
                serial,
                channel,
                change,
            }));
        }
        Ok(())
    }

    pub(crate) fn completed_image(&mut self, serial: crate::CallSerial, done: bool) {
        if let Some(index) = self
            .image_calls
            .iter()
            .position(|(call, _)| *call == serial)
        {
            let (_, channel) = self.image_calls.remove(index);
            if done {
                self.enqueue(channel, JournalChange::ImageCompleted);
            }
        }
    }
}

impl Run {
    pub(crate) fn session_channel(&self, role: &Name) -> Result<SessionChannel, EngineError> {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| unexpected("journal needs a session"))?;
        let device = session
            .device(role)
            .ok_or_else(|| unexpected("journal role has no device"))?;
        let opened = session
            .opened
            .iter()
            .find(|r| r.role == *role)
            .ok_or_else(|| unexpected("journal role was not opened"))?;
        Ok(SessionChannel {
            device: device.description.name.clone(),
            endpoint: Name::new(&opened.endpoint)
                .ok_or_else(|| unexpected("invalid journal endpoint"))?,
            role: role.clone(),
            channel: opened.channels[0].clone(),
        })
    }

    pub(crate) fn authorize(
        &mut self,
        cx: &Context,
        cleared: Cleared,
        line: CallLine,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if self.authorization.is_some() {
            return Err(unexpected(
                "a guarded call is already waiting for durability",
            ));
        }
        let role = cleared.role();
        let channel = self.session_channel(role)?;
        let energizes = matches!(
            cleared.effect(),
            EffectClass::Energize | EffectClass::Destructive | EffectClass::Unguarded
        );
        let kind = cx.kind(role)?;
        let verb = kind
            .verb(cleared.member())
            .ok_or_else(|| unexpected("authorized verb disappeared"))?;
        let image = verb.params.iter().any(|p| p.value_type == ValueType::Image);
        let mut energized = self.energized.clone();
        if cleared.effect() == EffectClass::Energize && !energized.contains(role) {
            energized.push(role.clone());
        }
        let session = self
            .session
            .as_mut()
            .ok_or_else(|| unexpected("authorization lost the session"))?;
        let generation = session
            .device(role)
            .ok_or_else(|| unexpected("authorized device disappeared"))?
            .generation;
        if let Err(detail) =
            session.refresh_plans(cx, &self.held, &energized, Some((role, cleared.member())))
        {
            out.push(Effect::Record(line.lost(
                self.now,
                None,
                cx.clock(),
                hbs_record::LineOutcome::NotSent,
                detail.clone(),
            )));
            self.emergency = Some(detail);
            return Ok(());
        }
        let mut intentions = VecDeque::new();
        if energizes {
            let mut live = self.journal.energized.clone();
            if !live.iter().any(|(key, _)| key == &channel) {
                live.push((channel.clone(), 0));
            }
            for (key, previous_revision) in live {
                let device = session
                    .device(&key.role)
                    .ok_or_else(|| unexpected("journal device disappeared"))?;
                if previous_revision != device.revision {
                    let plan = JournalPlan {
                        type_id: cx.kind(&key.role)?.id.clone(),
                        position: cx.role(&key.role)?.position.clone(),
                        revision: device.revision,
                        entries: device
                            .plan
                            .iter()
                            .enumerate()
                            .filter(|(_, entry)| {
                                entry.endpoint == key.endpoint.as_str()
                                    && entry.channel == key.channel
                            })
                            .map(|(order, entry)| (order, entry.record()))
                            .collect(),
                    };
                    intentions.push_back((key, JournalIntent::Energize(plan)));
                }
            }
        }
        if image {
            intentions.push_back((channel, JournalIntent::ImageChange));
        }
        session.store_plans(self.now, out)?;
        self.authorization = Some(Authorization {
            cleared,
            line,
            generation,
            intentions,
        });
        Ok(())
    }

    pub(crate) fn advance_authorization(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Some(mut authorization) = self.authorization.take() else {
            return Ok(());
        };
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| unexpected("authorization lost the session"))?;
        let failed = session
            .devices
            .iter()
            .find(|d| d.budget_ms.is_err() || (d.attempted && !d.storing && !d.stored));
        if let Some(device) = failed {
            let detail =
                device.budget_ms.as_ref().err().cloned().unwrap_or_else(|| {
                    reason("safe_plan_unstored", device.description.name.as_str())
                });
            let named = device.budget_ms.is_ok();
            if named {
                self.control
                    .end(hbs_record::NotRunReason::SafePlanUnstored, self.now);
            }
            out.push(authorization.not_sent(cx, self.now, detail.clone()));
            self.emergency = Some(detail);
            self.emergency_end = named.then_some(hbs_record::NotRunReason::SafePlanUnstored);
            return Ok(());
        }
        let device = session
            .device(authorization.cleared.role())
            .ok_or_else(|| unexpected("authorized device disappeared"))?;
        if device.generation != authorization.generation
            || !session.permitted(authorization.cleared.role(), authorization.cleared.effect())
        {
            let detail = reason(
                "authorization_invalidated",
                "freshness or arming changed while waiting for durability",
            );
            out.push(authorization.not_sent(cx, self.now, detail.clone()));
            self.emergency = Some(detail);
            return Ok(());
        }
        if session.devices.iter().any(|d| !d.stored)
            || self.journal.pending.is_some()
            || !self.journal.queue.is_empty()
        {
            self.authorization = Some(authorization);
            return Ok(());
        }
        if let Some((channel, intent)) = authorization.intentions.pop_front() {
            self.journal.enqueue(channel, JournalChange::Intend(intent));
            self.authorization = Some(authorization);
            self.journal.advance(out)?;
            return Ok(());
        }
        let serial = self.serial()?;
        let image = cx
            .kind(authorization.cleared.role())?
            .verb(authorization.cleared.member())
            .is_some_and(|verb| verb.params.iter().any(|p| p.value_type == ValueType::Image));
        if image {
            self.journal
                .image_calls
                .push((serial, self.session_channel(authorization.cleared.role())?));
        }
        self.emit_call(
            cx,
            authorization.cleared.call(serial),
            authorization.line,
            out,
        );
        Ok(())
    }

    pub(crate) fn journal_result(
        &mut self,
        cx: &Context,
        serial: JournalSerial,
        now: Nanos,
        result: Result<(), Detail>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let pending = self
            .journal
            .pending
            .take()
            .ok_or_else(|| unexpected("no journal operation is pending"))?;
        if pending.serial != serial {
            return Err(unexpected("journal acknowledgment names another operation"));
        }
        match result {
            Ok(()) => match pending.change {
                JournalChange::Intend(JournalIntent::Energize(plan)) => {
                    self.journal
                        .energized
                        .retain(|(channel, _)| channel != &pending.channel);
                    self.journal
                        .energized
                        .push((pending.channel, plan.revision));
                }
                JournalChange::Settle(_) => self
                    .journal
                    .energized
                    .retain(|(channel, _)| channel != &pending.channel),
                _ => {}
            },
            Err(detail) => {
                out.push(Effect::Record(EventBody::JournalFailure(
                    JournalFailureEvent {
                        device: pending.channel.device.as_str().to_owned(),
                        detail: detail.clone(),
                        at: now,
                        clock: cx.clock(),
                    },
                )));
                out.push(Effect::Record(EventBody::Fault(FaultEvent {
                    kind: FaultKind::JournalWriteFailed,
                    detail: Some(detail.clone()),
                    at: Some(now),
                    clock: Some(cx.clock()),
                })));
                // A failed removal leaves the existing intention durable. It is never retried
                // automatically; failed intention writes additionally block the awaiting call.
                if matches!(pending.change, JournalChange::Intend(_)) {
                    self.emergency = Some(detail);
                }
            }
        }
        self.journal.advance(out)?;
        Ok(())
    }
}
