//! The run behind [`Engine::handle`](crate::Engine::handle): where the run stands, which
//! exchange is outstanding, and the record lines of each step (description document, sections
//! 4, 5 and 16).
//!
//! The run stores the safe plan of every opened role, walks the file scopes of the plan (the
//! file `setup`, the selected tests, the file `teardown`, the releases of the file scope), then
//! safes the opened roles and ends. A test is `enter`, its `setup`, its `watch` lines armed, its
//! body, the watches disarmed, its `teardown`, the releases of what it still holds, `leave`.
//! Each part is a stack of frames (the nested `step`, `call` and loop scopes) over the plan's
//! nodes ([`crate::walk`]). The run goes on until it has to ask the host for something (a call,
//! a safe plan to store, a safe request, a subscription, a time to reach) or the run is over;
//! the answer comes with the next input.

use std::mem;
use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_catalog::{DeviceType, Registry};
use hbs_plan::RunnablePlan;
use hbs_record::version7::SafeSessionLine;
use hbs_record::{
    ActionEvent, ActionOutcome, EndState, EndStateEvent, EventBody, FaultEvent, FaultKind,
    LineOutcome, LineThrough, LineValue, MarkEvent, ReadCause, ReadEvent, ReadValue, RefusalError,
    SafeChannelLine, SafeEvent, SafeNothing, SafePlanEvent, SafePlanLine, StreamEvent,
    StreamItemLine, StreamRef, SubscribeEvent,
};
use hbs_schema::{
    ClockName, Detail, EffectClass, LimitNote, Name, Nanos, StepRef, TimeSpan, Value, Verdict,
};

use crate::call::{CallCause, CallSerial};
use crate::engine::EngineError;
use crate::fit::{Fitted, RoleFit, SafeFit};
use crate::guard::{Access, Ask, CheckedCall, Cleared};
use crate::judge::{self, Against};
use crate::live::{LiveSession, SessionLine};
use crate::port::{
    CallReply, Effect, ExchangeOutcome, Input, ItemIn, OpenedRole, Outstanding, RunEnd,
    SafeChannelResult, SessionOutcome, StreamBatch, UnknownCause,
};
use crate::resources::{Received, SessionSerial};
use crate::session::Session;
use crate::stream::Subscription;
use crate::target::RunConfig;
use crate::value::Slots;
use crate::walk::{self, Walk};

/// The revision of the one safe plan a run stores per role.
const SAFE_PLAN_REVISION: u64 = 1;

/// What a run is given and never changes.
#[derive(Debug)]
pub(crate) struct Context {
    pub(crate) plan: Option<RunnablePlan>,
    pub(crate) fitted: Fitted,
    pub(crate) registry: Arc<Registry>,
    pub(crate) dut: Arc<DutProfile>,
    pub(crate) config: RunConfig,
}

impl Context {
    pub(crate) fn script(&self) -> Result<&RunnablePlan, EngineError> {
        self.plan
            .as_ref()
            .ok_or_else(|| unexpected("the bench session has no selected test plan"))
    }
    /// Whether the lines of the tests are asked for as they run (ADR 0076).
    pub(crate) fn live(&self) -> bool {
        self.plan.as_ref().is_some_and(|plan| plan.plan().is_live())
    }
    pub(crate) fn clock(&self) -> ClockName {
        self.config.clock()
    }

    /// Whether the run is simulated: then the engine clock is the simulator's virtual time, and
    /// the times a twin reports and the time the simulator reached are evidence (section 16.4's
    /// named exception, B16 (a) and (c)).
    pub(crate) fn simulated(&self) -> bool {
        !self.config.requires_arming()
    }

    pub(crate) fn role(&self, role: &Name) -> Result<&RoleFit, EngineError> {
        self.fitted
            .roles
            .iter()
            .find(|planned| planned.role == *role)
            .ok_or_else(|| mismatch(role))
    }

    /// The type of a role of the plan, read from the registry.
    pub(crate) fn kind(&self, role: &Name) -> Result<&DeviceType, EngineError> {
        let planned = self.role(role)?;
        self.registry
            .types()
            .get(planned.kind)
            .ok_or_else(|| mismatch(role))
    }

    /// What the guard sees of `role` in this run.
    pub(crate) fn ask<'a>(
        &'a self,
        opened: &'a [OpenedRole],
        session: Option<&'a Session>,
        role: &'a Name,
    ) -> Result<Ask<'a>, EngineError> {
        let planned = self.role(role)?;
        let kind = self.kind(role)?;
        let opened = opened
            .iter()
            .find(|opened| opened.role == *role)
            .ok_or_else(|| unexpected("a line calls a role the run did not open"))?;
        Ok(Ask {
            kind,
            dut: &self.dut,
            role,
            position: planned.position.as_ref(),
            opened,
            images: self.plan.as_ref().map_or(&[], RunnablePlan::images),
            access: Access {
                requires_arming: self.config.requires_arming(),
                armed: session.is_some_and(Session::armed),
                product_type: self
                    .registry
                    .pack_of_type(&kind.id)
                    .is_some_and(|pack| pack.state == hbs_catalog::PackState::Product),
                safe_verified: session.and_then(|s| s.device(role)).is_some_and(|d| {
                    d.description.verification.iter().any(|v| {
                        v.capability == hbs_record::Capability::SafetyEof
                            && v.level == hbs_record::VerificationLevel::SelfSimulated
                    })
                }),
            },
            generation: session
                .and_then(|session| session.device(role))
                .map_or(0, |device| device.generation),
        })
    }
}

/// A plan that does not fit the declarations at `role`. `Engine::new` refuses such a plan, so
/// a run meets this only if the declarations had changed, which they cannot.
pub(crate) fn mismatch(role: &Name) -> EngineError {
    EngineError::ContextMismatch { role: role.clone() }
}

pub(crate) fn unexpected(detail: &str) -> EngineError {
    EngineError::UnexpectedInput {
        detail: detail.to_owned(),
    }
}

/// The run lost its place: an input reached a step that does not wait for it. Every input is
/// matched against the outstanding exchange first, so this does not occur.
pub(crate) fn lost_place() -> EngineError {
    unexpected("the run has no step that waits for this input")
}

/// Where a run stands. Cloned for every input, so that an input the run does not take leaves
/// it as it was.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub(crate) session: Option<Session>,
    pub(crate) command: Option<crate::command::Active>,
    /// The program of the live test under way (ADR 0076).
    pub(crate) program: Option<crate::program::Active>,
    /// What the program's input is where the walk stands, while that input is taken.
    pub(crate) program_bound: Option<crate::program::Bound>,
    pub(crate) programs_started: u64,
    pub(crate) manual: Option<crate::manual::Active>,
    pub(crate) debug: Option<crate::debug::Debugger>,
    pub(crate) commands_started: u64,
    pub(crate) authorization: Option<crate::journal::Authorization>,
    pub(crate) journal: crate::journal::Journal,
    pub(crate) emergency: Option<Detail>,
    /// The end of the run `emergency` is for, when the place that set it named one (FX-ENG5):
    /// set with it and taken with it. Without one, the emergency is an error that ended the run
    /// (`run_error`, [`crate::ladder`]'s `begin_scoped_safety`).
    pub(crate) emergency_end: Option<hbs_record::NotRunReason>,
    pub(crate) safety: Option<crate::ladder::Safety>,
    pub(crate) record_failed: bool,
    pub(crate) control: crate::control::Control,
    pub(crate) teardown_at: Option<Nanos>,
    pub(crate) sim_plans: Vec<crate::sim_safety::StoredPlan>,
    pub(crate) sim_deferred: Option<crate::sim_safety::Deferred>,
    pub(crate) completed_releases: Vec<Name>,
    /// Roles with a safe position whose `released_by` release (a verb other than the position)
    /// ended `done` since their last energize: the confirm read does not read that part
    /// (section 17.14).
    pub(crate) released_unread: Vec<Name>,
    /// The engine clock: the last time an input gave.
    pub(crate) now: Nanos,
    /// The number of calls made so far; the last serial.
    pub(crate) calls: u64,
    pub(crate) opened: Vec<OpenedRole>,
    /// The roles an `energize` call was made for, in the order of their first one.
    pub(crate) energized: Vec<Name>,
    /// The roles whose channels have their end state lines.
    pub(crate) ended: Vec<Name>,
    pub(crate) stage: Stage,
    pub(crate) pending: Pending,
    /// The names the run filled (`let`, loop variables).
    pub(crate) slots: Slots,
    /// What the scopes hold (H1), oldest first.
    pub(crate) held: Vec<walk::Held>,
    /// The sessions the run started, in the order of their names (`r1` first).
    pub(crate) sessions: Vec<LiveSession>,
    /// The subscriptions of the run, in subscribe order: `StreamRef(i + 1)`.
    pub(crate) streams: Vec<Subscription>,
    /// The identity of the run was verified (section 16.11 step 7).
    pub(crate) identified: bool,
    /// A run suite's stop policy (ADR 0058): the fold of the test under way by the record's
    /// rules, from the lines this run wrote (`None`: the plan has no stop word to read a
    /// verdict for, or the policy can no longer stop the suite, or the fold met a fault and the
    /// run ends for it, [`Run::suite_fault`]).
    pub(crate) suite_fold: Option<hbs_record::TestFold>,
    /// How many effects of the answer to the input being taken the fold took already.
    pub(crate) suite_fed: usize,
}

#[derive(Clone, Debug)]
pub(crate) enum Stage {
    Unstarted,
    /// Storing the safe plans of the opened roles in `order`; `next` is the one due.
    SafePlans {
        order: Vec<Name>,
        next: usize,
    },
    Walking(Walk),
    Safing(Safing),
    Finished,
}

