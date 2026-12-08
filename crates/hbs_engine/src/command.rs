//! One outstanding external command in the engine. The adapter acts on formal roles
//! and the host maps its connection-local request ids to the engine invocation.
use crate::resources::Received;
use crate::value::Computed;
use crate::walk::CommandAction;
use crate::{
    CallReply, EngineError, UnknownCause, guard,
    run::{Context, Run, unexpected},
    walk::Owner,
};
use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandLookup, CommandOrigin, Effects, Output, PackState,
    Param,
};
use hbs_schema::{Detail, EffectClass, Name, Nanos, Origin, StepRef, TypeName, Value, ValueType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Invocation(pub u64);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub invocation: Invocation,
    pub command: CommandId,
    pub pack: TypeName,
    pub args: Vec<(Name, Value)>,
    pub roles: Vec<(Name, Name)>,
    pub deadline: Nanos,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callback {
    Invoke {
        formal: Name,
        member: Name,
        args: Vec<(Name, Value)>,
    },
    Wait {
        duration: Nanos,
    },
    Record {
        label: String,
        value: Value,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Callback {
        invocation: Invocation,
        ticket: u64,
        body: Callback,
        now: Nanos,
    },
    Finished {
        invocation: Invocation,
        reply: CallReply,
        now: Nanos,
    },
}
#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    Launch(Launch),
    Answer {
        invocation: Invocation,
        ticket: u64,
        answer: Answer,
    },
    Cancel(Invocation),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Empty,
    /// The result of a device callback. `lost`: an aggregate that lost samples or does not cover
    /// its window (`hbs_engine.md`, "P3-C2"): the command may see its values, and no measured
    /// output of the command rests on them.
    Invoked {
        reply: CallReply,
        lost: bool,
    },
    Rejected(Detail),
    /// The refusal of a computed command's callback (ADR 0059): a computed command reaches no
    /// device. The host writes it as an error reply `rejected` with the contract's word
    /// (`hbs_wire::command::CALLBACK_REFUSED_COMPUTED`).
    RefusedComputed,
    Final(Terminal),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminal {
    IdentityMismatch,
    NotSent(Detail),
    Unknown(Detail),
}
#[derive(Debug, Clone)]
pub(crate) enum Waiting {
    Adapter,
    Read {
        ticket: u64,
    },
    Action {
        ticket: u64,
        action: Box<CommandAction>,
    },
    Time {
        ticket: u64,
        at: Nanos,
    },
}
#[derive(Debug, Clone)]
pub(crate) struct Active {
    pub(crate) launch: Launch,
    pub(crate) step: StepRef,
    pub(crate) owner: Owner,
    pub(crate) start: Nanos,
    pub(crate) effects: Vec<EffectClass>,
    pub(crate) outputs: Vec<Output>,
    pub(crate) waiting: Waiting,
    pub(crate) seen: u64,
    pub(crate) evidence: Origin,
    /// A computed command (ADR 0059): what its computed outputs rest on. Such a command
    /// reaches no device; the engine refuses its callbacks.
    pub(crate) computed: Option<Computed>,
}
pub(crate) fn reason(kind: &str, why: &str) -> Detail {
    Detail {
        kind: kind.to_owned(),
        text: Some(why.to_owned()),
    }
}
pub(crate) fn send(out: &mut Vec<crate::Effect>, body: Effect) {
    out.push(crate::Effect::Command(Box::new(body)));
}
pub(crate) fn answer(
    out: &mut Vec<crate::Effect>,
    invocation: Invocation,
    ticket: u64,
    answer: Answer,
) {
    send(
        out,
        Effect::Answer {
            invocation,
            ticket,
            answer,
        },
    );
}
pub(crate) fn rejected(detail: &str) -> CallReply {
    CallReply::AdapterRejected {
        detail: reason("rejected", detail),
    }
}
pub(crate) fn deadline() -> CallReply {
    CallReply::Unknown {
        cause: UnknownCause::Deadline,
        detail: reason("deadline", "external command deadline elapsed"),
    }
}
fn matches_args(
    cx: &Context,
    def: &CommandDef,
    args: &[(Name, Value)],
    roles: &[(Name, Name)],
) -> bool {
    def.params.iter().all(|p| match &p.value_type {
        ValueType::Role(ty) => {
            roles
                .iter()
                .filter(|(name, role)| {
                    name == &p.name && cx.kind(role).is_ok_and(|k| &k.id.name == ty)
                })
                .count()
                == 1
        }
        ty => {
            // A parameter that follows the call (ADR 0059) has the type its call gives it.
            let Some(ty) = place_in_call(ty, &p.name, args) else {
                return false;
            };
            args.iter()
                .filter(|(name, value)| {
                    name == &p.name
                        && guard::fits(&cx.dut, &ty, value)
                        && guard::in_range(value, p.range.as_ref())
                })
                .count()
                == 1
        }
    }) && def.params.len() == args.len() + roles.len()
}

/// The type the place `own` (a parameter or an output) declared as `declared` has in a call
/// whose arguments are `args` (ADR 0059): `quantity` is a quantity of the dimension of the
/// value `own` got, a `like:<a>` and a `like = "<a>"` the dimension of the quantity `a` got, a
/// `like_unit = "<u>"` the dimension of the unit `u` got. Any other type is itself. `None` when
/// the call gives no such value.
pub fn place_in_call(
    declared: &ValueType,
    own: &Name,
    args: &[(Name, Value)],
) -> Option<ValueType> {
    let got = |name: &Name| {
        args.iter()
            .find(|(arg, _)| arg == name)
            .map(|(_, value)| value)
    };
    match declared {
        ValueType::AnyQuantity => match got(own)? {
            Value::Quantity(quantity) => Some(ValueType::Quantity(quantity.unit.dimension.clone())),
            _ => None,
        },
        ValueType::Like(followed) => match got(followed)? {
            Value::Quantity(quantity) => Some(ValueType::Quantity(quantity.unit.dimension.clone())),
            _ => None,
        },
        ValueType::LikeUnit(unit) => match got(unit)? {
            Value::Unit(unit) => Some(ValueType::Quantity(unit.dimension.clone())),
            _ => None,
        },
        other => Some(other.clone()),
    }
}

/// The unit an output's value must have in a call whose arguments are `args`: the declared
/// one, or for a `like_unit = "<u>"` output the unit `u` got (ADR 0059). `None` when the output
/// fixes no unit.
pub fn unit_in_call(output: &Output, args: &[(Name, Value)]) -> Option<hbs_schema::Unit> {
    match &output.value_type {
        ValueType::LikeUnit(unit) => args.iter().find_map(|(arg, value)| match value {
            Value::Unit(given) if arg == unit => Some(given.clone()),
            _ => None,
        }),
        _ => output.unit.clone(),
    }
}
pub(crate) struct Bound<'a> {
    pub(crate) id: &'a CommandId,
    pub(crate) args: Vec<(Name, Value)>,
    pub(crate) roles: &'a [(Name, Name)],
    /// What a computed output of the call rests on (`value::computed_of`).
    pub(crate) computed: Computed,
}
impl Active {
    pub(crate) fn close_device_callback(
        &mut self,
        terminal: Terminal,
        out: &mut Vec<crate::Effect>,
    ) {
        if let Waiting::Read { ticket } | Waiting::Action { ticket, .. } = self.waiting {
            answer(out, self.launch.invocation, ticket, Answer::Final(terminal));
            self.waiting = Waiting::Adapter;
        }
    }
}
impl Run {
    pub(crate) fn begin_command(
        &mut self,
        cx: &Context,
        call: Bound<'_>,
        step: StepRef,
        owner: Owner,
        out: &mut Vec<crate::Effect>,
    ) -> Result<(), EngineError> {
        if self.command.is_some() {
            return Err(unexpected("an external command is already running"));
        }
        let CommandLookup::Found(def) = cx.registry.command(&call.id.name) else {
            return Err(unexpected("unresolved command declaration"));
        };
        let (
            CommandKind::Code {
                roles: formal_roles,
                host_only,
            },
            CommandOrigin::Pack(pack),
            Effects::Declared(effects),
        ) = (&def.kind, &def.origin, &def.effects)
        else {
            return Err(unexpected("command declaration changed"));
        };
        // FR judgment D-8: a simulated run starts a code command that declares `host_only`;
        // its device callbacks reach the twins through the guard like every call. Any other
        // code command cannot be simulated (preflight refuses it before the engine is made).
        let simulated = cx.config.target == crate::RunTarget::Simulated;
        if simulated && !*host_only {
            return Err(unexpected(
                "the selected target cannot start an external command",
            ));
        }
        if &def.id != call.id
            || formal_roles.len() != call.roles.len()
            || !formal_roles.iter().all(|(name, ty)| {
                call.roles.iter().any(|(formal, actual)| {
                    formal == name && cx.kind(actual).is_ok_and(|kind| &kind.id.name == ty)
                })
            })
            || !cx.registry.packs().iter().any(|p| {
                p.selected
                    && &p.id == pack
                    && matches!(
                        p.state,
                        PackState::Product | PackState::Enabled | PackState::Development
                    )
            })
            || !matches_args(cx, def, &call.args, call.roles)
        {
            return Err(unexpected(
                "command or arguments do not match the enabled declaration",
            ));
        }
        let end = cx
            .config
            .call_deadline_ms
            .checked_mul(1_000_000)
            .and_then(|d| self.now.0.checked_add(d))
            .map(Nanos)
            .filter(|at| *at > self.now)
            .ok_or_else(|| unexpected("unrepresentable command deadline"))?;
        let deadline = self.teardown_at.map_or(end, |at| at.min(end));
        if deadline <= self.now {
            return Err(unexpected("no remaining command time"));
        }
        self.commands_started = self
            .commands_started
            .checked_add(1)
            .ok_or_else(|| unexpected("command number exhausted"))?;
        let launch = Launch {
            invocation: Invocation(self.commands_started),
            command: def.id.clone(),
            pack: pack.clone(),
            args: call.args,
            roles: call.roles.to_vec(),
            deadline,
        };
        self.command = Some(Active {
            launch: launch.clone(),
            step,
            owner,
            start: self.now,
            effects: effects.clone(),
            outputs: def.outputs.clone(),
            waiting: Waiting::Adapter,
            seen: 0,
            evidence: Origin::Unknown,
            computed: hbs_catalog::is_computed(def).then_some(call.computed),
        });
        send(out, Effect::Launch(launch));
        Ok(())
    }
}
/// Select callback arguments, preserving declared defaults and checking the signature.
pub fn prepare(params: &[Param], provided: &[(Name, Value)]) -> Result<Vec<(Name, Value)>, Detail> {
    let args = ordered_args(params, provided)?;
    if args.iter().any(|(name, value)| {
        params
            .iter()
            .any(|p| p.name == *name && !guard::in_range(value, p.range.as_ref()))
    }) {
        return Err(reason(
            "out_of_range",
            "callback argument outside its declared range",
        ));
    }
    Ok(args)
}

pub(crate) fn ordered_args(
    params: &[Param],
    provided: &[(Name, Value)],
) -> Result<Vec<(Name, Value)>, Detail> {
    if provided.iter().enumerate().any(|(i, (n, _))| {
        provided[..i].iter().any(|(other, _)| other == n) || !params.iter().any(|p| &p.name == n)
    }) {
        return Err(reason("rejected", "unknown or repeated callback argument"));
    }
    params
        .iter()
        .filter_map(|p| {
            let v = provided
                .iter()
                .find(|(n, _)| n == &p.name)
                .map(|(_, v)| v.clone())
                .or_else(|| p.default.clone());
            match v {
                Some(v) => Some(Ok((p.name.clone(), v))),
                None if p.required => Some(Err(reason(
                    "rejected",
                    "required callback argument missing",
                ))),
                None => None,
            }
        })
        .collect()
}
impl Active {
    pub(crate) fn outputs(&self, cx: &Context, reply: CallReply) -> CallReply {
        let CallReply::Done { values } = &reply else {
            return reply;
        };
        let args = &self.launch.args;
        if values.len() != self.outputs.len() || self.outputs.iter().any(|o| {
            let mut found = values.iter().filter(|v| v.name == o.name);
            let Some(v) = found.next() else { return true };
            // An output that follows an argument has the type the call gives it, a computed
            // one the origin its declaration gives, held by equality (ADR 0059).
            let Some(place) = place_in_call(&o.value_type, &o.name, args) else {
                return true;
            };
            // A measured or read-back output rests on what a callback of this call read.
            let unproven = matches!(
                (v.origin.rank(), Origin::SetpointReadback.rank(), self.evidence.rank()),
                (Some(rank), Some(readback), Some(evidence)) if rank >= readback && rank > evidence
            );
            found.next().is_some()
                || !guard::fits(&cx.dut, &place, &v.value)
                || unit_in_call(o, args)
                    .is_some_and(|unit| !matches!(&v.value,Value::Quantity(q) if q.unit==unit))
                || o.origin.is_none_or(|limit| !v.origin.at_most(&limit))
                || unproven
        }) {
            return CallReply::Unknown {
                cause: UnknownCause::NotUnderstood,
                detail: reason(
                    "not_understood",
                    "output names, type, unit, or origin differ from the command declaration",
                ),
            };
        }
        reply
    }
    pub(crate) fn annotation(
        &self,
        out: &mut Vec<crate::Effect>,
        cx: &Context,
        at: Nanos,
        label: String,
        value: Value,
        origin: Option<Origin>,
    ) {
        // A computed result carries the inputs it rests on (record version 5, ADR 0059); `at`
        // is when the engine took it.
        let from = match origin {
            Some(Origin::Computed) => self.computed.as_ref().map(|rests| rests.inputs.clone()),
            _ => None,
        };
        out.push(crate::Effect::Record(hbs_record::EventBody::CommandValue(
            hbs_record::CommandValue {
                step: self.step.clone(),
                command: self.launch.command.as_text(),
                label,
                value: value.into(),
                origin,
                from,
                at,
                clock: cx.clock(),
            },
        )));
    }
}

impl Run {
    pub(crate) fn command_input(
        &mut self,
        cx: &Context,
        input: Input,
        out: &mut Vec<crate::Effect>,
    ) -> Result<(), EngineError> {
        let (id, now) = match &input {
            Input::Callback {
                invocation, now, ..
            }
            | Input::Finished {
                invocation, now, ..
            } => (*invocation, *now),
        };
        let reject = |out: &mut Vec<_>, ticket, why| {
            answer(out, id, ticket, Answer::Rejected(reason("rejected", why)))
        };
        if now < self.now {
            return Err(unexpected("command input clock moved backwards"));
        }
        if self
            .command
            .as_ref()
            .is_none_or(|active| active.launch.invocation != id)
        {
            if let Input::Callback { ticket, .. } = input {
                reject(out, ticket, "parent command is closed");
            }
            return Ok(());
        }
        self.now = now;
        self.expire_session(cx, out);
        if self.emergency.is_some() || self.safety.is_some() {
            return Ok(());
        }
        let mut active = self
            .command
            .take()
            .ok_or_else(|| unexpected("no active command"))?;
        if now >= active.launch.deadline {
            if let Input::Callback { ticket, .. } = &input {
                reject(out, *ticket, "command deadline expired");
            }
            return self.end_command_deadline(cx, active, out);
        }
        match input {
            Input::Finished { reply, .. } => {
                if !matches!(active.waiting, Waiting::Adapter) {
                    self.command = Some(active);
                    self.emergency = Some(match reply {
                        CallReply::Unknown { detail, .. }
                        | CallReply::NotSent { detail }
                        | CallReply::AdapterRejected { detail }
                        | CallReply::DeviceRejected { detail }
                        | CallReply::Failed { detail } => detail,
                        CallReply::Done { .. }
                        | CallReply::Aggregate { .. }
                        | CallReply::Session { .. } => reason(
                            "command_ended",
                            "command ended with an outstanding callback",
                        ),
                    });
                    return Ok(());
                }
                let reply = active.outputs(cx, reply);
                self.command_ended(cx, active, reply, out)
            }
            Input::Callback { ticket, body, .. } => {
                if active.computed.is_some() {
                    // A computed command reaches no device (ADR 0059): every callback of it is
                    // refused before the guard, the clock moves for none, and the call goes on
                    // waiting for its result (`hbs_engine.md`, "계산 코드 명령"). The host writes
                    // the refusal with the contract's word (`computed_command`).
                    answer(out, id, ticket, Answer::RefusedComputed);
                } else if self.control.stops != 0 || self.control.paused {
                    reject(out, ticket, "script control prevents a new callback");
                } else if ticket <= active.seen || !matches!(active.waiting, Waiting::Adapter) {
                    reject(
                        out,
                        ticket,
                        "duplicate callback or callback already in progress",
                    );
                } else {
                    active.seen = ticket;
                    match body {
                        Callback::Record { label, value } => {
                            active.annotation(out, cx, now, label, value, None);
                            answer(out, id, ticket, Answer::Empty);
                        }
                        Callback::Wait { duration } => {
                            match now.0.checked_add(duration.0).map(Nanos) {
                                Some(at) if at < active.launch.deadline => {
                                    active.waiting = Waiting::Time { ticket, at }
                                }
                                _ => reject(out, ticket, "wait exceeds parent deadline"),
                            }
                        }
                        Callback::Invoke {
                            formal,
                            member,
                            args,
                        } => {
                            if let Err(why) = self.command_member(
                                cx,
                                &mut active,
                                ticket,
                                &formal,
                                &member,
                                args,
                                out,
                            )? {
                                answer(out, id, ticket, Answer::Rejected(why));
                            }
                        }
                    }
                }
                self.command = Some(active);
                Ok(())
            }
        }
    }
    pub(crate) fn end_command_deadline(
        &mut self,
        cx: &Context,
        active: Active,
        out: &mut Vec<crate::Effect>,
    ) -> Result<(), EngineError> {
        if !matches!(self.pending, crate::run::Pending::Nothing) || self.authorization.is_some() {
            self.command = Some(active);
            self.emergency = Some(reason(
                "deadline",
                "command callback outcome is not known at deadline",
            ));
            return Ok(());
        }
        send(out, Effect::Cancel(active.launch.invocation));
        self.command_ended(cx, active, deadline(), out)
    }
    #[expect(
        clippy::too_many_arguments,
        reason = "one callback, its declaring invocation, and the running guard"
    )]
    fn command_member(
        &mut self,
        cx: &Context,
        active: &mut Active,
        ticket: u64,
        formal: &Name,
        member: &Name,
        args: Vec<(Name, Value)>,
        out: &mut Vec<crate::Effect>,
    ) -> Result<Result<(), Detail>, EngineError> {
        let Some((_, role)) = active.launch.roles.iter().find(|(name, _)| name == formal) else {
            return Ok(Err(reason(
                "rejected",
                "formal role is outside the command declaration",
            )));
        };
        let ask = cx.ask(&self.opened, self.session.as_ref(), role)?;
        let (reading, verb) = (ask.kind.reading(member), ask.kind.verb(member));
        match (reading, verb) {
            (Some(reading), None) if active.effects.contains(&EffectClass::Observe) => {
                let args = match prepare(&reading.params, &args) {
                    Ok(a) => a,
                    Err(why) => return Ok(Err(why)),
                };
                let line = crate::run::CallLine::Read {
                    step: Some(active.step.clone()),
                    role: role.clone(),
                    reading: member.clone(),
                    cause: hbs_record::ReadCause::Line,
                    args: args.clone(),
                    handle: None,
                };
                match guard::read(
                    &ask,
                    member,
                    &args,
                    crate::CallCause::Line,
                    Some(active.step.clone()),
                ) {
                    Ok(cleared) => {
                        self.emit(cx, cleared, line, out)?;
                        active.waiting = Waiting::Read { ticket };
                    }
                    Err(guard::Refusal::Refused(e)) => {
                        crate::run::record(out, line.refused(e, cx.clock()));
                        return Ok(Err(reason(
                            "rejected",
                            "callback guard refused the reading",
                        )));
                    }
                    Err(guard::Refusal::Undeclared) => {
                        return Ok(Err(reason("rejected", "callback reading is not a level")));
                    }
                }
            }
            (None, Some(_)) => {
                match CommandAction::admit(self, cx, role, member, args, active, out) {
                    Ok(action) => {
                        active.waiting = Waiting::Action {
                            ticket,
                            action: Box::new(action),
                        }
                    }
                    Err(why) => return Ok(Err(why)),
                }
            }
            _ => {
                return Ok(Err(reason(
                    "rejected",
                    "undeclared, ambiguous or disallowed callback member",
                )));
            }
        }
        Ok(Ok(()))
    }
    pub(crate) fn command_advance(
        &mut self,
        cx: &Context,
        out: &mut Vec<crate::Effect>,
    ) -> Result<(), EngineError> {
        let mut active = self
            .command
            .take()
            .ok_or_else(|| unexpected("no active command"))?;
        let id = active.launch.invocation;
        if self.now >= active.launch.deadline {
            return self.end_command_deadline(cx, active, out);
        }
        match &mut active.waiting {
            Waiting::Action { ticket, action } => {
                match action.advance(self, cx, active.owner, out)? {
                    crate::walk::CommandProgress::Waiting => {}
                    crate::walk::CommandProgress::IdentityMismatch => {
                        let cause = Detail {
                            kind: "identity_mismatch".into(),
                            text: None,
                        };
                        answer(out, id, *ticket, Answer::Final(Terminal::IdentityMismatch));
                        active.waiting = Waiting::Adapter;
                        self.control
                            .end(hbs_record::NotRunReason::IdentityMismatch, self.now);
                        self.emergency = Some(cause);
                        self.emergency_end = Some(hbs_record::NotRunReason::IdentityMismatch);
                    }
                    crate::walk::CommandProgress::Refused => {
                        answer(
                            out,
                            id,
                            *ticket,
                            Answer::Rejected(reason("rejected", "callback guard refused the verb")),
                        );
                        active.waiting = Waiting::Adapter;
                    }
                }
            }
            Waiting::Time { ticket, at } if *at <= self.now => {
                answer(out, id, *ticket, Answer::Empty);
                active.waiting = Waiting::Adapter;
            }
            Waiting::Time { at, .. } => {
                self.pending = crate::run::Pending::Wait {
                    at: *at,
                    streamed: false,
                };
                out.push(crate::Effect::WaitUntil { at: *at });
            }
            Waiting::Adapter | Waiting::Read { .. } => {}
        }
        self.command = Some(active);
        Ok(())
    }
    pub(crate) fn command_call_answer(
        &mut self,
        cx: &Context,
        received: &Received,
        out: &mut Vec<crate::Effect>,
    ) -> Result<(), EngineError> {
        let mut active = self
            .command
            .take()
            .ok_or_else(|| unexpected("no command requested this call"))?;
        let (ticket, got) = match &mut active.waiting {
            Waiting::Read { ticket } => (*ticket, Some(received.reply.clone())),
            Waiting::Action { ticket, action } => {
                (*ticket, action.received(self, cx, received, out)?)
            }
            _ => return Err(unexpected("command is not waiting for a device")),
        };
        if let Some(answered) = got {
            // An aggregate that lost samples proves nothing: no output rests on it.
            if let Some(values) = answered.values().filter(|_| !received.lost) {
                for value in values {
                    if !value.origin.at_most(&active.evidence) {
                        active.evidence = value.origin;
                    }
                }
            }
            answer(
                out,
                active.launch.invocation,
                ticket,
                Answer::Invoked {
                    reply: answered,
                    lost: received.lost,
                },
            );
            active.waiting = Waiting::Adapter;
        }
        self.command = Some(active);
        Ok(())
    }
    fn command_ended(
        &mut self,
        cx: &Context,
        active: Active,
        reply: CallReply,
        out: &mut Vec<crate::Effect>,
    ) -> Result<(), EngineError> {
        if let CallReply::Done { values } = &reply {
            for value in values {
                active.annotation(
                    out,
                    cx,
                    self.now,
                    value.name.as_str().to_owned(),
                    value.value.clone(),
                    Some(value.origin),
                );
            }
        }
        let crate::run::Stage::Walking(mut walk) =
            std::mem::replace(&mut self.stage, crate::run::Stage::Finished)
        else {
            return Err(unexpected("command has no active script node"));
        };
        crate::walk::command_ended(
            self,
            cx,
            &mut walk,
            &reply,
            hbs_schema::TimeSpan {
                start: active.start,
                end: self.now,
            },
            active.computed.as_ref(),
            out,
        )?;
        self.stage = crate::run::Stage::Walking(walk);
        Ok(())
    }
}
