//! Manual calls use the live session and the same single-use checked calls as authored work.
use crate::{
    CallCause, CallReply, Effect, EngineError, guard,
    resources::Received,
    run::{CallLine, Context, Pending, Run, Stage, record, unexpected},
    walk::{CommandAction, CommandProgress, Owner},
};
use hbs_record::{EventBody, ManualEvent, ManualMember, ManualOutcome, RefusalError};
use hbs_schema::{Detail, EffectClass, Name, Nanos, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub session: u64,
    pub revision: u64,
    pub halted_token: Option<u64>,
    pub role: Name,
    pub member: ManualMember,
    pub args: Vec<(Name, Value)>,
    pub now: Nanos,
}
#[derive(Clone, Debug)]
pub(crate) struct Active {
    event: ManualEvent,
    action: Option<CommandAction>,
}
impl Active {
    pub(crate) fn is_intervention(&self) -> bool {
        self.event.is_intervention()
    }
}
impl Run {
    pub(crate) fn start_manual(
        &mut self,
        cx: &Context,
        req: Request,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if req.now < self.now || req.session == 0 || req.revision == 0 {
            return Err(unexpected("invalid manual session position or time"));
        }
        self.now = req.now;
        if self.expire_session(cx, out) {
            return self.advance(cx, out);
        }
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| unexpected("manual request has no live session"))?;
        if self.record_failed
            || self.control.stops != 0
            || self.safety.is_some()
            || self.emergency.is_some()
            || self.manual.is_some()
            || self.command.is_some()
            || self.authorization.is_some()
            || session.arming.is_some()
            || !matches!(self.pending, Pending::Nothing)
        {
            return Err(unexpected(
                "manual request overlaps a call, arming, or safing",
            ));
        }
        let position = match req.halted_token {
            None => matches!(self.stage, Stage::Unstarted) && cx.plan.is_none(),
            Some(t) => {
                self.control.paused
                    && matches!(self.stage, Stage::Walking(_))
                    && self.debug.as_ref().is_some_and(|d| d.token == t)
            }
        };
        if !position {
            return Err(unexpected("manual request has a stale execution position"));
        }
        // ENG-LATE fix round 1: the ladder ended this device's adapter and none is open.
        if session
            .device(&req.role)
            .is_some_and(|device| device.adapter_gone.is_some())
        {
            return Err(unexpected(
                "the safety ladder ended the adapter of this device; nothing is sent to it",
            ));
        }
        let ask = cx.ask(&self.opened, self.session.as_ref(), &req.role)?;
        let (effect, params) = match &req.member {
            ManualMember::Read(name) => {
                let reading = ask
                    .kind
                    .reading(name)
                    .ok_or_else(|| unexpected("undeclared manual reading"))?;
                (EffectClass::Observe, &reading.params)
            }
            ManualMember::Verb(name) => {
                let v = ask
                    .kind
                    .verb(name)
                    .ok_or_else(|| unexpected("undeclared manual verb"))?;
                let declared = ask.kind.effect_of(name, ask.position).ok_or_else(|| {
                    unexpected("manual verb has no declared effect at the selected position")
                })?;
                (
                    guard::bench_effect(declared, !ask.access.product_type),
                    &v.params,
                )
            }
        };
        let args = crate::command::prepare(params, &req.args)
            .map_err(|e| unexpected(e.text.as_deref().unwrap_or(&e.kind)))?;
        let mut event = ManualEvent {
            session: req.session,
            revision: req.revision,
            halted_token: req.halted_token,
            role: req.role.clone(),
            member: req.member.clone(),
            args: crate::run::line_args(args.clone()),
            effect,
            below_min: Vec::new(),
            at: self.now,
            clock: cx.clock(),
            outcome: ManualOutcome::Requested,
        };
        if effect != EffectClass::Observe && !session.armed() {
            event.outcome = ManualOutcome::Refused(RefusalError::EffectRefused { effect });
            record(out, EventBody::Manual(event));
            return Ok(());
        }
        match &req.member {
            ManualMember::Read(n) => match guard::read(&ask, n, &args, CallCause::Manual, None) {
                Ok(call) => {
                    self.manual = Some(Active {
                        event: event.clone(),
                        action: None,
                    });
                    self.emit(cx, call, CallLine::Manual(Box::new(event)), out)?;
                }
                Err(guard::Refusal::Refused(e)) => {
                    event.outcome = ManualOutcome::Refused(e);
                    record(out, EventBody::Manual(event));
                }
                Err(guard::Refusal::Undeclared) => {
                    return Err(unexpected("manual reading has no callable declaration"));
                }
            },
            ManualMember::Verb(n) => {
                let verb = ask
                    .kind
                    .verb(n)
                    .ok_or_else(|| unexpected("undeclared manual verb"))?;
                match guard::admit(&ask, verb, None, &args, None, false) {
                    Ok(cleared) => {
                        let action = CommandAction::manual(cx, event.clone(), args, cleared)?;
                        self.manual = Some(Active {
                            event,
                            action: Some(action),
                        });
                        self.advance(cx, out)?;
                    }
                    Err(guard::Refusal::Refused(e)) => {
                        event.outcome = ManualOutcome::Refused(e);
                        record(out, EventBody::Manual(event));
                    }
                    Err(guard::Refusal::Undeclared) => {
                        return Err(unexpected("manual verb is not declared for this role"));
                    }
                }
            }
        }
        Ok(())
    }
    pub(crate) fn manual_advance(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let mut active = self
            .manual
            .take()
            .ok_or_else(|| unexpected("missing manual request"))?;
        if let Some(action) = &mut active.action {
            match action.advance(self, cx, Owner::Manual, out)? {
                CommandProgress::Refused => return Ok(()),
                CommandProgress::IdentityMismatch => {
                    self.control
                        .end(hbs_record::NotRunReason::IdentityMismatch, self.now);
                    self.emergency = Some(Detail {
                        kind: "identity_mismatch".into(),
                        text: None,
                    });
                    self.emergency_end = Some(hbs_record::NotRunReason::IdentityMismatch);
                    return Ok(());
                }
                CommandProgress::Waiting => {}
            }
        }
        self.manual = Some(active);
        Ok(())
    }
    pub(crate) fn manual_answer(
        &mut self,
        cx: &Context,
        received: &Received,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let mut active = self
            .manual
            .take()
            .ok_or_else(|| unexpected("manual answer has no request"))?;
        if let Some(action) = &mut active.action {
            match action.received(self, cx, received, out)? {
                None => self.manual = Some(active),
                Some(CallReply::Unknown { detail, .. } | CallReply::Failed { detail })
                    if active.event.effect != EffectClass::Observe =>
                {
                    self.emergency = Some(detail)
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub(crate) fn interrupt_manual(
        &mut self,
        cx: &Context,
        why: Option<&Detail>,
        out: &mut Vec<Effect>,
    ) {
        let Some(active) = self.manual.take() else {
            return;
        };
        // A dispatched call or pending durable intent is settled by the safety ladder.
        let awaiting_result = matches!(
            &self.pending,
            Pending::Call {
                line: CallLine::Manual(_),
                ..
            }
        ) || self.authorization.as_ref().is_some_and(|a| a.is_manual());
        let already_settled = out.iter().any(|effect| match effect {
            Effect::Record(EventBody::Manual(event)) => {
                !matches!(&event.outcome, ManualOutcome::Requested)
            }
            _ => false,
        });
        if awaiting_result || already_settled {
            return;
        }
        let mut e = active.event;
        e.at = self.now;
        e.clock = cx.clock();
        e.outcome = ManualOutcome::Issued {
            outcome: hbs_record::LineOutcome::NotSent,
            detail: Some(why.cloned().unwrap_or_else(|| {
                crate::session::reason("interrupted", "safety interrupted manual admission")
            })),
        };
        record(out, EventBody::Manual(e));
    }
}