/// The exchange the host is to answer.
#[derive(Clone, Debug)]
pub(crate) enum Pending {
    Nothing,
    SafePlan {
        role: Name,
        revision: u64,
        entries: Vec<SafePlanLine>,
    },
    Call {
        serial: CallSerial,
        /// The engine clock when the call was given to the host.
        sent: Nanos,
        line: CallLine,
    },
    Safe {
        role: Name,
        sent: Nanos,
    },
    Wait {
        at: Nanos,
        /// A stream message came since the wait was given (V5).
        streamed: bool,
    },
    Subscribe {
        stream: StreamRef,
        sent: Nanos,
    },
    /// A barrier, for the line at `step` (the first line of its arming that needs the stream,
    /// or the watch it closes).
    Mark {
        stream: StreamRef,
        sent: Nanos,
        step: StepRef,
    },
    /// A person line asks a person (FX-ASK1): no device exchange is outstanding, so a stop, a
    /// pause and the safing withdraw it as they withdraw a wait. `until` is the request's.
    Person {
        until: Nanos,
    },
}

/// The record line a call gets when its result is known.
#[derive(Clone, Debug)]
pub(crate) enum CallLine {
    Manual(Box<hbs_record::ManualEvent>),
    Action {
        step: StepRef,
        role: Name,
        verb: Name,
        args: Vec<(Name, Value)>,
        below_min: Vec<LimitNote>,
        release: bool,
    },
    Read {
        step: Option<StepRef>,
        role: Name,
        /// The reading; of a handle read the session's declared name.
        reading: Name,
        cause: ReadCause,
        args: Vec<(Name, Value)>,
        /// A read of the fields of a session (`h.<field>`): its handle and its name.
        handle: Option<(Name, SessionSerial)>,
    },
    /// A session's start, update or stop.
    Session(Box<SessionLine>),
}

/// The end safing (sections 5.7 and 16.12).
#[derive(Clone, Debug)]
pub(crate) struct Safing {
    order: Vec<Name>,
    index: usize,
    step: SafeStep,
}

#[derive(Clone, Debug)]
enum SafeStep {
    /// The safe request of the role is due, or outstanding.
    Start,
    /// The safe request was answered; the confirm read is due.
    Safed {
        done: bool,
        channels: Vec<SafeChannelResult>,
    },
    /// The confirm read is outstanding.
    Confirming {
        done: bool,
        channels: Vec<SafeChannelResult>,
    },
}

pub(crate) fn record(out: &mut Vec<Effect>, body: EventBody) {
    out.push(Effect::Record(body));
}

/// The line result and detail of a call's answer (section 7: the variant as it is, the detail
/// as the host gave it).
fn outcome_of(reply: &CallReply) -> (LineOutcome, Option<Detail>) {
    match reply {
        CallReply::Done { .. }
        | CallReply::Aggregate { .. }
        | CallReply::Session {
            outcome: SessionOutcome::Done { .. },
            ..
        } => (LineOutcome::Done, None),
        CallReply::DeviceRejected { detail }
        | CallReply::Session {
            outcome: SessionOutcome::DeviceRejected { detail },
            ..
        } => (LineOutcome::DeviceRejected, Some(detail.clone())),
        CallReply::Failed { detail }
        | CallReply::Session {
            outcome: SessionOutcome::Failed { detail },
            ..
        } => (LineOutcome::Failed, Some(detail.clone())),
        CallReply::AdapterRejected { detail } => {
            (LineOutcome::AdapterRejected, Some(detail.clone()))
        }
        CallReply::NotSent { detail } => (LineOutcome::NotSent, Some(detail.clone())),
        CallReply::Unknown { detail, .. } => (LineOutcome::Unknown, Some(detail.clone())),
    }
}

pub(crate) fn exchange_of(outcome: ExchangeOutcome) -> (LineOutcome, Option<Detail>) {
    match outcome {
        ExchangeOutcome::Done => (LineOutcome::Done, None),
        ExchangeOutcome::AdapterRejected { detail } => (LineOutcome::AdapterRejected, Some(detail)),
        ExchangeOutcome::NotSent { detail } => (LineOutcome::NotSent, Some(detail)),
        ExchangeOutcome::Unknown { detail, .. } => (LineOutcome::Unknown, Some(detail)),
    }
}

/// The arguments of a call as a line holds them: every value is one the engine holds
/// (`hbs_record.md` 4.5).
pub(crate) fn line_args(args: Vec<(Name, Value)>) -> Vec<(Name, LineValue)> {
    args.into_iter()
        .map(|(name, value)| (name, value.into()))
        .collect()
}

/// An item of a stream message as its `event` line holds it: what the host understood, with
/// the time and clock the adapter reported, or the text it received (`hbs_record.md` 4.2).
fn item_line(item: &ItemIn) -> StreamItemLine {
    match item {
        ItemIn::Understood(item) => StreamItemLine::Understood {
            t: item.t,
            clock: item.clock,
            origin: item.origin,
            data: line_args(item.values.clone()),
        },
        ItemIn::Raw(text) => StreamItemLine::Raw(text.clone()),
    }
}

impl CallLine {
    pub(crate) fn role(&self) -> &Name {
        match self {
            Self::Manual(e) => &e.role,
            Self::Action { role, .. } | Self::Read { role, .. } => role,
            Self::Session(line) => &line.role,
        }
    }
    /// The session the call is of, and what its line asks of it (`None`: a read of its fields).
    pub(crate) fn session(&self) -> Option<(SessionSerial, Option<hbs_record::ResourceOp>)> {
        match self {
            Self::Session(line) => Some((line.serial, Some(line.op))),
            Self::Read {
                handle: Some((_, serial)),
                ..
            } => Some((*serial, None)),
            _ => None,
        }
    }
    fn verb(&self) -> Option<(&Name, &Name)> {
        match self {
            Self::Action { role, verb, .. } => Some((role, verb)),
            Self::Manual(e) => match &e.member {
                hbs_record::ManualMember::Verb(n) => Some((&e.role, n)),
                _ => None,
            },
            _ => None,
        }
    }
    /// The answer to the call as the engine judges it.
    pub(crate) fn received(&self, cx: &Context, reply: CallReply) -> Result<Received, EngineError> {
        Ok(match self {
            Self::Read {
                role,
                reading,
                args,
                ..
            } => Received::reading(cx.kind(role)?, reading, args, reply),
            // Nothing is judged by a person's read.
            Self::Action { .. } | Self::Manual(_) | Self::Session(_) => Received::plain(reply),
        })
    }
    /// The line of a call whose answer came.
    pub(crate) fn record_answer(
        self,
        reply: &CallReply,
        at: TimeSpan,
        clock: ClockName,
        out: &mut Vec<Effect>,
    ) {
        let (outcome, detail) = outcome_of(reply);
        let values = reply
            .values()
            .unwrap_or_default()
            .iter()
            .map(|value| ReadValue {
                field: value.name.clone(),
                value: value.value.clone().into(),
                origin: value.origin,
                t: value.t,
                clock: value.clock,
            })
            .collect();
        let basis = reply.basis().copied();
        if let Self::Session(line) = self {
            let state = crate::live::state_after(reply);
            let outcome = ActionOutcome::Issued(outcome);
            record(
                out,
                line.event(Some(at), clock, outcome, state, values, detail),
            );
            return;
        }
        if let Self::Manual(e) = &self
            && let hbs_record::ManualMember::Read(reading) = &e.member
        {
            record(
                out,
                EventBody::Read(ReadEvent {
                    step: None,
                    role: e.role.clone(),
                    reading: reading.clone(),
                    cause: ReadCause::Manual,
                    args: e.args.clone(),
                    t: Some(at),
                    clock: Some(clock),
                    outcome: ActionOutcome::Issued(outcome),
                    values,
                    detail: detail.clone(),
                    handle: None,
                    basis,
                }),
            );
            record(
                out,
                self.line(
                    Some(at),
                    clock,
                    ActionOutcome::Issued(outcome),
                    Vec::new(),
                    detail,
                ),
            );
            return;
        }
        let mut line = self.line(
            Some(at),
            clock,
            ActionOutcome::Issued(outcome),
            values,
            detail,
        );
        if let EventBody::Read(read) = &mut line {
            read.basis = basis;
        }
        record(out, line);
    }

    /// The line of a call whose answer will not come: the port was lost.
    pub(crate) fn lost(
        mut self,
        now: Nanos,
        t: Option<TimeSpan>,
        clock: ClockName,
        outcome: LineOutcome,
        detail: Detail,
    ) -> EventBody {
        if let Self::Manual(e) = &mut self {
            e.at = now;
        }
        self.line(
            t,
            clock,
            ActionOutcome::Issued(outcome),
            Vec::new(),
            Some(detail),
        )
    }

    /// The line of a call the guard refused: no time, no value, no detail (section 5.6 and
    /// 16.11 "거부의 기록").
    pub(crate) fn refused(self, error: RefusalError, clock: ClockName) -> EventBody {
        self.line(None, clock, ActionOutcome::Refused(error), Vec::new(), None)
    }

