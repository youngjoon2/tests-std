//! The sessions a run started (ADR 0061 decisions 2, 4 and 6; `hbs_engine.md`, "P3-C2"): what the
//! engine knows of each, the entries of the stored safe plan that stop the ones that may run, and
//! what an answer, an event or the end of the connection makes of them.
//!
//! The engine runs sessions on a simulated run only. The order of a start is the safe plan first:
//! the plan that stops the session is stored, and only a store answered `done` sends the start
//! ([`Run::emit`]). A session the engine knows `running` or does not know stays in the plan; one
//! that ended is taken out with the next plan ([`Run::refresh_session_plans`]).

use hbs_catalog::session::{Resides, STATE, SessionState};
use hbs_plan::SlotId;
use hbs_record::version7::{SafeSessionLine, SessionPart, SessionWord};
use hbs_record::{
    ActionOutcome, EventBody, LineOutcome, ReadValue, RefusalError, ResourceEvent, ResourceOp,
    ResourceOutcome, SafePlanLine,
};
use hbs_schema::{ClockName, Detail, Name, Nanos, Origin, StepRef, TimeInterval, TimeSpan, Value};

use crate::engine::EngineError;
use crate::port::{CallReply, Effect, Observed, SessionOutcome};
use crate::resources::{Received, SAFE_PLAN_ENTRIES_MAX, SessionSerial};
use crate::run::{
    Context, Pending, Run, Stage, line_args, lost_place, mismatch, record, unexpected,
};
use crate::walk::{self, Owner};

/// One session a line started.
#[derive(Clone, Debug)]
pub(crate) struct LiveSession {
    pub(crate) serial: SessionSerial,
    pub(crate) slot: SlotId,
    pub(crate) handle: Name,
    pub(crate) role: Name,
    pub(crate) session: Name,
    owner: Owner,
    step: StepRef,
    /// The start is not answered yet.
    starting: bool,
    /// The start took the handle.
    taken: bool,
    /// The last start of the handle's name.
    current: bool,
    /// The last state the engine learned, and when. `None`: no session was started.
    known: Option<(SessionWord, Nanos)>,
}

impl LiveSession {
    /// Whether the session may run: the stored safe plan stops it.
    fn may_run(&self) -> bool {
        self.starting
            || matches!(
                self.known,
                Some((SessionWord::Running | SessionWord::Unknown, _))
            )
    }
}

/// A session's call as its record line holds it.
#[derive(Clone, Debug)]
pub(crate) struct SessionLine {
    /// `None` for the engine's release.
    pub(crate) step: Option<StepRef>,
    /// `start`, `update` or `stop`.
    pub(crate) op: ResourceOp,
    pub(crate) role: Name,
    pub(crate) session: Name,
    pub(crate) serial: SessionSerial,
    pub(crate) handle: Name,
    pub(crate) args: Vec<(Name, Value)>,
    pub(crate) release: bool,
}

impl SessionLine {
    /// The `resource` line of the call.
    pub(crate) fn event(
        self,
        t: Option<TimeSpan>,
        clock: ClockName,
        outcome: ActionOutcome,
        state: Option<SessionWord>,
        values: Vec<ReadValue>,
        detail: Option<Detail>,
    ) -> EventBody {
        let start = self.op == ResourceOp::Start;
        let (outcome, refusal): (_, Option<RefusalError>) = match outcome {
            ActionOutcome::Refused(error) => (ResourceOutcome::Refused, Some(error)),
            ActionOutcome::Issued(outcome) => (resource_outcome(outcome), None),
        };
        let part = SessionPart {
            session: start.then_some((self.role, self.session)),
            // A start the guard refused got no name.
            session_id: (!(start && refusal.is_some())).then(|| self.serial.as_text()),
            args: line_args(self.args),
            t,
            at: None,
            clock: t.map(|_| clock),
            refusal,
            state,
            values,
        };
        EventBody::Resource(ResourceEvent {
            step: self.step,
            op: self.op,
            handle: self.handle,
            reading: None,
            outcome,
            engine_release: self.release,
            path: None,
            items: None,
            detail,
            session: Some(Box::new(part)),
        })
    }
}

fn resource_outcome(outcome: LineOutcome) -> ResourceOutcome {
    match outcome {
        LineOutcome::Done => ResourceOutcome::Done,
        LineOutcome::DeviceRejected => ResourceOutcome::DeviceRejected,
        LineOutcome::AdapterRejected => ResourceOutcome::AdapterRejected,
        LineOutcome::Failed => ResourceOutcome::Failed,
        LineOutcome::Unknown => ResourceOutcome::Unknown,
        LineOutcome::NotSent => ResourceOutcome::NotSent,
    }
}

