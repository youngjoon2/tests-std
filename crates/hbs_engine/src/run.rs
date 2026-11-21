//! The run behind [`Engine::handle`](crate::Engine::handle): where the run stands, which
//! exchange is outstanding, and the record lines of each step (description document, sections
//! 4 and 5).
//!
//! The run walks the program: the safe plan of every opened role, the tests in file order
//! (`enter`, the setup, the body and the teardown nodes, `leave`), the end safing, the end. It
//! goes on until it has to ask the host for something (a call, a safe plan to store, a safe
//! request, a time to reach) or the run is over; the answer comes with the next input.

use std::mem;
use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_catalog::{DeviceType, Registry};
use hbs_record::{
    ActionEvent, ActionOutcome, EndState, EndStateEvent, Enter, EventBody, FaultEvent, FaultKind,
    Flow, Leave, LineOutcome, LineValue, Mode, ReadCause, ReadEvent, ReadValue, RefusalError,
    SafeChannelLine, SafeEvent, SafePlanEvent, SafePlanLine, ScopeKind, WaitEvent,
};
use hbs_schema::{
    ClockName, Detail, EffectClass, LimitNote, Name, Nanos, NotEvaluatedReason, StepRef, TimeSpan,
    Value, Verdict,
};

use crate::call::{CallCause, CallSerial};
use crate::engine::EngineError;
use crate::fit::{Invoke, Node, NodeKind, Program, Role, Test, Window as PlannedWindow};
use crate::guard::{self, Admitted, Awaiting, CheckedCall, Next, Refusal};
use crate::judge::{self, Judgement, Line, WindowSpan};
use crate::port::{
    CallReply, Effect, ExchangeOutcome, Input, OpenedRole, Outstanding, RunEnd, SafeChannelResult,
    UnknownCause,
};
use crate::target::RunConfig;

/// The revision of the one safe plan a stage-1 run stores per role.
const SAFE_PLAN_REVISION: u64 = 1;

/// What a run is given and never changes.
#[derive(Debug)]
pub(crate) struct Context {
    pub(crate) program: Program,
    pub(crate) registry: Arc<Registry>,
    pub(crate) dut: Arc<DutProfile>,
    pub(crate) config: RunConfig,
}

impl Context {
    fn clock(&self) -> ClockName {
        self.config.target.clock()
    }

    fn role(&self, role: &Name) -> Result<&Role, EngineError> {
        self.program
            .roles
            .iter()
            .find(|planned| planned.role == *role)
            .ok_or_else(|| mismatch(role))
    }

    /// The type of a role of the plan, read from the registry.
    fn kind(&self, role: &Name) -> Result<&DeviceType, EngineError> {
        let planned = self.role(role)?;
        self.registry
            .types()
            .iter()
            .find(|kind| kind.id == planned.type_id)
            .ok_or_else(|| mismatch(role))
    }
}

/// A plan that does not fit the declarations at `role`. `Engine::new` refuses such a plan, so
/// a run meets this only if the declarations had changed, which they cannot.
fn mismatch(role: &Name) -> EngineError {
    EngineError::ContextMismatch { role: role.clone() }
}

fn unexpected(detail: &str) -> EngineError {
    EngineError::UnexpectedInput {
        detail: detail.to_owned(),
    }
}

/// The run lost its place: an input reached a step that does not wait for it. Every input is
/// matched against the outstanding exchange first, so this does not occur.
fn lost_place() -> EngineError {
    unexpected("the run has no step that waits for this input")
}

/// Where a run stands. Cloned for every input, so that an input the run does not take leaves
/// it as it was.
#[derive(Clone, Debug)]
pub(crate) struct Run {
    /// The engine clock: the last time an input gave.
    now: Nanos,
    /// The number of calls made so far; the last serial.
    calls: u64,
    opened: Vec<OpenedRole>,
    /// The roles an `energize` call was made for, in the order of their first one.
    energized: Vec<Name>,
    /// The roles whose channels have their end state lines.
    ended: Vec<Name>,
    stage: Stage,
    pending: Pending,
}

#[derive(Clone, Debug)]
enum Stage {
    Unstarted,
    /// Storing the safe plan of the opened role `next` (open order).
    SafePlans {
        next: usize,
    },
    Testing(Testing),
    Safing(Safing),
    Finished,
}

/// The exchange the host is to answer.
#[derive(Clone, Debug)]
enum Pending {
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
    },
}

/// The record line a call gets when its result is known.
#[derive(Clone, Debug)]
enum CallLine {
    Action {
        step: StepRef,
        role: Name,
        verb: Name,
        args: Vec<(Name, Value)>,
        below_min: Vec<LimitNote>,
    },
    Read {
        step: Option<StepRef>,
        role: Name,
        reading: Name,
        cause: ReadCause,
    },
}

/// One test under way.
#[derive(Clone, Debug)]
struct Testing {
    test: usize,
    section: Section,
    /// The node of the section.
    node: usize,
    work: Work,
    /// What stopped the setup or the body. The first stop is the one recorded.
    stop: Option<Stop>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Enter,
    Setup,
    Body,
    Teardown,
    Leave,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Failure,
    Error,
}