    fn line(
        self,
        t: Option<TimeSpan>,
        clock: ClockName,
        outcome: ActionOutcome,
        values: Vec<ReadValue>,
        detail: Option<Detail>,
    ) -> EventBody {
        let run_clock = clock;
        let clock = t.map(|_| clock);
        match self {
            CallLine::Manual(mut e) => {
                if let Some(span) = t {
                    e.at = span.end;
                }
                e.outcome = match outcome {
                    ActionOutcome::Issued(v) => {
                        hbs_record::ManualOutcome::Issued { outcome: v, detail }
                    }
                    ActionOutcome::Refused(r) => hbs_record::ManualOutcome::Refused(r),
                };
                EventBody::Manual(*e)
            }
            CallLine::Action {
                step,
                role,
                verb,
                args,
                below_min,
                release,
            } => {
                let below_min = match outcome {
                    ActionOutcome::Issued(_) => below_min.into_iter().map(Into::into).collect(),
                    ActionOutcome::Refused(_) => Vec::new(),
                };
                EventBody::Action(ActionEvent {
                    step,
                    role,
                    verb,
                    args: line_args(args),
                    t,
                    clock,
                    outcome,
                    below_min,
                    detail,
                    engine_release: release,
                })
            }
            CallLine::Session(line) => {
                // Without an answer the session's state after a call that was sent is not known.
                let state = matches!(outcome, ActionOutcome::Issued(LineOutcome::Unknown))
                    .then_some(hbs_record::version7::SessionWord::Unknown);
                line.event(t, run_clock, outcome, state, values, detail)
            }
            CallLine::Read {
                step,
                role,
                reading,
                cause,
                args,
                handle,
            } => EventBody::Read(ReadEvent {
                step,
                role,
                reading,
                cause,
                t,
                clock,
                outcome,
                values,
                detail,
                args: line_args(args),
                handle: handle.map(|(name, _)| name),
                basis: None,
            }),
        }
    }
}

impl Run {
    pub(crate) fn new(slots: usize) -> Run {
        Run {
            command: None,
            program: None,
            program_bound: None,
            programs_started: 0,
            manual: None,
            debug: None,
            commands_started: 0,
            session: None,
            authorization: None,
            journal: crate::journal::Journal::new(),
            emergency: None,
            emergency_end: None,
            safety: None,
            record_failed: false,
            control: crate::control::Control::default(),
            teardown_at: None,
            sim_plans: Vec::new(),
            sim_deferred: None,
            completed_releases: Vec::new(),
            released_unread: Vec::new(),
            now: Nanos(0),
            calls: 0,
            opened: Vec::new(),
            energized: Vec::new(),
            ended: Vec::new(),
            stage: Stage::Unstarted,
            pending: Pending::Nothing,
            slots: Slots::new(slots),
            held: Vec::new(),
            sessions: Vec::new(),
            streams: Vec::new(),
            identified: false,
            suite_fold: None,
            suite_fed: 0,
        }
    }

    pub(crate) fn is_finished(&self) -> bool {
        matches!(self.stage, Stage::Finished)
    }

    /// One input: the effects that follow, or why the input is not taken. On an error the
    /// caller drops this run and keeps the one it cloned it from.
    ///
    /// A run suite's stop policy (ADR 0058) folds every line of the answer, in order, after
    /// the lines the walk folded while it was made (`suite_verdict`).
    pub(crate) fn handle(
        &mut self,
        cx: &Context,
        input: Input,
    ) -> Result<Vec<Effect>, EngineError> {
        self.suite_fed = 0;
        self.program_begins();
        let mut out = self.handle_input(cx, input)?;
        self.suite_answered(&out);
        self.program_ends(&mut out);
        Ok(out)
    }

    /// The rest of an answer for the suite's fold, once the answer is made. A fault while the
    /// walk goes on and no end came is the run's error ([`Run::suite_fault`]): the policy could
    /// still have to stop the suite. One after an end or after the walk changes nothing the
    /// policy decides: the fold is dropped and the end goes on as it is.
    fn suite_answered(&mut self, out: &[Effect]) {
        if let Some(fault) = self.suite_feed(out)
            && matches!(self.stage, Stage::Walking(_))
            && self.control.unrun.is_none()
        {
            self.suite_fault(fault);
        }
    }

    /// The lines of `out` the suite's fold did not take yet, taken in order ([`fold_answer`]).
    /// A fault drops the fold and is given back: the policy no longer reads a verdict.
    fn suite_feed(&mut self, out: &[Effect]) -> Option<String> {
        let fold = self.suite_fold.as_mut()?;
        let fault = fold_answer(fold, self.suite_fed, out).err();
        self.suite_fed = out.len();
        if fault.is_some() {
            self.suite_fold = None;
        }
        fault
    }

    /// The verdict of the test whose `leave` is the last line of `out` (ADR 0058), folded by
    /// the record's rules from every line of the test the run wrote. `None` when the fold cannot
    /// give it (a line it refused, an answer that shrank, a test left without its verdict): the
    /// run then ends for that error ([`Run::suite_fault`]) and no policy is applied.
    pub(crate) fn suite_verdict(&mut self, out: &[Effect]) -> Option<Verdict> {
        let fault = match self.suite_feed(out) {
            Some(fault) => fault,
            None => match self.suite_fold.as_ref().map(hbs_record::TestFold::left) {
                Some(Some(verdict)) => return Some(verdict),
                Some(None) => "the test that ended has no folded verdict".to_owned(),
                None => "the suite's stop policy has no fold".to_owned(),
            },
        };
        self.suite_fold = None;
        self.suite_fault(fault);
        None
    }

    /// The suite's fold met a fault while its stop policy may still stop the suite (F6 of the
    /// SUITE-N1 review, judgment J143): the policy cannot read a verdict, so it decides nothing,
    /// and the run is not left to go on without the policy it declared. It ends as for every
    /// other error the engine meets while it walks (`hbs_engine.md` 「실행 묶음」): an emergency
    /// without an end of its own (`suite_unfolded`), which the next turn of
    /// [`Run::advance`] takes, so the run's end is `run_error` and its safety sequence runs as
    /// now (`begin_scoped_safety`). An emergency already set stays.
    pub(crate) fn suite_fault(&mut self, fault: String) {
        if self.emergency.is_none() {
            self.emergency = Some(crate::session::reason("suite_unfolded", fault));
        }
    }

    fn handle_input(&mut self, cx: &Context, input: Input) -> Result<Vec<Effect>, EngineError> {
        if self.is_finished() {
            return Err(EngineError::AlreadyFinished);
        }
        if let Input::Safety(input) = input {
            return self.safety_input(cx, *input);
        }
        if let Input::Manual(request) = input {
            let mut out = Vec::new();
            self.start_manual(cx, *request, &mut out)?;
            return Ok(out);
        }
        if let Input::Debug { now, token, action } = input {
            let mut out = Vec::new();
            self.debug_request(cx, now, token, *action, &mut out)?;
            return Ok(out);
        }
        if self.safety.is_some() {
            if let Input::Reply { serial, reply, at } = input {
                return self.safety_reply(cx, serial, reply, at);
            }
            if let Input::Subscribed {
                stream,
                outcome,
                at,
            } = input
            {
                return self.interrupted_stream(cx, stream, outcome, None, at, false);
            }
            if let Input::Marked {
                stream,
                outcome,
                mark_seq,
                at,
            } = input
            {
                return self.interrupted_stream(cx, stream, outcome, mark_seq, at, true);
            }
            if !matches!(input, Input::Stream { .. }) {
                return Err(unexpected("safety work is outstanding"));
            }
        }
        if self.session.as_ref().is_some_and(|s| s.arming.is_some()) {
            if let Input::Reply { serial, reply, at } = input {
                return self.arming_reply(cx, serial, reply, at);
            }
            return Err(unexpected("an arming exchange is outstanding"));
        }
        let mut out = Vec::new();
        if self.manual.is_some()
            && let Input::Reply { serial, reply, at } = input
        {
            self.reply(cx, serial, reply, at, &mut out)?;
            self.advance(cx, &mut out)?;
            return Ok(out);
        }
        if matches!(self.stage, Stage::Unstarted) {
            let (now, opened) = match input {
                Input::Started { now, opened } => (now, opened),
                _ => return Err(unexpected("the first input of a run is Started")),
            };
            self.start(cx, now, opened, &mut out)?;
        } else {
            match input {
                Input::Manual(_) | Input::Debug { .. } => {
                    return Err(unexpected("interactive input was not dispatched"));
                }
                Input::Command(input) => self.command_input(cx, *input, &mut out)?,
                Input::Program(input) => self.program_input(input)?,
                Input::Safety(_) => return Err(unexpected("safety input was not dispatched")),
                Input::Started { .. } => return Err(unexpected("the run has started already")),
                Input::Marked {
                    stream,
                    outcome,
                    mark_seq,
                    at,
                } => self.marked(cx, stream, outcome, mark_seq, at, &mut out)?,
                // The one input that answers no effect: the exchange stays outstanding.
                Input::Stream { stream, batch, at } => {
                    self.streamed(cx, stream, batch, at, &mut out)?;
                    if self.control.paused && matches!(self.pending, Pending::Nothing) {
                        self.advance(cx, &mut out)?;
                    }
                    return Ok(out);
                }
                Input::Subscribed {
                    stream,
                    outcome,
                    at,
                } => self.subscribed(cx, stream, outcome, at, &mut out)?,
                Input::Reply { serial, reply, at } => {
                    self.reply(cx, serial, reply, at, &mut out)?
                }
                Input::SafePlanResult {
                    role,
                    revision,
                    outcome,
                } => self.safe_plan_result(cx, role, revision, outcome, &mut out)?,
                // Like a stream message: the exchange stays outstanding.
                Input::SessionEvent {
                    session,
                    state,
                    fault,
                    at,
                } => {
                    self.session_event(cx, session, state, fault, at, &mut out)?;
                    return Ok(out);
                }
                Input::SafeResult {
                    role,
                    outcome,
                    channels,
                    sessions,
                    at,
                } => self.safe_result(cx, role, outcome, (channels, sessions), at, &mut out)?,
                Input::TimeReached { now } => self.time_reached(cx, now)?,
                Input::Person { now, answer } => self.person_answered(cx, now, answer, &mut out)?,
                Input::PortLost {
                    detail,
                    now,
                    outstanding,
                } => {
                    self.port_lost(cx, detail, now, outstanding, &mut out)?;
                    return Ok(out);
                }
            }
        }
        self.advance(cx, &mut out)?;
        Ok(out)
    }