/// The state a call's answer leaves the session in: what the answer says, `unknown` when nobody
/// knows how the call ended, and nothing when the call did not reach the device.
pub(crate) fn state_after(reply: &CallReply) -> Option<SessionWord> {
    match reply {
        CallReply::Session { state, .. } => Some(*state),
        CallReply::Unknown { .. } => Some(SessionWord::Unknown),
        _ => None,
    }
}

/// The name of the field `h.state` reads.
pub(crate) fn state_name() -> Result<Name, EngineError> {
    Name::new(STATE).ok_or_else(lost_place)
}

/// The engine's word for a state as a condition reads it.
fn state_value(state: SessionWord) -> Result<Value, EngineError> {
    SessionState::parse(state.as_str())
        .and_then(|state| Name::new(state.as_str()))
        .map(Value::Word)
        .ok_or_else(lost_place)
}

impl Run {
    /// The name the next session gets. It is taken with [`Run::start_session`].
    pub(crate) fn next_session(&self) -> Result<SessionSerial, EngineError> {
        u64::try_from(self.sessions.len())
            .ok()
            .and_then(|started| started.checked_add(1))
            .map(SessionSerial)
            .ok_or_else(|| unexpected("the run has no session number left"))
    }

    /// A `start` of the handle `slot` begins: the sessions it named before are no longer its.
    pub(crate) fn begin_handle(&mut self, slot: SlotId) {
        for live in self.sessions.iter_mut().filter(|live| live.slot == slot) {
            live.current = false;
        }
    }

    /// The session the handle `slot` holds, running or ended. `None` when its last `start` took
    /// no handle.
    pub(crate) fn handle_session(&self, slot: SlotId) -> Option<&LiveSession> {
        self.sessions
            .iter()
            .rev()
            .find(|live| live.slot == slot && live.current && live.taken)
    }

    pub(crate) fn session_of(&self, serial: SessionSerial) -> Option<&LiveSession> {
        self.sessions.iter().find(|live| live.serial == serial)
    }

    /// What `h.state` reads (ADR 0061 decision 4): the last state the engine learned, its origin
    /// `acknowledged`, and the instant it learned it. No call is made. A handle whose start began
    /// no session has no state, and its reader errs.
    pub(crate) fn state_read(
        &self,
        cx: &Context,
        slot: SlotId,
    ) -> Result<(Received, Nanos), EngineError> {
        let known = self
            .sessions
            .iter()
            .rev()
            .find(|live| live.slot == slot && live.current)
            .and_then(|live| live.known);
        let Some((state, learned)) = known else {
            let detail = crate::session::reason("not_started", "no session was started");
            return Ok((Received::plain(CallReply::NotSent { detail }), self.now));
        };
        let values = vec![Observed {
            name: state_name()?,
            value: state_value(state)?,
            origin: Origin::Acknowledged,
            t: TimeInterval {
                earliest: Some(learned),
                latest: learned,
            },
            clock: cx.clock(),
        }];
        Ok((Received::plain(CallReply::Done { values }), learned))
    }

    /// The session of a start the guard let through, before its safe plan is stored. `false` when
    /// the plan with it would be longer than its device's plan may be: the start is not sent, its
    /// line says so, and the stored plan stays as it is.
    pub(crate) fn start_session(
        &mut self,
        cx: &Context,
        line: &SessionLine,
        slot: SlotId,
        owner: Owner,
        out: &mut Vec<Effect>,
    ) -> Result<bool, EngineError> {
        if line.serial != self.next_session()? {
            return Err(lost_place());
        }
        let step = line.step.clone().ok_or_else(lost_place)?;
        self.sessions.push(LiveSession {
            serial: line.serial,
            slot,
            handle: line.handle.clone(),
            role: line.role.clone(),
            session: line.session.clone(),
            owner,
            step,
            starting: true,
            taken: false,
            current: true,
            known: None,
        });
        if self.plan_entries(cx, &line.role)?.len() <= SAFE_PLAN_ENTRIES_MAX {
            return Ok(true);
        }
        self.session_not_started(line.serial);
        record(
            out,
            line.clone().event(
                None,
                cx.clock(),
                ActionOutcome::Issued(LineOutcome::NotSent),
                None,
                Vec::new(),
                Some(Detail {
                    kind: "safe_plan_full".to_owned(),
                    text: None,
                }),
            ),
        );
        Ok(false)
    }

    /// A start that was not sent: there is no session.
    pub(crate) fn session_not_started(&mut self, serial: SessionSerial) {
        if let Some(live) = self.sessions.iter_mut().find(|live| live.serial == serial) {
            live.starting = false;
        }
    }