/// What the current node is doing.
#[derive(Clone, Debug)]
enum Work {
    /// Not begun.
    Start,
    /// The guard admitted the verb call so far; the next precondition read or the call is due.
    Admitted(Admitted),
    /// A precondition read is outstanding.
    Preconditioning(Awaiting),
    /// The verb call is outstanding.
    Acting,
    /// The window of the action is open.
    Window(Window),
    /// The read of a check node is outstanding.
    Checking,
    /// The wait of a wait node is outstanding.
    Waiting { start: Nanos, duration: Nanos },
}

/// An open window (section 5.3).
#[derive(Clone, Debug)]
struct Window {
    span: WindowSpan,
    /// One per judging line, in line order.
    lines: Vec<Line>,
    /// The sample instant being visited.
    instant: Nanos,
    /// The lines still to read at that instant, in line order.
    queue: Vec<usize>,
    /// The line whose sample read is outstanding.
    reading: Option<usize>,
    /// A stop that waits for the reads of the current instant.
    stopping: Option<Stop>,
}

/// The end safing (section 5.7).
#[derive(Clone, Debug)]
struct Safing {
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

impl Section {
    fn after(self) -> Section {
        match self {
            Section::Enter => Section::Setup,
            Section::Setup => Section::Body,
            Section::Body => Section::Teardown,
            Section::Teardown | Section::Leave => Section::Leave,
        }
    }
}

impl Testing {
    fn new(test: usize) -> Testing {
        Testing {
            test,
            section: Section::Enter,
            node: 0,
            work: Work::Start,
            stop: None,
        }
    }

    fn next_node(&mut self) {
        self.node += 1;
        self.work = Work::Start;
    }
}

fn nodes(test: &Test, section: Section) -> &[Node] {
    match section {
        Section::Setup => &test.setup,
        Section::Body => &test.body,
        Section::Teardown => &test.teardown,
        Section::Enter | Section::Leave => &[],
    }
}

/// The node the test stands at.
fn current<'c>(cx: &'c Context, testing: &Testing) -> Result<(&'c Test, &'c Node), EngineError> {
    let test = cx.program.tests.get(testing.test).ok_or_else(lost_place)?;
    let node = nodes(test, testing.section)
        .get(testing.node)
        .ok_or_else(lost_place)?;
    Ok((test, node))
}

fn invoke_of(node: &Node) -> Result<&Invoke, EngineError> {
    match &node.kind {
        NodeKind::Invoke(invoke) => Ok(invoke),
        _ => Err(lost_place()),
    }
}

/// The judging lines of a node, with the mode of their verdict lines: the lines of an action's
/// window, or the line of a check.
fn judging_lines(node: &Node) -> Vec<(StepRef, Mode)> {
    match &node.kind {
        NodeKind::Invoke(invoke) => window_lines(invoke.window.as_ref()),
        NodeKind::Check(_) => vec![(node.step.clone(), Mode::Expect)],
        NodeKind::Wait(_) => Vec::new(),
    }
}

fn window_lines(window: Option<&PlannedWindow>) -> Vec<(StepRef, Mode)> {
    window
        .iter()
        .flat_map(|window| &window.observers)
        .map(|observer| (observer.step.clone(), judge::mode(observer.mode)))
        .collect()
}

fn record(out: &mut Vec<Effect>, body: EventBody) {
    out.push(Effect::Record(body));
}

/// The line result and detail of a call's answer (section 7: the variant as it is, the detail
/// as the host gave it).
fn outcome_of(reply: &CallReply) -> (LineOutcome, Option<Detail>) {
    match reply {
        CallReply::Done { .. } => (LineOutcome::Done, None),
        CallReply::DeviceRejected { detail } => (LineOutcome::DeviceRejected, Some(detail.clone())),
        CallReply::Failed { detail } => (LineOutcome::Failed, Some(detail.clone())),
        CallReply::AdapterRejected { detail } => {
            (LineOutcome::AdapterRejected, Some(detail.clone()))
        }
        CallReply::NotSent { detail } => (LineOutcome::NotSent, Some(detail.clone())),
        CallReply::Unknown { detail, .. } => (LineOutcome::Unknown, Some(detail.clone())),
    }
}

fn exchange_of(outcome: ExchangeOutcome) -> (LineOutcome, Option<Detail>) {
    match outcome {
        ExchangeOutcome::Done => (LineOutcome::Done, None),
        ExchangeOutcome::AdapterRejected { detail } => (LineOutcome::AdapterRejected, Some(detail)),
        ExchangeOutcome::NotSent { detail } => (LineOutcome::NotSent, Some(detail)),
        ExchangeOutcome::Unknown { detail, .. } => (LineOutcome::Unknown, Some(detail)),
    }
}

/// The arguments of a call as an `action` line holds them: every value is one the engine holds
/// (`hbs_record.md` 4.5).
fn line_args(args: Vec<(Name, Value)>) -> Vec<(Name, LineValue)> {
    args.into_iter()
        .map(|(name, value)| (name, value.into()))
        .collect()
}