    /// `Started`: the opened roles are the ones the run opens (`roles_to_open`), each once, with
    /// one channel each (sections 4.4, 15 item 6 and 16.9). A plan without a selected test ends
    /// at once.
    fn start(
        &mut self,
        cx: &Context,
        now: Nanos,
        opened: Vec<OpenedRole>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if now < self.now {
            return Err(unexpected(
                "run start precedes the last session observation",
            ));
        }
        cx.script()?;
        let roles = &cx.fitted.open;
        let each_once = roles.iter().all(|role| {
            opened
                .iter()
                .filter(|candidate| candidate.role == *role)
                .count()
                == 1
        });
        let one_channel = opened.iter().all(|role| role.channels.len() == 1);
        if opened.len() != roles.len() || !each_once || !one_channel {
            return Err(unexpected(
                "Started opens every role the run opens exactly once, with one channel",
            ));
        }
        self.now = now;
        if let Some(debug) = &mut self.debug {
            debug.instant = now;
        }
        self.opened = opened;
        // A run suite's stop policy reads the verdict of each test that ends (ADR 0058).
        if cx
            .script()?
            .plan()
            .suite()
            .is_some_and(|suite| !suite.stop_on.is_empty())
        {
            self.suite_fold = Some(hbs_record::TestFold::new(cx.config.target.source()));
        }
        if cx.config.requires_arming() {
            let session = self
                .session
                .as_ref()
                .ok_or_else(|| unexpected("rehearsal Started needs SessionOpened first"))?;
            let declared: Vec<_> = session
                .description
                .devices
                .iter()
                .flat_map(|d| d.roles.iter())
                .collect();
            if self.opened.iter().any(|r| !declared.contains(&r)) {
                return Err(unexpected("Started differs from the opened session"));
            }
            self.opened = session.opened.clone();
            if !self.expire_session(cx, out)
                && let Some(session) = &mut self.session
            {
                session.idle_at = None;
            }
        }
        if cx.script()?.selected().is_empty() {
            self.stage = Stage::Finished;
            out.push(Effect::Finished(RunEnd::Completed));
        } else if cx.config.requires_arming() {
            self.stage = Stage::Walking(Walk::new());
        } else {
            self.stage = Stage::SafePlans {
                order: self.stored_order(cx),
                next: 0,
            };
        }
        Ok(())
    }

    /// The order the safe plans are stored in (section 16.12): the opened roles the profile's
    /// `safe_order` names, in its order, then the other opened roles in open order.
    fn stored_order(&self, cx: &Context) -> Vec<Name> {
        let mut order: Vec<Name> = Vec::new();
        for role in cx.dut.safe_order.iter().flatten() {
            if self.opened.iter().any(|opened| opened.role == *role) && !order.contains(role) {
                order.push(role.clone());
            }
        }
        for opened in &self.opened {
            if !order.contains(&opened.role) {
                order.push(opened.role.clone());
            }
        }
        order
    }

    /// Goes on until an exchange is outstanding or the run is over.
    pub(crate) fn advance(
        &mut self,
        cx: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        loop {
            self.expire_session(cx, out);
            // An end accepted since the last turn has its `run_end` line now, where the walk
            // stands, before the safety sequence or the walk goes on (FX-END).
            self.say_end(cx, out)?;
            if self.safety.is_none()
                && self.emergency.is_none()
                && self
                    .command
                    .as_ref()
                    .is_some_and(|a| self.now >= a.launch.deadline)
            {
                let active = self.command.take().ok_or_else(lost_place)?;
                self.end_command_deadline(cx, active, out)?;
            }
            self.journal.advance(out)?;
            if let Some(detail) = self.emergency.take() {
                let end = self.emergency_end.take();
                self.begin_safety(cx, Some(detail), end, out)?;
            }
            if self.safety.is_some() {
                return self.advance_safety(cx, out);
            }
            if self.authorization.is_some() {
                self.advance_authorization(cx, out)?;
                if self.emergency.is_some() {
                    continue;
                }
                return Ok(());
            }
            if matches!(self.stage, Stage::Walking(_))
                && let Some(session) = &self.session
            {
                if let Some(device) = session
                    .devices
                    .iter()
                    .find(|d| d.attempted && !d.stored && !d.storing)
                {
                    self.emergency = Some(crate::session::reason(
                        "safe_plan_unstored",
                        device.description.name.as_str(),
                    ));
                    self.emergency_end = Some(hbs_record::NotRunReason::SafePlanUnstored);
                    self.control
                        .end(hbs_record::NotRunReason::SafePlanUnstored, self.now);
                    continue;
                }
                if session.devices.iter().any(|d| d.storing) {
                    return Ok(());
                }
            }
            // A person line's wait on a run whose clock is real ends at its `until`, whichever
            // input brought the clock there (FX-ASK1): the walk then ends the line `timeout`.
            if let Pending::Person { until } = self.pending
                && !cx.simulated()
                && self.now >= until
            {
                self.pending = Pending::Nothing;
            }
            let resting = matches!(self.pending, Pending::Nothing);
            if !resting {
                return Ok(());
            }
            if self.manual.is_some() {
                self.manual_advance(cx, out)?;
                if self.authorization.is_some() || self.emergency.is_some() {
                    continue;
                }
                return Ok(());
            }
            if self.command.is_some() {
                self.command_advance(cx, out)?;
                if self.authorization.is_some() || self.emergency.is_some() {
                    continue;
                }
                if self.command.is_some() {
                    return Ok(());
                }
                continue;
            }
            self.control_boundary(cx, out)?;
            if matches!(self.stage, Stage::Unstarted | Stage::Finished) {
                return Ok(());
            }
            if self.refresh_session_plans(cx, out)? {
                if self.emergency.is_some() {
                    continue;
                }
                return Ok(());
            }
            let stage = mem::replace(&mut self.stage, Stage::Finished);
            self.stage = match stage {
                Stage::SafePlans { order, next } => self.store_safe_plan(cx, order, next, out)?,
                Stage::Walking(mut walk) => match walk::step(self, cx, &mut walk, out)? {
                    walk::Stepped::On => Stage::Walking(walk),
                    walk::Stepped::Over => {
                        self.completed_release_ends(cx, out)?;
                        if self.session.is_some() {
                            self.begin_safety(cx, None, None, out)?;
                            Stage::Safing(self.safing(cx))
                        } else {
                            Stage::Safing(self.safing(cx))
                        }
                    }
                },
                Stage::Safing(safing) => self.safe_step(cx, safing, out)?,
                other => other,
            };
            if self.control.paused && matches!(self.pending, Pending::Nothing) {
                return Ok(());
            }
            // The test's program runs its own code: what it asks for next goes on.
            if self.program.as_ref().is_some_and(|active| active.resting)
                && matches!(self.pending, Pending::Nothing)
            {
                return Ok(());
            }
        }
    }

    pub(crate) fn serial(&mut self) -> Result<CallSerial, EngineError> {
        self.calls = self
            .calls
            .checked_add(1)
            .ok_or_else(|| unexpected("the run has no call number left"))?;
        Ok(CallSerial(self.calls))
    }

    /// Numbers a call the guard cleared, gives it to the host and waits for its answer.
    pub(crate) fn emit(
        &mut self,
        cx: &Context,
        cleared: Cleared,
        line: CallLine,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if let CallLine::Manual(intent) = &line {
            record(out, EventBody::Manual(*intent.clone()));
        }
        if self.session.is_some() && line.verb().is_some() {
            return self.authorize(cx, cleared, line, out);
        }
        // The plan that releases what the call turns on, and stops what it starts, is stored
        // before the call is sent.
        let planned = match &line {
            CallLine::Action { role, .. } => Some(role),
            CallLine::Session(line) if line.op == hbs_record::ResourceOp::Start => Some(&line.role),
            _ => None,
        };
        if let Some(role) = planned
            && self.refresh_sim_plan(cx, role, out)?
        {
            self.sim_deferred = Some(crate::sim_safety::Deferred { cleared, line });
            return Ok(());
        }
        let serial = self.serial()?;
        let call = cleared.call(serial);
        self.emit_call(cx, call, line, out);
        Ok(())
    }

    pub(crate) fn emit_call(
        &mut self,
        cx: &Context,
        call: CheckedCall,
        line: CallLine,
        out: &mut Vec<Effect>,
    ) {
        let parts = call.parts();
        if matches!(
            parts.effect,
            EffectClass::Energize | EffectClass::Destructive | EffectClass::Unguarded
        ) {
            self.completed_releases.retain(|role| *role != parts.role);
            self.released_unread.retain(|role| *role != parts.role);
            self.ended.retain(|role| *role != parts.role);
        }
        if parts.effect == EffectClass::Energize && !self.energized.contains(&parts.role) {
            self.energized.push(parts.role.clone());
        }
        let deadline_ms = self
            .session
            .as_ref()
            .and_then(|s| {
                s.device(&parts.role).and_then(|d| {
                    s.description
                        .connections
                        .iter()
                        .find(|c| c.name == d.description.connection)
                })
            })
            .map_or(cx.config.call_deadline_ms, |c| c.request_deadline_ms);
        let deadline_ms = self.teardown_at.map_or(deadline_ms, |at| {
            deadline_ms.min(at.0.saturating_sub(self.now.0).div_ceil(1_000_000).max(1))
        });
        self.pending = Pending::Call {
            serial: parts.serial,
            sent: self.now,
            line,
        };
        out.push(Effect::Call { call, deadline_ms });
    }