    /// The entries of the safe plan of `role`'s device: the sessions that may run, newest first;
    /// the verbs that stop the ones that live in the device; the safe verb and the releases of
    /// what is held.
    pub(crate) fn plan_entries(
        &self,
        cx: &Context,
        role: &Name,
    ) -> Result<Vec<SafePlanLine>, EngineError> {
        let opened = self
            .opened
            .iter()
            .find(|opened| opened.role == *role)
            .ok_or_else(|| unexpected("safe plan role is not open"))?;
        let mut targets = Vec::new();
        if let crate::fit::SafeFit::Reach { verb, .. } = &cx.role(role)?.safe {
            targets.push(verb.clone());
        }
        for holding in &self.held {
            if let Some((held_role, release)) = holding.safe_entry()
                && held_role == role
                && !targets.contains(release)
            {
                targets.push(release.clone());
            }
        }
        let kind = cx.kind(role)?;
        let mut entries: Vec<(Name, Option<String>)> = Vec::new();
        let mut stopping: Vec<Name> = Vec::new();
        for live in self.sessions.iter().rev() {
            if live.role != *role || !live.may_run() {
                continue;
            }
            entries.push((live.session.clone(), Some(live.serial.as_text())));
            let declared = kind
                .resources
                .session(&live.session)
                .ok_or_else(|| mismatch(role))?;
            if declared.resides == Resides::Device
                && let Some(verb) = &declared.stopped_by
                && !stopping.contains(verb)
                && !targets.contains(verb)
            {
                stopping.push(verb.clone());
            }
        }
        entries.extend(stopping.into_iter().chain(targets).map(|verb| (verb, None)));
        Ok(entries
            .into_iter()
            .flat_map(|(target, session_id)| {
                opened.channels.iter().map(move |channel| SafePlanLine {
                    channel: channel.clone(),
                    target: target.clone(),
                    delay_ms: 0,
                    grace_ms: 0,
                    session_id: session_id.clone(),
                })
            })
            .collect())
    }

    /// Whether the run started a session of `role`.
    pub(crate) fn has_sessions(&self, role: &Name) -> bool {
        self.sessions.iter().any(|live| live.role == *role)
    }