impl CallLine {
    /// The line of a call whose answer came.
    fn answered(self, reply: &CallReply, at: TimeSpan, clock: ClockName) -> EventBody {
        let (outcome, detail) = outcome_of(reply);
        let values = match reply {
            CallReply::Done { values } => values
                .iter()
                .map(|value| ReadValue {
                    field: value.name.clone(),
                    value: value.value.clone().into(),
                    origin: value.origin,
                    t: value.t,
                    clock: value.clock,
                })
                .collect(),
            _ => Vec::new(),
        };
        self.line(Some(at), clock, outcome, values, detail)
    }

    /// The line of a call whose answer will not come: the port was lost.
    fn lost(
        self,
        t: Option<TimeSpan>,
        clock: ClockName,
        outcome: LineOutcome,
        detail: Detail,
    ) -> EventBody {
        self.line(t, clock, outcome, Vec::new(), Some(detail))
    }

    fn line(
        self,
        t: Option<TimeSpan>,
        clock: ClockName,
        outcome: LineOutcome,
        values: Vec<ReadValue>,
        detail: Option<Detail>,
    ) -> EventBody {
        let clock = t.map(|_| clock);
        match self {
            CallLine::Action {
                step,
                role,
                verb,
                args,
                below_min,
            } => EventBody::Action(ActionEvent {
                step,
                role,
                verb,
                args: line_args(args),
                t,
                clock,
                outcome: ActionOutcome::Issued(outcome),
                below_min: below_min.into_iter().map(Into::into).collect(),
                detail,
                engine_release: false,
            }),
            CallLine::Read {
                step,
                role,
                reading,
                cause,
            } => EventBody::Read(ReadEvent {
                step,
                role,
                reading,
                cause,
                t,
                clock,
                outcome: ActionOutcome::Issued(outcome),
                values,
                detail,
                args: Vec::new(),
            }),
        }
    }
}

impl Window {
    fn open(at: TimeSpan, window: &PlannedWindow) -> Window {
        let span = WindowSpan {
            start: at.start,
            end: Nanos(at.end.0.saturating_add(window.length.0)),
        };
        let lines = window
            .observers
            .iter()
            .map(|observer| Line::new(observer.mode, observer.observation.poll_period, at.end))
            .collect();
        Window {
            span,
            lines,
            instant: at.end,
            queue: Vec::new(),
            reading: None,
            stopping: None,
        }
    }

    /// The earliest sample instant of a line not judged yet.
    fn next_instant(&self) -> Option<Nanos> {
        self.lines.iter().filter_map(Line::next).min()
    }

    /// The lines not judged yet, in line order.
    fn open_lines(&self, window: &PlannedWindow) -> Vec<(StepRef, Mode)> {
        window
            .observers
            .iter()
            .zip(&self.lines)
            .filter(|(_, line)| !line.decided())
            .map(|(observer, _)| (observer.step.clone(), judge::mode(observer.mode)))
            .collect()
    }
}

impl Run {
    pub(crate) fn new() -> Run {
        Run {
            now: Nanos(0),
            calls: 0,
            opened: Vec::new(),
            energized: Vec::new(),
            ended: Vec::new(),
            stage: Stage::Unstarted,
            pending: Pending::Nothing,
        }
    }

    pub(crate) fn is_finished(&self) -> bool {
        matches!(self.stage, Stage::Finished)
    }