    /// The answer's interval on the engine clock: from the send instant, not before now, to
    /// the instant the host learned the result, not before the send instant (section 4.2).
    fn check_span(&self, sent: Nanos, at: TimeSpan) -> Result<(), EngineError> {
        if at.start < sent || at.end < at.start || at.end < self.now {
            return Err(unexpected(
                "the answer cannot precede its request or end before the current engine clock",
            ));
        }
        Ok(())
    }

    // ----- safe plans (sections 5.1 step 2 and 16.12) -----

    fn store_safe_plan(
        &mut self,
        cx: &Context,
        order: Vec<Name>,
        next: usize,
        out: &mut Vec<Effect>,
    ) -> Result<Stage, EngineError> {
        let Some(role) = order.get(next).cloned() else {
            return Ok(Stage::Walking(Walk::new()));
        };
        let opened = self
            .opened
            .iter()
            .find(|opened| opened.role == role)
            .ok_or_else(lost_place)?;
        // A role whose safe state sends nothing gets a plan without entries (OD-64 (a)).
        let entries: Vec<SafePlanLine> = match &cx.role(&role)?.safe {
            SafeFit::Reach { verb, .. } => opened
                .channels
                .iter()
                .map(|channel| SafePlanLine {
                    channel: channel.clone(),
                    target: verb.clone(),
                    delay_ms: 0,
                    grace_ms: 0,
                    session_id: None,
                })
                .collect(),
            SafeFit::Nothing(_) | SafeFit::NoneDeclared => Vec::new(),
        };
        out.push(Effect::StoreSafePlan {
            role: role.clone(),
            revision: SAFE_PLAN_REVISION,
            entries: entries.clone(),
        });
        self.sim_plans.push(crate::sim_safety::StoredPlan {
            role: role.clone(),
            revision: SAFE_PLAN_REVISION,
            entries: entries.clone(),
            stored: false,
        });
        self.pending = Pending::SafePlan {
            role,
            revision: SAFE_PLAN_REVISION,
            entries,
        };
        Ok(Stage::SafePlans { order, next })
    }

    fn safe_plan_result(
        &mut self,
        cx: &Context,
        role: Name,
        revision: u64,
        outcome: ExchangeOutcome,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::SafePlan {
            role: due,
            revision: due_revision,
            entries,
        } = mem::replace(&mut self.pending, Pending::Nothing)
        else {
            return Err(unexpected("no safe plan is being stored"));
        };
        if due != role || due_revision != revision {
            return Err(unexpected(
                "the safe plan result names another role or revision",
            ));
        }
        let done = outcome == ExchangeOutcome::Done;
        let (outcome, detail) = exchange_of(outcome);
        let nothing = if entries.is_empty() {
            nothing_of(cx, &role)
        } else {
            None
        };
        let plan = self
            .sim_plans
            .iter_mut()
            .find(|plan| plan.role == role)
            .ok_or_else(|| unexpected("stored simulator plan disappeared"))?;
        plan.stored = done;
        plan.entries = entries.clone();
        record(
            out,
            EventBody::SafePlan(SafePlanEvent {
                role: role.clone(),
                revision,
                plan: entries,
                outcome,
                detail: detail.clone(),
                nothing,
            }),
        );
        // The run goes on whatever the result (section 15, 9).
        match &mut self.stage {
            Stage::SafePlans { next, .. } => *next += 1,
            Stage::Walking(_) => {
                if done && !self.control.simulator_safety {
                    if let Some(deferred) = self.sim_deferred.take() {
                        let serial = self.serial()?;
                        self.emit_call(cx, deferred.cleared.call(serial), deferred.line, out);
                    }
                } else {
                    let why = detail.clone().unwrap_or_else(|| {
                        crate::session::reason(
                            "interrupted",
                            "release plan acknowledgment followed a safety request",
                        )
                    });
                    self.deferred_lost(cx, why, out);
                    self.control
                        .end(hbs_record::NotRunReason::SafePlanUnstored, self.now);
                    self.emergency = Some(detail.unwrap_or_else(|| {
                        crate::session::reason("safe_plan_unstored", role.as_str())
                    }));
                    self.emergency_end = Some(hbs_record::NotRunReason::SafePlanUnstored);
                }
            }
            _ => return Err(lost_place()),
        }
        Ok(())
    }

    /// `TimeReached`: the time asked for, or an earlier one after a stream message (V5). On a
    /// simulated run the time the simulator reached is the watermark of every subscription
    /// (B16 (c), V3).
    fn time_reached(&mut self, cx: &Context, now: Nanos) -> Result<(), EngineError> {
        // A person line's wait on a run whose engine clock is real (FX-ASK1): the time asked for
        // is its `until`, and the walk ends the wait with `timeout` when it is reached.
        if let Pending::Person { until } = self.pending
            && !cx.simulated()
        {
            if now < self.now || now < until {
                return Err(unexpected(
                    "the time reached is before the end of the person line's wait",
                ));
            }
            self.pending = Pending::Nothing;
            self.now = now;
            return Ok(());
        }
        let Pending::Wait { at, streamed } = mem::replace(&mut self.pending, Pending::Nothing)
        else {
            return Err(unexpected("no wait is outstanding"));
        };
        if now < self.now {
            return Err(unexpected("the time reached is before the engine clock"));
        }
        if now < at && !streamed {
            return Err(unexpected(
                "the time reached is before the time asked for, and no stream message came",
            ));
        }
        self.now = now;
        if cx.simulated() {
            for subscription in self.streams.iter_mut().filter(|sub| sub.done()) {
                subscription.raise(now);
            }
        }
        Ok(())
    }

    /// `Person`: the answer to the person line that asks (FX-ASK1, `hbs_engine.md` 17.8.1). On a
    /// simulated run virtual time does not run while a person answers: the answer comes at the
    /// engine's now. On a run whose clock is real a `timeout` comes at the request's `until` or
    /// later, never before it, and an answer at `until` or later is not taken: the wait ended,
    /// and the line ends `timeout` (FX-ASK1 F1; the clock may have reached `until` by this input
    /// or by a stream message before it).
    fn person_answered(
        &mut self,
        cx: &Context,
        now: Nanos,
        answer: hbs_record::OperatorAnswer,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Person { until } = self.pending else {
            return Err(unexpected("no person line is asking"));
        };
        if now < self.now {
            return Err(unexpected("the answer is before the engine clock"));
        }
        if cx.simulated() && now != self.now {
            return Err(unexpected(
                "virtual time does not run while a person answers: the answer comes at the engine's now",
            ));
        }
        if !cx.simulated() && answer == hbs_record::OperatorAnswer::Timeout && now < until {
            return Err(unexpected(
                "a timeout before the end of the person line's wait",
            ));
        }
        let late = !cx.simulated() && now >= until;
        self.pending = Pending::Nothing;
        self.now = now;
        let stage = mem::replace(&mut self.stage, Stage::Finished);
        self.stage = match stage {
            Stage::Walking(mut walk) => {
                walk::person_answered(self, cx, &mut walk, answer, late, out)?;
                Stage::Walking(walk)
            }
            _ => return Err(lost_place()),
        };
        Ok(())
    }

    // ----- calls -----

    fn reply(
        &mut self,
        cx: &Context,
        serial: CallSerial,
        reply: CallReply,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Call {
            serial: due,
            line,
            sent,
        } = mem::replace(&mut self.pending, Pending::Nothing)
        else {
            return Err(unexpected("no call is outstanding"));
        };
        if due != serial {
            return Err(unexpected("the reply names another call"));
        }
        if at.start < sent || at.end < at.start || at.end < self.now {
            return Err(unexpected(
                "call result interval differs from its pending request",
            ));
        }
        // A session's call is answered as one, and no other call is (`done` without a state says
        // nothing of the session).
        let session = line.session();
        if reply.values().is_some() || matches!(reply, CallReply::Session { .. }) {
            let answers = matches!(reply, CallReply::Session { .. });
            if answers != session.is_some() {
                return Err(unexpected("the reply is not one of the call's kind"));
            }
        }
        self.now = at.end;
        let done = reply.values().is_some();
        self.journal.completed_image(serial, done);
        if let Some((role, verb)) = line.verb()
            && done
        {
            self.ended_holding(cx, role, verb)?;
        }
        if line.verb().is_some()
            && let Some(session) = &mut self.session
        {
            match session.refresh_plans(cx, &self.held, &self.energized, None) {
                Ok(()) => session.store_plans(self.now, out)?,
                Err(detail) => self.emergency = Some(detail),
            }
            session.invalidate_all()?;
            self.identified = false;
        }
        if self.session.is_none()
            && let CallLine::Action { role, .. } = &line
        {
            self.refresh_sim_plan(cx, role, out)?;
        }
        let received = line.received(cx, reply)?;
        line.record_answer(&received.reply, at, cx.clock(), out);
        if let Some((serial, op)) = session {
            self.session_answered(serial, op, &received.reply)?;
        }
        if self.manual.is_some() {
            return self.manual_answer(cx, &received, out);
        }
        if self.command.is_some() {
            return self.command_call_answer(cx, &received, out);
        }
        let stage = mem::replace(&mut self.stage, Stage::Finished);
        self.stage = match stage {
            Stage::Walking(mut walk) => {
                walk::answered(self, cx, &mut walk, &received, at, out)?;
                Stage::Walking(walk)
            }
            Stage::Safing(safing) => self.confirmed(cx, safing, &received, out)?,
            _ => return Err(lost_place()),
        };
        Ok(())
    }