    /// Between two lines of the walk: the plan of a device whose sessions ended since it was
    /// stored is stored again without them. `true` when a store is outstanding (or the run ends
    /// because the plan before could not be stored).
    pub(crate) fn refresh_session_plans(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<bool, EngineError> {
        if self.session.is_some() || !matches!(self.stage, Stage::Walking(_)) {
            return Ok(false);
        }
        let mut roles: Vec<Name> = Vec::new();
        for live in &self.sessions {
            if !roles.contains(&live.role) {
                roles.push(live.role.clone());
            }
        }
        for role in roles {
            if self.refresh_sim_plan(cx, &role, out)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The engine learned the state of a session now: its readers are judged by it.
    fn learned(&mut self, serial: SessionSerial, state: SessionWord) {
        let now = self.now;
        let Some(live) = self.sessions.iter_mut().find(|live| live.serial == serial) else {
            return;
        };
        live.known = Some((state, now));
        if live.current
            && let Stage::Walking(walk) = &mut self.stage
        {
            walk::wake(walk, live.slot, now);
        }
    }

    /// The answer to a call of the session `serial` (`op`: what its line asked; `None` for a read
    /// of its fields), its line written: the tables of `hbs_engine.md`, "P3-C2".
    pub(crate) fn session_answered(
        &mut self,
        serial: SessionSerial,
        op: Option<ResourceOp>,
        reply: &CallReply,
    ) -> Result<(), EngineError> {
        let state = state_after(reply);
        let live = self
            .sessions
            .iter_mut()
            .find(|live| live.serial == serial)
            .ok_or_else(lost_place)?;
        if op == Some(ResourceOp::Start) {
            live.starting = false;
            // The device took the start, or nobody knows that it did not.
            live.taken = match reply {
                CallReply::Session {
                    outcome: SessionOutcome::Done { .. },
                    ..
                } => true,
                _ => state.is_some_and(|state| state != SessionWord::Failed),
            };
            if live.taken {
                let held = walk::Held::session(
                    live.owner,
                    serial,
                    live.step.clone(),
                    (live.role.clone(), live.session.clone()),
                );
                self.held.push(held);
            }
        }
        let stopped = op == Some(ResourceOp::Stop) && reply.values().is_some();
        if stopped {
            self.held.retain(|held| !held.holds_session(serial));
        }
        if let Some(state) = state {
            self.learned(serial, state);
        }
        Ok(())
    }

    /// The answer to a call of the session `serial` will not come; `sent`: its request was
    /// written, so nobody knows what it did.
    pub(crate) fn session_lost(
        &mut self,
        serial: SessionSerial,
        op: Option<ResourceOp>,
        sent: bool,
    ) -> Result<(), EngineError> {
        let detail = crate::session::reason("reply_lost", "the answer did not come");
        let reply = if sent {
            CallReply::Unknown {
                cause: crate::UnknownCause::ReplyLost,
                detail,
            }
        } else {
            CallReply::NotSent { detail }
        };
        self.session_answered(serial, op, &reply)
    }

    /// A session's event: its `ended` line and what the engine knows of it. The exchange
    /// outstanding stays outstanding, as with a stream message.
    pub(crate) fn session_event(
        &mut self,
        cx: &Context,
        serial: SessionSerial,
        state: SessionWord,
        fault: Option<Detail>,
        at: Nanos,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let live = self
            .session_of(serial)
            .filter(|live| !live.starting && live.may_run())
            .ok_or_else(|| unexpected("an event names a session that does not run"))?;
        if state == SessionWord::Running || (fault.is_some() && state != SessionWord::Unknown) {
            return Err(unexpected("a session's event says how it left `running`"));
        }
        if at < self.now {
            return Err(unexpected(
                "a session's event carries an instant before the engine clock",
            ));
        }
        let (handle, outcome) = (
            live.handle.clone(),
            if fault.is_some() {
                ResourceOutcome::Unknown
            } else {
                ResourceOutcome::Done
            },
        );
        self.now = at;
        if let Pending::Wait { streamed, .. } = &mut self.pending {
            *streamed = true;
        }
        ended(out, serial, handle, outcome, state, fault, at, cx.clock());
        self.learned(serial, state);
        Ok(())
    }

    /// The connection ended: every session it ran is not known any more. A session whose own call
    /// was outstanding is told by that call's line.
    pub(crate) fn sessions_lost(&mut self, cx: &Context, out: &mut Vec<Effect>) {
        let running: Vec<(SessionSerial, Name)> = self
            .sessions
            .iter()
            .filter(|live| matches!(live.known, Some((SessionWord::Running, _))))
            .map(|live| (live.serial, live.handle.clone()))
            .collect();
        for (serial, handle) in running {
            let detail = Detail {
                kind: "port_lost".to_owned(),
                text: None,
            };
            let (now, clock) = (self.now, cx.clock());
            ended(
                out,
                serial,
                handle,
                ResourceOutcome::Unknown,
                SessionWord::Unknown,
                Some(detail),
                now,
                clock,
            );
            self.learned(serial, SessionWord::Unknown);
        }
    }

    /// What the answer to a safe request of `role` says of the sessions of its plan, as its line
    /// holds it, and what the engine then knows of them: a session the answer does not name is
    /// not known.
    pub(crate) fn safed_sessions(
        &mut self,
        role: &Name,
        mut said: Vec<SafeSessionLine>,
    ) -> Vec<SafeSessionLine> {
        let planned: Vec<String> = self
            .sim_plans
            .iter()
            .filter(|plan| plan.role == *role)
            .flat_map(|plan| &plan.entries)
            .filter_map(|entry| entry.session_id.clone())
            .collect();
        for session_id in planned {
            if !said.iter().any(|line| line.session_id == session_id) {
                said.push(SafeSessionLine {
                    session_id,
                    commanded: None,
                    state: SessionWord::Unknown,
                    reason: None,
                });
            }
        }
        for line in &said {
            let serial = self
                .sessions
                .iter()
                .find(|live| live.serial.as_text() == line.session_id)
                .map(|live| live.serial);
            if let Some(serial) = serial {
                self.learned(serial, line.state);
            }
        }
        said
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "the members of one `ended` line; a struct for two callers adds nothing"
)]
fn ended(
    out: &mut Vec<Effect>,
    serial: SessionSerial,
    handle: Name,
    outcome: ResourceOutcome,
    state: SessionWord,
    detail: Option<Detail>,
    at: Nanos,
    clock: ClockName,
) {
    record(
        out,
        EventBody::Resource(ResourceEvent {
            step: None,
            op: ResourceOp::Ended,
            handle,
            reading: None,
            outcome,
            engine_release: false,
            path: None,
            items: None,
            detail,
            session: Some(Box::new(SessionPart {
                session_id: Some(serial.as_text()),
                at: Some(at),
                clock: Some(clock),
                state: Some(state),
                ..SessionPart::default()
            })),
        }),
    );
}