    /// One input: the effects that follow, or why the input is not taken. On an error the
    /// caller drops this run and keeps the one it cloned it from.
    pub(crate) fn handle(
        &mut self,
        cx: &Context,
        input: Input,
    ) -> Result<Vec<Effect>, EngineError> {
        if self.is_finished() {
            return Err(EngineError::AlreadyFinished);
        }
        let mut out = Vec::new();
        if matches!(self.stage, Stage::Unstarted) {
            let (now, opened) = match input {
                Input::Started { now, opened } => (now, opened),
                Input::Subscribed { .. } | Input::Marked { .. } | Input::Stream { .. } => {
                    return Err(EngineError::NotInThisStage);
                }
                _ => return Err(unexpected("the first input of a run is Started")),
            };
            self.start(cx, now, opened, &mut out)?;
        } else {
            match input {
                Input::Started { .. } => return Err(unexpected("the run has started already")),
                // The inputs of bundle B (contract 29d): this stage's engine runs no stream.
                Input::Subscribed { .. } | Input::Marked { .. } | Input::Stream { .. } => {
                    return Err(EngineError::NotInThisStage);
                }
                Input::Reply { serial, reply, at } => {
                    self.reply(cx, serial, reply, at, &mut out)?
                }
                Input::SafePlanResult {
                    role,
                    revision,
                    outcome,
                } => self.safe_plan_result(role, revision, outcome, &mut out)?,
                Input::SafeResult {
                    role,
                    outcome,
                    channels,
                    at,
                } => self.safe_result(cx, role, outcome, channels, at, &mut out)?,
                Input::TimeReached { now } => self.time_reached(cx, now, &mut out)?,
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

    /// `Started`: the opened roles are the plan's, each once, with one channel each (sections
    /// 4.4 and 15, 6). A role whose endpoint reported ratings or groups is not in this stage:
    /// this engine's guard has no rating and no group check (section 16.2). A plan without
    /// tests ends at once.
    fn start(
        &mut self,
        cx: &Context,
        now: Nanos,
        opened: Vec<OpenedRole>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let roles = &cx.program.roles;
        let each_once = roles.iter().all(|role| {
            opened
                .iter()
                .filter(|candidate| candidate.role == role.role)
                .count()
                == 1
        });
        let one_channel = opened.iter().all(|role| role.channels.len() == 1);
        if opened.len() != roles.len() || !each_once || !one_channel {
            return Err(unexpected(
                "Started opens every role of the plan exactly once, with one channel",
            ));
        }
        let reported = opened
            .iter()
            .any(|role| !role.ratings.is_empty() || !role.groups.is_empty());
        if reported {
            return Err(EngineError::NotInThisStage);
        }
        self.now = now;
        self.opened = opened;
        if cx.program.tests.is_empty() {
            self.stage = Stage::Finished;
            out.push(Effect::Finished(RunEnd::Completed));
        } else {
            self.stage = Stage::SafePlans { next: 0 };
        }
        Ok(())
    }

    /// Goes on until an exchange is outstanding or the run is over.
    fn advance(&mut self, cx: &Context, out: &mut Vec<Effect>) -> Result<(), EngineError> {
        loop {
            let resting = matches!(self.pending, Pending::Nothing);
            if !resting || matches!(self.stage, Stage::Unstarted | Stage::Finished) {
                return Ok(());
            }
            let stage = mem::replace(&mut self.stage, Stage::Finished);
            self.stage = match stage {
                Stage::SafePlans { next } => self.store_safe_plan(cx, next, out)?,
                Stage::Testing(testing) => self.test_step(cx, testing, out)?,
                Stage::Safing(safing) => self.safe_step(cx, safing, out)?,
                other => other,
            };
        }
    }

    fn serial(&mut self) -> Result<CallSerial, EngineError> {
        self.calls = self
            .calls
            .checked_add(1)
            .ok_or_else(|| unexpected("the run has no call number left"))?;
        Ok(CallSerial(self.calls))
    }

    /// Gives a checked call to the host and waits for its answer.
    fn emit_call(
        &mut self,
        cx: &Context,
        call: CheckedCall,
        line: CallLine,
        out: &mut Vec<Effect>,
    ) {
        let parts = call.parts();
        if parts.effect == EffectClass::Energize && !self.energized.contains(&parts.role) {
            self.energized.push(parts.role.clone());
        }
        self.pending = Pending::Call {
            serial: parts.serial,
            sent: self.now,
            line,
        };
        out.push(Effect::Call {
            call,
            deadline_ms: cx.config.call_deadline_ms,
        });
    }

    /// A read of a level reading of `role`, through the guard.
    fn read(
        &mut self,
        cx: &Context,
        role: &Name,
        reading: &Name,
        cause: CallCause,
        step: Option<StepRef>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let kind = cx.kind(role)?;
        let serial = self.serial()?;
        let call = guard::read(kind, role, reading, cause, step.clone(), serial)
            .ok_or_else(|| mismatch(role))?;
        let line = CallLine::Read {
            step,
            role: role.clone(),
            reading: reading.clone(),
            cause: match cause {
                CallCause::Line => ReadCause::Line,
                CallCause::Window => ReadCause::Window,
                CallCause::Precondition => ReadCause::Precondition,
                CallCause::SafeConfirm => ReadCause::SafeConfirm,
            },
        };
        self.emit_call(cx, call, line, out);
        Ok(())
    }

    /// The answer's interval on the engine clock: from the send instant, not before now, to
    /// the instant the host learned the result, not before the send instant (section 4.2).
    fn check_span(&self, at: TimeSpan) -> Result<(), EngineError> {
        if at.start < self.now || at.end < at.start {
            return Err(unexpected(
                "the interval of an answer starts at or after the engine clock and does not end before it starts",
            ));
        }
        Ok(())
    }

    // ----- safe plans (section 5.1, step 2) -----

    fn store_safe_plan(
        &mut self,
        cx: &Context,
        next: usize,
        out: &mut Vec<Effect>,
    ) -> Result<Stage, EngineError> {
        let Some(opened) = self.opened.get(next) else {
            return Ok(Stage::Testing(Testing::new(0)));
        };
        let target = cx.role(&opened.role)?.safe.verb.clone();
        let entries: Vec<SafePlanLine> = opened
            .channels
            .iter()
            .map(|channel| SafePlanLine {
                channel: channel.clone(),
                target: target.clone(),
                delay_ms: 0,
                grace_ms: 0,
            })
            .collect();
        out.push(Effect::StoreSafePlan {
            role: opened.role.clone(),
            revision: SAFE_PLAN_REVISION,
            entries: entries.clone(),
        });
        self.pending = Pending::SafePlan {
            role: opened.role.clone(),
            revision: SAFE_PLAN_REVISION,
            entries,
        };
        Ok(Stage::SafePlans { next })
    }

    fn safe_plan_result(
        &mut self,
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
        let (outcome, detail) = exchange_of(outcome);
        record(
            out,
            EventBody::SafePlan(SafePlanEvent {
                role,
                revision,
                plan: entries,
                outcome,
                detail,
                // The stage-1 engine runs no role whose safe state sends nothing (`fit.rs`).
                nothing: None,
            }),
        );
        // The run goes on whatever the result (section 15, 9).
        match &mut self.stage {
            Stage::SafePlans { next } => *next += 1,
            _ => return Err(lost_place()),
        }
        Ok(())
    }

    // ----- tests (section 5.2) -----

    fn test_step(
        &mut self,
        cx: &Context,
        mut testing: Testing,
        out: &mut Vec<Effect>,
    ) -> Result<Stage, EngineError> {
        let Some(test) = cx.program.tests.get(testing.test) else {
            return Ok(Stage::Safing(self.safing()));
        };
        match testing.section {
            Section::Enter => {
                record(
                    out,
                    EventBody::Enter(Enter {
                        step: test.step.clone(),
                        scope: ScopeKind::Test,
                        title: Some(test.title.clone()),
                        at: self.now,
                        clock: cx.clock(),
                        iter: None,
                    }),
                );
                testing.section = Section::Setup;
            }
            Section::Leave => {
                let flow = match testing.stop {
                    None => Flow::RanToEnd,
                    Some(Stop::Failure) => Flow::StoppedOnFail,
                    Some(Stop::Error) => Flow::StoppedOnError,
                };
                record(
                    out,
                    EventBody::Leave(Leave {
                        step: test.step.clone(),
                        scope: ScopeKind::Test,
                        flow,
                        at: self.now,
                        clock: cx.clock(),
                        reason: None,
                    }),
                );
                let next = testing.test + 1;
                return Ok(if next < cx.program.tests.len() {
                    Stage::Testing(Testing::new(next))
                } else {
                    Stage::Safing(self.safing())
                });
            }
            section => match nodes(test, section).get(testing.node) {
                None => {
                    testing.section = section.after();
                    testing.node = 0;
                    testing.work = Work::Start;
                }
                Some(node) => self.node_step(cx, &mut testing, node, out)?,
            },
        }
        Ok(Stage::Testing(testing))
    }

    /// The current node, with nothing outstanding.
    fn node_step(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        node: &Node,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        match mem::replace(&mut testing.work, Work::Start) {
            Work::Start => self.begin(cx, testing, node, out),
            Work::Admitted(admitted) => self.next_call(cx, testing, node, admitted, out),
            Work::Window(window) => self.window_step(cx, testing, node, window, out),
            Work::Preconditioning(_) | Work::Acting | Work::Checking | Work::Waiting { .. } => {
                Err(lost_place())
            }
        }
    }

    fn begin(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        node: &Node,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        match &node.kind {
            NodeKind::Wait(duration) => {
                // Times beyond `u64` ns cannot be asked for: the engine clock ends there.
                let at = Nanos(self.now.0.saturating_add(duration.0));
                if at > self.now {
                    out.push(Effect::WaitUntil { at });
                    self.pending = Pending::Wait { at };
                    testing.work = Work::Waiting {
                        start: self.now,
                        duration: *duration,
                    };
                } else {
                    self.waited(cx, node, self.now, *duration, out);
                    testing.next_node();
                }
            }
            NodeKind::Check(observation) => {
                let step = Some(node.step.clone());
                self.read(
                    cx,
                    &observation.role,
                    &observation.reading,
                    CallCause::Line,
                    step,
                    out,
                )?;
                testing.work = Work::Checking;
            }
            NodeKind::Invoke(invoke) => {
                let kind = cx.kind(&invoke.role)?;
                let verb = kind
                    .verb(&invoke.verb)
                    .ok_or_else(|| mismatch(&invoke.role))?;
                let target = cx.config.target;
                let admitted = guard::admit(
                    target,
                    kind,
                    &cx.dut,
                    &invoke.role,
                    verb,
                    &invoke.args,
                    &node.step,
                );
                match admitted {
                    Ok(admitted) => testing.work = Work::Admitted(admitted),
                    Err(Refusal::Refused(error)) => {
                        self.refused(cx, testing, node, invoke, error, out)?;
                    }
                    Err(Refusal::Undeclared) => return Err(mismatch(&invoke.role)),
                }
            }
        }
        Ok(())
    }

    /// The `wait` line of a wait node that started at `start` and reached `now`.
    fn waited(
        &self,
        cx: &Context,
        node: &Node,
        start: Nanos,
        duration: Nanos,
        out: &mut Vec<Effect>,
    ) {
        let due = start.0.saturating_add(duration.0);
        record(
            out,
            EventBody::Wait(WaitEvent {
                step: node.step.clone(),
                t: TimeSpan {
                    start,
                    end: self.now,
                },
                clock: cx.clock(),
                late: Some(self.now.0.saturating_sub(due)),
                until_met: false,
            }),
        );
    }

    /// The next call of an admitted verb call: a precondition read or the call itself.
    fn next_call(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        node: &Node,
        admitted: Admitted,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let invoke = invoke_of(node)?;
        let kind = cx.kind(&invoke.role)?;
        let serial = self.serial()?;
        match admitted.next(kind, serial) {
            Some(Next::Read(call, awaiting)) => {
                let line = CallLine::Read {
                    step: Some(node.step.clone()),
                    role: invoke.role.clone(),
                    reading: awaiting.reading().clone(),
                    cause: ReadCause::Precondition,
                };
                self.emit_call(cx, call, line, out);
                testing.work = Work::Preconditioning(awaiting);
            }
            Some(Next::Send(call, below_min)) => {
                let line = CallLine::Action {
                    step: node.step.clone(),
                    role: invoke.role.clone(),
                    verb: invoke.verb.clone(),
                    args: invoke.args.clone(),
                    below_min,
                };
                self.emit_call(cx, call, line, out);
                testing.work = Work::Acting;
            }
            None => return Err(mismatch(&invoke.role)),
        }
        Ok(())
    }

    /// The line of an action the guard refused (section 5.6), then what follows an action that
    /// did not end `done`.
    fn refused(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        node: &Node,
        invoke: &Invoke,
        error: RefusalError,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        record(
            out,
            EventBody::Action(ActionEvent {
                step: node.step.clone(),
                role: invoke.role.clone(),
                verb: invoke.verb.clone(),
                args: line_args(invoke.args.clone()),
                t: None,
                clock: None,
                outcome: ActionOutcome::Refused(error),
                below_min: Vec::new(),
                detail: None,
                engine_release: false,
            }),
        );
        self.not_done(cx, testing, node, out)
    }

    /// An action that did not end `done` (refusals included), so its window does not open. In
    /// the setup and the body it stops them; in the teardown its window's lines are not
    /// evaluated and the next node runs (section 5.5).
    fn not_done(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        node: &Node,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let lines = judging_lines(node);
        if testing.section == Section::Teardown {
            not_evaluated(out, lines, NotEvaluatedReason::EarlierError);
            testing.next_node();
            Ok(())
        } else {
            self.stop_in(cx, testing, Stop::Error, lines, out)
        }
    }

    // ----- windows (section 5.3) -----

    fn window_step(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        node: &Node,
        mut window: Window,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let invoke = invoke_of(node)?;
        let planned = invoke.window.as_ref().ok_or_else(lost_place)?;
        if !window.queue.is_empty() {
            let line = window.queue.remove(0);
            let observer = planned.observers.get(line).ok_or_else(lost_place)?;
            let observation = &observer.observation;
            let step = Some(observer.step.clone());
            self.read(
                cx,
                &observation.role,
                &observation.reading,
                CallCause::Window,
                step,
                out,
            )?;
            window.reading = Some(line);
            testing.work = Work::Window(window);
            return Ok(());
        }
        if let Some(why) = window.stopping {
            let lines = window.open_lines(planned);
            return self.stop_in(cx, testing, why, lines, out);
        }
        match window.next_instant() {
            None => testing.next_node(),
            Some(instant) => {
                window.instant = instant;
                if instant > self.now {
                    out.push(Effect::WaitUntil { at: instant });
                    self.pending = Pending::Wait { at: instant };
                } else {
                    // Every instant is visited, late when the clock is past it.
                    window.queue = window
                        .lines
                        .iter()
                        .enumerate()
                        .filter(|(_, line)| line.next() == Some(instant))
                        .map(|(index, _)| index)
                        .collect();
                }
                testing.work = Work::Window(window);
            }
        }
        Ok(())
    }

    fn stop_in(
        &mut self,
        cx: &Context,
        testing: &mut Testing,
        why: Stop,
        current: Vec<(StepRef, Mode)>,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let test = cx.program.tests.get(testing.test).ok_or_else(lost_place)?;
        stop_test(test, testing, why, current, out);
        Ok(())
    }

    // ----- answers -----

    fn reply(
        &mut self,
        cx: &Context,
        serial: CallSerial,
        reply: CallReply,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Call {
            serial: due, line, ..
        } = mem::replace(&mut self.pending, Pending::Nothing)
        else {
            return Err(unexpected("no call is outstanding"));
        };
        if due != serial {
            return Err(unexpected("the reply names another call"));
        }
        self.check_span(at)?;
        self.now = at.end;
        record(out, line.answered(&reply, at, cx.clock()));
        let stage = mem::replace(&mut self.stage, Stage::Finished);
        self.stage = match stage {
            Stage::Testing(testing) => self.answered(cx, testing, &reply, at, out)?,
            Stage::Safing(safing) => self.confirmed(cx, safing, &reply, out)?,
            _ => return Err(lost_place()),
        };
        Ok(())
    }

    /// The answer to a call of the current node.
    fn answered(
        &mut self,
        cx: &Context,
        mut testing: Testing,
        reply: &CallReply,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<Stage, EngineError> {
        let (test, node) = current(cx, &testing)?;
        match mem::replace(&mut testing.work, Work::Start) {
            Work::Preconditioning(awaiting) => {
                let invoke = invoke_of(node)?;
                let kind = cx.kind(&invoke.role)?;
                match awaiting.judge(kind, &cx.dut, reply) {
                    Ok(admitted) => testing.work = Work::Admitted(admitted),
                    Err(Refusal::Refused(error)) => {
                        self.refused(cx, &mut testing, node, invoke, error, out)?;
                    }
                    Err(Refusal::Undeclared) => return Err(mismatch(&invoke.role)),
                }
            }
            Work::Acting => {
                let invoke = invoke_of(node)?;
                match (reply, &invoke.window) {
                    (CallReply::Done { .. }, Some(window)) => {
                        testing.work = Work::Window(Window::open(at, window));
                    }
                    (CallReply::Done { .. }, None) => testing.next_node(),
                    _ => self.not_done(cx, &mut testing, node, out)?,
                }
            }
            Work::Window(mut window) => {
                let invoke = invoke_of(node)?;
                let planned = invoke.window.as_ref().ok_or_else(lost_place)?;
                let index = window.reading.take().ok_or_else(lost_place)?;
                let observer = planned.observers.get(index).ok_or_else(lost_place)?;
                let span = window.span;
                let instant = window.instant;
                let line = window.lines.get_mut(index).ok_or_else(lost_place)?;
                if let Some(judged) = line.sample(span, instant, &observer.observation, reply, at) {
                    let verdict = judged.verdict;
                    let mode = judge::mode(observer.mode);
                    record(
                        out,
                        EventBody::Verdict(judged.into_event(
                            observer.step.clone(),
                            mode,
                            cx.clock(),
                        )),
                    );
                    match (testing.section, verdict) {
                        (Section::Body, Verdict::Fail) => {
                            window.stopping.get_or_insert(Stop::Failure);
                        }
                        (Section::Setup, Verdict::Fail | Verdict::Inconclusive(_)) => {
                            window.stopping.get_or_insert(Stop::Error);
                        }
                        (Section::Body | Section::Setup, Verdict::Error) => {
                            // An error stops at once; what stopped first is recorded.
                            let why = window.stopping.unwrap_or(Stop::Error);
                            let lines = window.open_lines(planned);
                            stop_test(test, &mut testing, why, lines, out);
                            return Ok(Stage::Testing(testing));
                        }
                        _ => {}
                    }
                }
                testing.work = Work::Window(window);
            }
            Work::Checking => {
                let NodeKind::Check(observation) = &node.kind else {
                    return Err(lost_place());
                };
                let judged = judge::check(observation, reply, at);
                let verdict = judged.verdict;
                record(
                    out,
                    EventBody::Verdict(judged.into_event(
                        node.step.clone(),
                        Mode::Expect,
                        cx.clock(),
                    )),
                );
                let stop = match (testing.section, verdict) {
                    (Section::Body, Verdict::Fail) => Some(Stop::Failure),
                    (Section::Body, Verdict::Error) => Some(Stop::Error),
                    (Section::Setup, Verdict::Pass) => None,
                    (Section::Setup, _) => Some(Stop::Error),
                    _ => None,
                };
                match stop {
                    Some(why) => stop_test(test, &mut testing, why, Vec::new(), out),
                    None => testing.next_node(),
                }
            }
            Work::Start | Work::Admitted(_) | Work::Waiting { .. } => return Err(lost_place()),
        }
        Ok(Stage::Testing(testing))
    }

    fn time_reached(
        &mut self,
        cx: &Context,
        now: Nanos,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Wait { at } = mem::replace(&mut self.pending, Pending::Nothing) else {
            return Err(unexpected("no wait is outstanding"));
        };
        if now < at {
            return Err(unexpected("the time reached is before the time asked for"));
        }
        self.now = now;
        let Stage::Testing(testing) = &mut self.stage else {
            return Err(lost_place());
        };
        match mem::replace(&mut testing.work, Work::Start) {
            Work::Waiting { start, duration } => {
                let (_, node) = current(cx, testing)?;
                let line = EventBody::Wait(WaitEvent {
                    step: node.step.clone(),
                    t: TimeSpan { start, end: now },
                    clock: cx.clock(),
                    late: Some(now.0.saturating_sub(start.0.saturating_add(duration.0))),
                    until_met: false,
                });
                record(out, line);
                testing.next_node();
            }
            // The window goes on from the instant it waited for.
            Work::Window(window) => testing.work = Work::Window(window),
            _ => return Err(lost_place()),
        }
        Ok(())
    }

    // ----- end safing (section 5.7) -----

    /// The end safing: the roles an `energize` call was made for, in the reverse order of their
    /// first one, then the other opened roles in open order (design 7: the reverse of the order
    /// they were powered).
    fn safing(&self) -> Safing {
        let mut order: Vec<Name> = self.energized.iter().rev().cloned().collect();
        for opened in &self.opened {
            if !order.contains(&opened.role) {
                order.push(opened.role.clone());
            }
        }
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
            out.push(Effect::Finished(RunEnd::Completed));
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
                let reading = cx.role(&role)?.safe.confirm.reading.clone();
                self.read(cx, &role, &reading, CallCause::SafeConfirm, None, out)?;
                safing.step = SafeStep::Confirming { done, channels };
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
        channels: Vec<SafeChannelResult>,
        at: TimeSpan,
        out: &mut Vec<Effect>,
    ) -> Result<(), EngineError> {
        let Pending::Safe { role: due, .. } = mem::replace(&mut self.pending, Pending::Nothing)
        else {
            return Err(unexpected("no safe request is outstanding"));
        };
        if due != role {
            return Err(unexpected("the safe result names another role"));
        }
        self.check_span(at)?;
        self.now = at.end;
        let done = matches!(outcome, ExchangeOutcome::Done);
        let (outcome, detail) = exchange_of(outcome);
        let lines = channels
            .iter()
            .map(|channel| SafeChannelLine {
                channel: channel.channel.clone(),
                commanded: channel.commanded,
            })
            .collect();
        record(
            out,
            EventBody::Safe(SafeEvent {
                role,
                t: Some(at),
                clock: Some(cx.clock()),
                outcome,
                channels: lines,
                detail,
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
        reply: &CallReply,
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
        let confirm = &cx.role(&role)?.safe.confirm;
        let declared = cx
            .kind(&role)?
            .reading(&confirm.reading)
            .ok_or_else(|| mismatch(&role))?
            .origin;
        let opened = self
            .opened
            .iter()
            .find(|opened| opened.role == role)
            .ok_or_else(lost_place)?;
        for channel in &opened.channels {
            let commanded = commanded(&channels, channel);
            let state = judge::end_state(confirm, declared, reply, done, commanded);
            end_state(out, &role, channel, state);
        }
        self.ended.push(role);
        safing.index += 1;
        Ok(Stage::Safing(safing))
    }

    // ----- the port is lost (section 5.8) -----

    fn port_lost(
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
            (Pending::Nothing, _) => false,
            (Pending::Wait { .. }, _) => true,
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
                record(out, line.clone().lost(t, clock, outcome, lost_detail));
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
                        nothing: None,
                    }),
                );
            }
            Pending::Safe { role, sent } => {
                let (t, outcome, lost_detail) = lost(*sent);
                record(
                    out,
                    EventBody::Safe(SafeEvent {
                        role: role.clone(),
                        t,
                        clock: t.map(|_| clock),
                        outcome,
                        channels: Vec::new(),
                        detail: Some(lost_detail),
                    }),
                );
            }
            // Whether the time was reached is not known: no wait line.
            Pending::Wait { .. } | Pending::Nothing => {}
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
        // 3. The test under way: the flow word says the rest did not run.
        if let Stage::Testing(testing) = &self.stage {
            let entered = matches!(
                testing.section,
                Section::Setup | Section::Body | Section::Teardown
            );
            if let (true, Some(test)) = (entered, cx.program.tests.get(testing.test)) {
                record(
                    out,
                    EventBody::Leave(Leave {
                        step: test.step.clone(),
                        scope: ScopeKind::Test,
                        flow: Flow::PortLost,
                        at: now,
                        clock,
                        reason: None,
                    }),
                );
            }
        }
        // 4. The end states not written yet, in open order. A confirm read that was lost is a
        // read that cannot be used; every other channel is unknown.
        for opened in &self.opened {
            if self.ended.contains(&opened.role) {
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

/// What the adapter said about `channel`: `None` when its answer did not say.
fn commanded(channels: &[SafeChannelResult], channel: &str) -> Option<bool> {
    channels
        .iter()
        .find(|said| said.channel == channel)
        .and_then(|said| said.commanded)
}

fn end_state(out: &mut Vec<Effect>, role: &Name, channel: &str, state: EndState) {
    record(
        out,
        EventBody::EndState(EndStateEvent {
            role: role.clone(),
            channel: channel.to_owned(),
            state,
        }),
    );
}

fn not_evaluated(out: &mut Vec<Effect>, lines: Vec<(StepRef, Mode)>, reason: NotEvaluatedReason) {
    for (step, mode) in lines {
        let judged = Judgement::not_evaluated(reason);
        // A line that does not run holds no time, so the clock is never written.
        record(
            out,
            EventBody::Verdict(judged.into_event(step, mode, ClockName::Engine)),
        );
    }
}

/// Stops the setup or the body of `test` at the current node (section 5.5).
/// The judging lines that do not run get their not-evaluated lines in line order: `current`
/// (the ones of the current node), then those of the nodes after it, and after a setup every
/// line of the body. The teardown comes next.
fn stop_test(
    test: &Test,
    testing: &mut Testing,
    why: Stop,
    current: Vec<(StepRef, Mode)>,
    out: &mut Vec<Effect>,
) {
    let setup = testing.section == Section::Setup;
    let reason = match (testing.section, why) {
        (Section::Body, Stop::Failure) => NotEvaluatedReason::EarlierFailure,
        _ => NotEvaluatedReason::EarlierError,
    };
    let mut lines = current;
    let after = nodes(test, testing.section)
        .get(testing.node + 1..)
        .unwrap_or(&[]);
    lines.extend(after.iter().flat_map(judging_lines));
    if setup {
        lines.extend(test.body.iter().flat_map(judging_lines));
    }
    not_evaluated(out, lines, reason);
    // A setup that stops is a failed setup: the test errs, whatever stopped it.
    testing.stop = Some(if setup { Stop::Error } else { why });
    testing.section = Section::Teardown;
    testing.node = 0;
    testing.work = Work::Start;
}