    /// A call of `verb` of `role` ended `done`: when it is the role's safe verb, it ends every
    /// holding of the role (H1).
    fn ended_holding(&mut self, cx: &Context, role: &Name, verb: &Name) -> Result<(), EngineError> {
        let safe =
            matches!(&cx.role(role)?.safe, SafeFit::Reach { verb: safe, .. } if safe == verb);
        let released = self
            .held
            .iter()
            .any(|held| held.ended_by(role, verb, false));
        if !matches!(&cx.role(role)?.safe, SafeFit::Reach { .. })
            && released
            && !self.completed_releases.contains(role)
        {
            self.completed_releases.push(role.clone());
        }
        if matches!(&cx.role(role)?.safe, SafeFit::Reach { verb: position, .. } if position != verb)
            && released
            && !self.released_unread.contains(role)
        {
            self.released_unread.push(role.clone());
        }
        self.held.retain(|held| !held.ended_by(role, verb, safe));
        Ok(())
    }

    // ----- subscriptions -----

    /// Record a terminal stream exchange without advancing the interrupted script.
    pub(crate) fn stream_exchange_end(
        &mut self,
        cx: &Context,
        pending: Pending,
        outcome: ExchangeOutcome,
        mark_seq: Option<u64>,
        at: Option<TimeSpan>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let done = outcome == ExchangeOutcome::Done;
        let (outcome, detail) = exchange_of(outcome);
        match pending {
            Pending::Subscribe { stream, .. } => {
                let index = stream.0.checked_sub(1).ok_or_else(lost_place)? as usize;
                let subscription = self.streams.get_mut(index).ok_or_else(lost_place)?;
                subscription.answer(done, detail.clone());
                record(
                    out,
                    EventBody::Subscribe(SubscribeEvent {
                        stream,
                        role: subscription.role.clone(),
                        reading: subscription.reading.clone(),
                        t: at,
                        clock: at.map(|_| cx.clock()),
                        outcome,
                        detail,
                    }),
                );
            }
            Pending::Mark { stream, step, .. } => {
                if done != mark_seq.is_some() {
                    return Err(unexpected("a completed barrier alone has its mark number"));
                }
                record(
                    out,
                    EventBody::Mark(MarkEvent {
                        stream,
                        step,
                        mark_seq,
                        t: at,
                        clock: at.map(|_| cx.clock()),
                        outcome,
                        detail,
                    }),
                );
            }
            _ => return Err(unexpected("expected a stream exchange")),
        }
        Ok(())
    }

    fn subscribed(
        &mut self,
        cx: &Context,
        stream: StreamRef,
        outcome: ExchangeOutcome,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Subscribe { stream: due, sent } = &self.pending else {
            return Err(unexpected("no subscription is outstanding"));
        };
        if *due != stream {
            return Err(unexpected("the subscription answer names another stream"));
        }
        self.check_span(*sent, at)?;
        self.pending = Pending::Nothing;
        self.now = at.end;
        let index = (stream.0 as usize).checked_sub(1).ok_or_else(lost_place)?;
        let subscription = self.streams.get_mut(index).ok_or_else(lost_place)?;
        let done = matches!(outcome, ExchangeOutcome::Done);
        let (line_outcome, detail) = exchange_of(outcome);
        subscription.answer(done, detail.clone());
        record(
            out,
            EventBody::Subscribe(SubscribeEvent {
                stream,
                role: subscription.role.clone(),
                reading: subscription.reading.clone(),
                t: Some(at),
                clock: Some(cx.clock()),
                outcome: line_outcome,
                detail,
            }),
        );
        let stage = mem::replace(&mut self.stage, Stage::Finished);
        self.stage = match stage {
            Stage::Walking(mut walk) => {
                walk::subscribed(self, cx, &mut walk, at, out)?;
                Stage::Walking(walk)
            }
            _ => return Err(lost_place()),
        };
        Ok(())
    }

    /// `Marked`: the answer to the barrier outstanding (B11, B14). Its `mark` line holds the
    /// engine's own interval of the exchange, not the time the adapter reported; a barrier
    /// answered `done` is a watermark at its end (B16 (b)).
    fn marked(
        &mut self,
        cx: &Context,
        stream: StreamRef,
        outcome: ExchangeOutcome,
        mark_seq: Option<u64>,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Mark {
            stream: due,
            step,
            sent,
        } = &self.pending
        else {
            return Err(unexpected("no barrier is outstanding"));
        };
        if *due != stream {
            return Err(unexpected("the barrier answer names another stream"));
        }
        let done = matches!(outcome, ExchangeOutcome::Done);
        if done != mark_seq.is_some() {
            return Err(unexpected(
                "a barrier answered done carries its mark number, and only then",
            ));
        }
        self.check_span(*sent, at)?;
        let step = step.clone();
        self.pending = Pending::Nothing;
        self.now = at.end;
        let index = (stream.0 as usize).checked_sub(1).ok_or_else(lost_place)?;
        let subscription = self.streams.get_mut(index).ok_or_else(lost_place)?;
        if done {
            subscription.raise(at.end);
        }
        let base = subscription.watermark;
        let (line_outcome, detail) = exchange_of(outcome);
        record(
            out,
            EventBody::Mark(MarkEvent {
                stream,
                step,
                mark_seq,
                t: Some(at),
                clock: Some(cx.clock()),
                outcome: line_outcome,
                detail,
            }),
        );
        let armed = mark_seq.map(|mark_seq| (mark_seq, at.end, base));
        match &mut self.stage {
            Stage::Walking(walk) => walk::marked(cx, walk, index, armed),
            _ => Err(lost_place()),
        }
    }

    /// `Stream`: one message of a subscription that answered `done`, at the instant it carries
    /// (section 16.3). Its `event` line is written as it came; its `seq` is held against the
    /// last one (B12) and a watermark on the run clock is counted on a simulated run (B16 (a));
    /// a watermark on another clock, and one the host did not hand on as such, are recorded and
    /// not used. The exchange outstanding stays outstanding. A message that comes while no
    /// exchange is outstanding (a call waiting for its energize journal or its safe plans, a code
    /// command at work) is taken the same way: a bench sends its messages at any time, and the
    /// message is written and judged by the rules of its lines, not an error of the run (FX-END,
    /// the FX-BENCH fix round's judgment).
    fn streamed(
        &mut self,
        cx: &Context,
        stream: StreamRef,
        batch: StreamBatch,
        at: Nanos,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let index = (stream.0 as usize).checked_sub(1);
        let live = index
            .and_then(|index| self.streams.get(index))
            .is_some_and(Subscription::done);
        let (Some(index), true) = (index, live) else {
            return Err(unexpected(
                "a message names a stream the run did not subscribe, or whose subscription did not end done",
            ));
        };
        if at < self.now {
            return Err(unexpected(
                "a message carries an instant before the engine clock",
            ));
        }
        self.now = at;
        if let Pending::Wait { streamed, .. } = &mut self.pending {
            *streamed = true;
        }
        let clock = cx.clock();
        let line = EventBody::Stream(StreamEvent {
            unknown_fields: batch.unknown_fields.clone(),

            stream,
            seq: batch.seq,
            at,
            clock,
            items: batch.items.iter().map(item_line).collect(),
            through: batch.through.clone(),
        });
        record(out, line.clone());
        let trusted_clock = cx.simulated()
            || self.session.as_ref().is_some_and(|session| {
                session
                    .device(&self.streams[index].role)
                    .is_some_and(|device| {
                        session.description.connections.iter().any(|connection| {
                            connection.name == device.description.connection
                                && connection.common_counter
                        })
                    })
            });
        let subscription = self.streams.get_mut(index).ok_or_else(lost_place)?;
        let gap = Some(batch.seq) != subscription.last_seq.checked_add(1);
        subscription.last_seq = batch.seq;
        if trusted_clock
            && let Some(LineThrough::Understood { ns, clock: on }) = &batch.through
            && *on == clock
        {
            subscription.raise(*ns);
        }
        let stage = mem::replace(&mut self.stage, Stage::Finished);
        match stage {
            Stage::Walking(mut walk) => {
                let result =
                    walk::streamed(self, cx, &mut walk, index, &batch, at, gap, &line, out);
                self.stage = Stage::Walking(walk);
                result
            }
            // Outside the walk no line observes: the message is recorded, no evidence (T4).
            other => {
                self.stage = other;
                Ok(())
            }
        }
    }

    // ----- end safing (sections 5.7 and 16.12) -----

    /// The end safing: the opened roles the profile's `safe_order` names, in its order, then
    /// the roles an `energize` call was made for, in the reverse order of their first one, then
    /// the other opened roles in open order (design 7: the reverse of the order they were
    /// powered). A role whose safe state sends nothing is not safed: nothing is sent to it and
    /// it has no end state (OD-64 (a)).
    pub(crate) fn safing(&self, cx: &Context) -> Safing {
        let mut order: Vec<Name> = Vec::new();
        for role in cx.dut.safe_order.iter().flatten() {
            if self.opened.iter().any(|opened| opened.role == *role) && !order.contains(role) {
                order.push(role.clone());
            }
        }
        for role in self.energized.iter().rev() {
            if !order.contains(role) {
                order.push(role.clone());
            }
        }
        for opened in &self.opened {
            if !order.contains(&opened.role) {
                order.push(opened.role.clone());
            }
        }
        order.retain(|role| {
            cx.role(role)
                .is_ok_and(|planned| matches!(planned.safe, SafeFit::Reach { .. }))
                || self
                    .sim_plans
                    .iter()
                    .any(|plan| plan.role == *role && !plan.entries.is_empty())
        });
        Safing {
            order,
            index: 0,
            step: SafeStep::Start,
        }
    }

    fn safe_step(
        &mut self,
        cx: &Context,
        mut safing: Safing,
        out: &mut Vec<Effect>,
    ) -> Result<Stage, EngineError> {
        let Some(role) = safing.order.get(safing.index).cloned() else {
            out.push(Effect::Finished(if self.control.stops == 0 {
                RunEnd::Completed
            } else {
                RunEnd::Interrupted
            }));
            return Ok(Stage::Finished);
        };
        match mem::replace(&mut safing.step, SafeStep::Start) {
            SafeStep::Start => {
                out.push(Effect::Safe { role: role.clone() });
                self.pending = Pending::Safe {
                    role,
                    sent: self.now,
                };
            }
            SafeStep::Safed { done, channels } => {
                // The confirm read follows whatever the safe request answered.
                let SafeFit::Reach { confirm, .. } = &cx.role(&role)?.safe else {
                    let opened = self
                        .opened
                        .iter()
                        .find(|opened| opened.role == role)
                        .ok_or_else(lost_place)?;
                    // A plan of sessions only moves no channel.
                    let acts = self.sim_plans.iter().any(|plan| {
                        plan.role == role
                            && plan.entries.iter().any(|entry| entry.session_id.is_none())
                    });
                    for channel in opened.channels.iter().filter(|_| acts) {
                        end_state(
                            out,
                            &role,
                            channel,
                            judge::unconfirmed(done, commanded(&channels, channel)),
                        );
                    }
                    self.ended.push(role);
                    safing.index += 1;
                    return Ok(Stage::Safing(safing));
                };
                let hbs_plan::ObservedSource::Reading(reading) = &confirm.source else {
                    return Err(mismatch(&role));
                };
                let ask = cx.ask(&self.opened, self.session.as_ref(), &role)?;
                let line = CallLine::Read {
                    step: None,
                    role: role.clone(),
                    reading: reading.reading.clone(),
                    cause: ReadCause::SafeConfirm,
                    args: Vec::new(),
                    handle: None,
                };
                match crate::guard::read(&ask, &reading.reading, &[], CallCause::SafeConfirm, None)
                {
                    Ok(cleared) => {
                        self.emit(cx, cleared, line, out)?;
                        safing.step = SafeStep::Confirming { done, channels };
                    }
                    // A confirm read the guard refuses cannot be used: the end state is told
                    // by the table's row of a read that cannot be used.
                    Err(crate::guard::Refusal::Refused(error)) => {
                        record(out, line.refused(error, cx.clock()));
                        self.end_states(cx, &role, None, done, &channels, out)?;
                        safing.index += 1;
                    }
                    Err(crate::guard::Refusal::Undeclared) => return Err(mismatch(&role)),
                }
            }
            SafeStep::Confirming { .. } => return Err(lost_place()),
        }
        Ok(Stage::Safing(safing))
    }

    fn safe_result(
        &mut self,
        cx: &Context,
        role: Name,
        outcome: ExchangeOutcome,
        (channels, sessions): (Vec<SafeChannelResult>, Vec<SafeSessionLine>),
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Safe { role: due, sent } = mem::replace(&mut self.pending, Pending::Nothing)
        else {
            return Err(unexpected("no safe request is outstanding"));
        };
        if due != role {
            return Err(unexpected("the safe result names another role"));
        }
        self.check_span(sent, at)?;
        self.now = at.end;
        let done = matches!(outcome, ExchangeOutcome::Done);
        let (outcome, detail) = exchange_of(outcome);
        let lines = channels
            .iter()
            .map(|channel| SafeChannelLine {
                reason: None,

                channel: channel.channel.clone(),
                commanded: channel.commanded,
            })
            .collect();
        let sessions = self.safed_sessions(&role, sessions);
        record(
            out,
            EventBody::Safe(SafeEvent {
                role,
                t: Some(at),
                clock: Some(cx.clock()),
                outcome,
                channels: lines,
                detail,
                sessions,
            }),
        );
        let Stage::Safing(safing) = &mut self.stage else {
            return Err(lost_place());
        };
        safing.step = SafeStep::Safed { done, channels };
        Ok(())
    }

    /// The answer to the confirm read: the end state of every channel of the role.
    fn confirmed(
        &mut self,
        cx: &Context,
        mut safing: Safing,
        received: &Received,
        out: &mut Vec<Effect>,
    ) -> Result<Stage, EngineError> {
        let SafeStep::Confirming { done, channels } =
            mem::replace(&mut safing.step, SafeStep::Start)
        else {
            return Err(lost_place());
        };
        let role = safing
            .order
            .get(safing.index)
            .cloned()
            .ok_or_else(lost_place)?;
        self.end_states(cx, &role, Some(received), done, &channels, out)?;
        safing.index += 1;
        Ok(Stage::Safing(safing))
    }

    /// The end state lines of every channel of `role`, from its confirm read (`None`: a read
    /// that cannot be used).
    pub(crate) fn end_states(
        &mut self,
        cx: &Context,
        role: &Name,
        received: Option<&Received>,
        done: bool,
        channels: &[SafeChannelResult],
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let SafeFit::Reach {
            confirm,
            verb: position,
            ..
        } = &cx.role(role)?.safe
        else {
            return Err(lost_place());
        };
        let hbs_plan::ObservedSource::Reading(reading) = &confirm.source else {
            return Err(mismatch(role));
        };
        // A holding the end safing releases with a verb other than the safe position (a
        // `released_by` energize such as a debugger's `power_on`): the confirm read reads the
        // position only, so that part is told by the safe answer alone (section 17.14).
        let releasing = self.released_unread.contains(role)
            || self.held.iter().any(|held| {
                held.safe_entry()
                    .is_some_and(|(held_role, release)| held_role == role && release != position)
            })
            // The verb that stops the sessions of a device, the same.
            || self.sim_plans.iter().any(|plan| {
                plan.role == *role
                    && plan.entries.iter().any(|entry| entry.session_id.is_some())
                    && plan
                        .entries
                        .iter()
                        .any(|entry| entry.session_id.is_none() && entry.target != *position)
            });
        let declared = cx
            .kind(role)?
            .reading(&reading.reading)
            .ok_or_else(|| mismatch(role))?;
        let not_known: Vec<Name> = declared
            .fields
            .iter()
            .filter(|field| field.name == reading.field)
            .flat_map(|field| field.not_known.iter().cloned())
            .collect();
        let (test, _) =
            crate::value::resolve_test(&confirm.test, &self.slots).map_err(|_| mismatch(role))?;
        let against = Against {
            field: &reading.field,
            not_known: &not_known,
            test: &test,
            weak_operand: None,
        };
        let opened = self
            .opened
            .iter()
            .find(|opened| opened.role == *role)
            .ok_or_else(lost_place)?;
        for channel in &opened.channels {
            let commanded = commanded(channels, channel);
            let state = match received {
                Some(read) => judge::end_state(against, declared.origin, read, done, commanded),
                None => judge::unconfirmed(done, commanded),
            };
            let state = if releasing {
                judge::weaker(state, judge::unconfirmed(done, commanded))
            } else {
                state
            };
            end_state(out, role, channel, state);
        }
        self.ended.push(role.clone());
        Ok(())
    }

    // ----- the port is lost (section 5.8) -----

    pub(crate) fn port_lost(
        &mut self,
        cx: &Context,
        detail: Detail,
        now: Nanos,
        outstanding: Outstanding,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        if now < self.now {
            return Err(unexpected("the port was lost before the engine clock"));
        }
        let pending = mem::replace(&mut self.pending, Pending::Nothing);
        let written = match outstanding {
            Outstanding::Written(UnknownCause::ReplyLost) => Some(Some(UnknownCause::ReplyLost)),
            Outstanding::Written(UnknownCause::Deadline) => Some(Some(UnknownCause::Deadline)),
            Outstanding::NotWritten => Some(None),
            Outstanding::None => None,
            Outstanding::Written(_) => {
                return Err(unexpected(
                    "a written request is lost with its reply or with its deadline",
                ));
            }
        };
        let accepted = match (&pending, written) {
            (Pending::Nothing, None) if self.debug.is_some() && self.control.paused => true,
            (Pending::Nothing, _) => false,
            (Pending::Wait { .. } | Pending::Person { .. }, _) => true,
            (_, written) => written.is_some(),
        };
        if !accepted {
            return Err(unexpected(
                "PortLost answers the outstanding exchange; without a request only a wait is lost",
            ));
        }
        self.now = now;
        let clock = cx.clock();
        // 1. The line of the outstanding exchange.
        let lost = |sent: Nanos| match written {
            Some(Some(cause)) => (
                Some(TimeSpan {
                    start: sent,
                    end: now,
                }),
                LineOutcome::Unknown,
                Detail {
                    kind: cause.as_str().to_owned(),
                    text: None,
                },
            ),
            _ => (None, LineOutcome::NotSent, detail.clone()),
        };
        let mut confirming = None;
        let mut ended = None;
        match &pending {
            Pending::Call { sent, line, .. } => {
                if let (
                    CallLine::Read {
                        cause: ReadCause::SafeConfirm,
                        role,
                        ..
                    },
                    Stage::Safing(Safing {
                        step: SafeStep::Confirming { done, channels },
                        ..
                    }),
                ) = (line, &self.stage)
                {
                    confirming = Some((role.clone(), *done, channels.clone()));
                }
                let (t, outcome, lost_detail) = lost(*sent);
                ended = line.session().map(|of| (of, t.is_some()));
                record(out, line.clone().lost(now, t, clock, outcome, lost_detail));
            }
            Pending::SafePlan {
                role,
                revision,
                entries,
            } => {
                let (_, outcome, lost_detail) = lost(self.now);
                record(
                    out,
                    EventBody::SafePlan(SafePlanEvent {
                        role: role.clone(),
                        revision: *revision,
                        plan: entries.clone(),
                        outcome,
                        detail: Some(lost_detail),
                        nothing: nothing_of(cx, role),
                    }),
                );
            }
            Pending::Safe { role, sent } => {
                let (t, outcome, lost_detail) = lost(*sent);
                let sessions = self.safed_sessions(role, Vec::new());
                record(
                    out,
                    EventBody::Safe(SafeEvent {
                        role: role.clone(),
                        t,
                        clock: t.map(|_| clock),
                        outcome,
                        channels: Vec::new(),
                        detail: Some(lost_detail),
                        sessions,
                    }),
                );
            }
            Pending::Subscribe { stream, sent } => {
                let (t, outcome, lost_detail) = lost(*sent);
                let index = (stream.0 as usize).saturating_sub(1);
                if let Some(subscription) = self.streams.get(index) {
                    record(
                        out,
                        EventBody::Subscribe(SubscribeEvent {
                            stream: *stream,
                            role: subscription.role.clone(),
                            reading: subscription.reading.clone(),
                            t,
                            clock: t.map(|_| clock),
                            outcome,
                            detail: Some(lost_detail),
                        }),
                    );
                }
            }
            Pending::Mark { stream, sent, step } => {
                let (t, outcome, lost_detail) = lost(*sent);
                record(
                    out,
                    EventBody::Mark(MarkEvent {
                        stream: *stream,
                        step: step.clone(),
                        mark_seq: None,
                        t,
                        clock: t.map(|_| clock),
                        outcome,
                        detail: Some(lost_detail),
                    }),
                );
            }
            // Whether the time was reached is not known: no wait line. A person line that was
            // asking has no answer: no person line (FX-ASK1).
            Pending::Wait { .. } | Pending::Person { .. } | Pending::Nothing => {}
        }
        if let Some(((serial, op), sent)) = ended {
            self.session_lost(serial, op, sent)?;
        }
        // A start whose safe plan was being stored was not sent.
        if self
            .sim_deferred
            .as_ref()
            .is_some_and(|deferred| deferred.line.session().is_some())
        {
            self.deferred_lost(cx, detail.clone(), out);
        }
        // 2. The fault.
        record(
            out,
            EventBody::Fault(FaultEvent {
                kind: FaultKind::PortLost,
                detail: Some(detail.clone()),
                at: Some(now),
                clock: Some(clock),
            }),
        );
        self.sessions_lost(cx, out);
        // 3. The scopes under way, innermost first: the flow word says the rest did not run.
        // Then the selected tests the walk did not enter, unrun (FX-ENG4).
        let flow = match &self.stage {
            Stage::Walking(walk) if walk::in_cleanup(walk) => hbs_record::Flow::StoppedOnError,
            _ => hbs_record::Flow::PortLost,
        };
        self.control
            .end(hbs_record::NotRunReason::PortLost, self.now);
        self.cut_walk(cx, flow, now, out)?;
        // 4. The end states not written yet, in open order. A confirm read that was lost is a
        // read that cannot be used; every other channel is unknown. A role whose safe state
        // sends nothing has no end state.
        for opened in &self.opened {
            if self.ended.contains(&opened.role) {
                continue;
            }
            if !matches!(cx.role(&opened.role)?.safe, SafeFit::Reach { .. }) {
                continue;
            }
            for channel in &opened.channels {
                let state = match &confirming {
                    Some((role, done, channels)) if *role == opened.role => {
                        judge::unconfirmed(*done, commanded(channels, channel))
                    }
                    _ => EndState::Unknown,
                };
                end_state(out, &opened.role, channel, state);
            }
        }
        // 5. The end.
        out.push(Effect::Finished(RunEnd::PortLost));
        self.stage = Stage::Finished;
        Ok(())
    }
}

/// Why the safe plan of `role` holds nothing, for its `safe_plan` line (OD-64 (a)): the
/// position that sends nothing, or a type without a safe state.
fn nothing_of(cx: &Context, role: &Name) -> Option<SafeNothing> {
    match cx.role(role).map(|planned| &planned.safe) {
        Ok(SafeFit::Nothing(position)) => Some(SafeNothing::Position(position.clone())),
        Ok(SafeFit::NoneDeclared) => Some(SafeNothing::NoneDeclared),
        _ => None,
    }
}

/// What the adapter said about `channel`: `None` when its answer did not say. A channel it named
/// several times (several actions of the plan) is as its worst answer (SR4, `hbs_cli.md`).
fn commanded(channels: &[SafeChannelResult], channel: &str) -> Option<bool> {
    channels
        .iter()
        .filter(|said| said.channel == channel)
        .map(|said| said.commanded)
        .min_by_key(|said| match said {
            Some(false) => 0,
            None => 1,
            Some(true) => 2,
        })
        .flatten()
}

fn end_state(out: &mut Vec<Effect>, role: &Name, channel: &str, state: EndState) {
    record(
        out,
        EventBody::EndState(EndStateEvent {
            reason: None,

            role: role.clone(),
            channel: channel.to_owned(),
            state,
        }),
    );
}

/// Takes into `fold` the record lines of `out` after its first `fed` effects, in order (a run
/// suite's stop policy, ADR 0058): the lines of the answer being made that the fold did not take
/// yet. `Err` says what went wrong, never read past: `out` is shorter than the effects the fold
/// took from it already (an answer that shrank is not read as one without new lines), or the
/// fold refused a line (the record would not fold there).
pub(crate) fn fold_answer(
    fold: &mut hbs_record::TestFold,
    fed: usize,
    out: &[Effect],
) -> Result<(), String> {
    let lines = out.get(fed..).ok_or_else(|| {
        format!(
            "the answer holds {} effects, fewer than the {fed} the suite's fold took from it",
            out.len()
        )
    })?;
    for effect in lines {
        if let Effect::Record(body) = effect {
            fold.take(body).map_err(|error| {
                format!("a line of a test does not fold for the suite's stop policy: {error:?}")
            })?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod suite_fold_tests {
    //! The suite's fold of the answers (F6 of the SUITE-N1 review, judgment J143): an answer that
    //! shrank and a line the fold refuses are faults, said and not read past, and a fault while
    //! the walk goes on ends the run as an error with its safety sequence (an emergency without
    //! an end of its own). Mutations caught: `out.get(fed..)` read as empty when it is shorter, a
    //! refused line skipped, the fold kept after a fault, the fault not made the run's
    //! emergency, an emergency named for an end (it would not be `run_error`), and a fault after
    //! an end that came first made a second end.
    use super::*;
    use hbs_record::{Enter, Leave, TestFold};
    use hbs_schema::{ClockName, ScopeSeg, StepRef};

    fn step(test: u32) -> StepRef {
        let input = format!("sha256:{}", "c".repeat(64));
        StepRef {
            input: hbs_schema::Digest::new(&input).unwrap_or_else(|| panic!("{input}")),
            line: test + 2,
            path: vec![ScopeSeg::File, ScopeSeg::Test(test)],
        }
    }

    fn enter(test: u32) -> Effect {
        Effect::Record(EventBody::Enter(Enter {
            step: step(test),
            scope: hbs_record::ScopeKind::Test,
            title: Some(format!("Test {test}")),
            iter: None,
            at: Nanos(0),
            clock: ClockName::Virtual,
        }))
    }

    fn leave(test: u32) -> Effect {
        Effect::Record(EventBody::Leave(Leave {
            step: step(test),
            scope: hbs_record::ScopeKind::Test,
            flow: hbs_record::Flow::FileSetupFailed,
            at: Nanos(0),
            clock: ClockName::Virtual,
            reason: None,
        }))
    }

    fn fold() -> TestFold {
        TestFold::new(hbs_schema::Source::Simulated)
    }

    #[test]
    fn an_answer_that_shrank_or_a_refused_line_is_a_fault() {
        let mut taken = fold();
        assert_eq!(fold_answer(&mut taken, 0, &[enter(1), leave(1)]), Ok(()));
        assert_eq!(taken.left(), Some(Verdict::Error));
        let shrank = fold_answer(&mut fold(), 3, &[enter(1), leave(1)]);
        assert!(shrank.is_err_and(|fault| fault.contains("fewer than the 3")));
        // The test's `leave` names another test: the record would not fold there.
        let refused = fold_answer(&mut fold(), 0, &[enter(1), leave(2), enter(3)]);
        assert!(refused.is_err_and(|fault| fault.contains("does not fold")));
        // Only the lines after the ones taken are taken: the same `enter` again would not fold.
        let mut again = fold();
        assert_eq!(fold_answer(&mut again, 0, &[enter(1)]), Ok(()));
        assert_eq!(fold_answer(&mut again, 1, &[enter(1), leave(1)]), Ok(()));
        assert_eq!(again.left(), Some(Verdict::Error));
    }

    #[test]
    fn a_fault_while_the_walk_goes_on_ends_the_run_as_an_error() {
        let walking = || {
            let mut run = Run::new(0);
            run.stage = Stage::Walking(Walk::new());
            run.suite_fold = Some(fold());
            run
        };
        let mut run = walking();
        run.suite_answered(&[enter(1), leave(2)]);
        assert!(run.suite_fold.is_none(), "the fold is dropped");
        let emergency = run.emergency.as_ref().map(|detail| detail.kind.as_str());
        assert_eq!(emergency, Some("suite_unfolded"));
        assert_eq!(run.emergency_end, None, "the run's end is run_error");

        // The walk's own read of a test that ended without its `leave` folded.
        let mut run = walking();
        assert_eq!(run.suite_verdict(&[enter(1)]), None);
        assert!(run.suite_fold.is_none() && run.emergency.is_some());

        // After an end that came first the policy decides nothing: no second end.
        let mut run = walking();
        run.control.end(hbs_record::NotRunReason::Stopped, Nanos(0));
        run.suite_answered(&[enter(1), leave(2)]);
        assert!(run.suite_fold.is_none() && run.emergency.is_none());

        // An answer that shrank is a fault too.
        let mut run = walking();
        run.suite_fed = 2;
        run.suite_answered(&[enter(1)]);
        assert!(run.emergency.is_some());
    }
}
