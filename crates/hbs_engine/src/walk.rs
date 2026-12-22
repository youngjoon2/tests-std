//! The walk of the plan's file scopes: the file `setup`, the selected tests, the file
//! `teardown` and the releases, and inside each part a stack of frames over the plan's nodes
//! (description document, sections 5.2 to 5.6 and 16.6 to 16.11). A run suite's plan (ADR 0058,
//! `hbs_engine.md` 「실행 묶음」) has a scope around every file scope: its `setup` before the
//! first file, its `teardown` and releases after the last, and its stop policy after each test
//! that ran.
//!
//! A frame is one list of nodes: the nodes of a part, of a `step`, of a `call`, of one round of
//! a loop. The top frame's current node does its work one exchange at a time. Polled lines
//! (the lines of the open windows of the current node, a `wait until`, the test's `watch`
//! lines) are sampled at their instants in time order and, at one instant, in line order
//! (W2): before the part does anything else, every sample that is due is read. A line that
//! stops its part stops it at once (an error, a `watch` violation, a line outside a window),
//! or after the reads of the instant it was judged at (a fail of a window line in the body, a
//! fail or inconclusive of a window line in a setup, section 5.5).
//!
//! The lines that observe an event reading ([`EventLine`]) are armed before their window opens
//! (E1, T1): the streams they need are subscribed where no subscription exists yet, then one
//! barrier per stream, in line order. Stream messages come between an exchange and its answer
//! ([`streamed`]); what an item decides is written at once when the window is open, and a stop
//! it makes waits for the answer of the exchange outstanding (the run moves on only with that
//! answer, section 16.3).

use hbs_catalog::ReadingClass;
use hbs_plan::session::HandleField;
use hbs_plan::{
    MAX_REPEAT, ObserveMode, ObservedReading, ObservedSource, PlanNode, PlanNodeKind, PlanStep,
    PlanTest, PlanTestExpr, PlanValue, PlanWindow, SlotId, WindowEntry,
};
use hbs_record::version5::{ComputedInput, SuiteStopEvent};
use hbs_record::version7::SessionPart;
use hbs_record::{
    Enter, EventBody, FaultEvent, FaultKind, Flow, IterInfo, Leave, LetEvent, LetSource,
    LineOutcome, Mode, NotRunReason, OperatorAnswer, ReadCause, RefusalError, ResourceEvent,
    ResourceOp, ResourceOutcome, ScopeKind, StreamRef, SubscribeEvent, VerdictNote, WaitEvent,
};
use hbs_schema::{
    ClockName, Detail, Name, Nanos, NotEvaluatedReason, Origin, ScopeSeg, SkipReason, StepRef,
    TimeSpan, Value, Verdict,
};
use hbs_script::OnFail;

use crate::call::CallCause;
use crate::engine::EngineError;
use crate::fit::SafeFit;
use crate::guard::{self, Admitted, Awaiting, Identity, IdentityRead, Next, Refusal};
use crate::judge::{self, Against, Cadence, Ground, Judgement, Kind, Line, Sampled, Span, Valued};
use crate::live::{self, SessionLine};
use crate::port::{CallReply, Effect, ItemIn, StreamBatch};
use crate::resources::{Received, SessionSerial};
use crate::run::{CallLine, Context, Pending, Run, lost_place, mismatch, record, unexpected};
use crate::stream::{Derive, EventKind, EventLine, Outcome, Subscribed, Subscription};
use crate::value::{self, Computed, Filled, Slot, Test, Unfilled};

mod slots;
use slots::{Chain, SlotLine, SlotPhase, SlotRun};

// ----- what the run holds -----

/// Who holds a holding or a handle: the test, or the file scope (S5, H1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    Test(usize),
    File(usize),
    /// The scope of a run suite (ADR 0058): what its `setup` takes is held across the files
    /// until the suite's end.
    Suite,
    /// Kept in the session safe plan across authored scope exits.
    Manual,
}

/// One thing a scope holds (H1): a state pair on a role, or a started handle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    owner: Owner,
    what: Holding,
    /// The line that took it: the action or the `start`, its rounds written in. `None` for a
    /// manual call's holding (FX-LIVE: the inspection of a halt names it).
    step: Option<StepRef>,
    /// The role and stream (or session) a handle's `start` started (FX-LIVE).
    stream: Option<(Name, Name)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Holding {
    Pair {
        role: Name,
        pair: Name,
        release: Name,
    },
    ReleasedBy {
        role: Name,
        verb: Name,
    },
    Handle(SlotId),
    /// A session a `start` took (ADR 0061).
    Session(SessionSerial),
}

impl Held {
    /// The session `serial` of `of` (its role and declared session), taken at `step`.
    pub(crate) fn session(
        owner: Owner,
        serial: SessionSerial,
        step: StepRef,
        of: (Name, Name),
    ) -> Held {
        Held {
            owner,
            what: Holding::Session(serial),
            step: Some(step),
            stream: Some(of),
        }
    }

    pub(crate) fn holds_session(&self, serial: SessionSerial) -> bool {
        self.what == Holding::Session(serial)
    }

    /// Whether this is a holding of a state pair of `role`.
    pub(crate) fn ended_by(&self, role: &Name, verb: &Name, safe: bool) -> bool {
        match &self.what {
            Holding::Pair { role: held, .. } => safe && held == role,
            Holding::ReleasedBy {
                role: held,
                verb: release,
            } => held == role && release == verb,
            Holding::Handle(_) | Holding::Session(_) => false,
        }
    }

    pub(crate) fn safe_entry(&self) -> Option<(&Name, &Name)> {
        match &self.what {
            Holding::Pair { role, release, .. } => Some((role, release)),
            Holding::ReleasedBy { role, verb } => Some((role, verb)),
            Holding::Handle(_) | Holding::Session(_) => None,
        }
    }

    /// What the inspection of a halt says of this holding (FX-LIVE, design 8): what is held, by
    /// whom, and the line that took it. A handle's name is its slot's.
    pub(crate) fn inspected(
        &self,
        run: &Run,
        cx: &Context,
    ) -> Result<crate::HeldEntry, EngineError> {
        let what = match &self.what {
            // A session's handle, its declared session in the place of a stream.
            Holding::Session(serial) => {
                let live = run.session_of(*serial).ok_or_else(lost_place)?;
                crate::HeldWhat::Handle {
                    handle: live.handle.clone(),
                    role: live.role.clone(),
                    stream: live.session.clone(),
                }
            }
            Holding::Pair {
                role,
                pair,
                release,
            } => crate::HeldWhat::Pair {
                role: role.clone(),
                pair: pair.clone(),
                release: release.clone(),
            },
            Holding::ReleasedBy { role, verb } => crate::HeldWhat::Release {
                role: role.clone(),
                release: verb.clone(),
            },
            Holding::Handle(slot) => {
                let (role, stream) = self.stream.clone().ok_or_else(lost_place)?;
                crate::HeldWhat::Handle {
                    handle: slot_name(cx, *slot)?,
                    role,
                    stream,
                }
            }
        };
        Ok(crate::HeldEntry {
            what,
            by: match self.owner {
                Owner::Test(_) => crate::HeldBy::Test,
                // The inspection has no word for a suite's scope: it is the outermost file-level
                // scope of the run (`hbs_engine.md` FX-LIVE).
                Owner::File(_) | Owner::Suite => crate::HeldBy::File,
                Owner::Manual => crate::HeldBy::Manual,
            },
            step: self.step.clone(),
        })
    }
}

/// The state of a handle `start … as h` made (H3, H4): the subscription it captures while it
/// is started (an index into the run's subscriptions), and the lines it captured so far.
#[derive(Clone, Debug, PartialEq, Eq)]
enum HandleState {
    Started(usize, u64),
    Stopped(u64),
    NotStarted,
}

// ----- the walk -----

/// Where the walk stands: the file scope and the part of it.
#[derive(Clone, Debug)]
pub(crate) struct Walk {
    file: usize,
    at: FileAt,
    /// The polled line whose sample read is outstanding, and the sample instant it is for.
    sampling: Option<(Sampler, Nanos)>,
    /// The armed `watch` lines of the current test (T1), in line order.
    watches: Vec<Watcher>,
    /// The handles of the run by slot.
    handles: Vec<(SlotId, HandleState)>,
    /// The `not_run` lines of a person's stop were written (record version 2): the selected
    /// tests it left unrun are said once.
    unrun_said: bool,
    /// Where the walk stands in a run suite's scope (ADR 0058).
    suite: SuiteAt,
}

/// Where the walk stands in the scope of a run suite (ADR 0058).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SuiteAt {
    /// Not looked at yet: the first step looks whether the plan has a suite scope that runs.
    Before,
    /// No suite scope runs: the plan is no suite's, or none of its selected tests runs.
    None,
    /// The suite's scope runs: its setup is under way (`FileAt::SuiteSetup`) or done, or it has
    /// none, and then the files are walked. `failed`: the setup failed (its selected tests are
    /// 오류(묶음 준비 실패)); `stopped`: the stop policy stopped the suite after a test (the
    /// selected tests after it are `not_run` `suite_stopped`). Its teardown runs after the files
    /// in every case.
    Files { failed: bool, stopped: bool },
    /// The suite's teardown and releases are under way or done.
    Over,
}

#[derive(Clone, Debug)]
enum FileAt {
    /// The file scope's parts are to be chosen.
    Begin,
    Setup(Section),
    Tests(Tests),
    /// The file `teardown`.
    Teardown(Section),
    /// The releases of the file scope; inside the file `teardown` scope when it has one.
    Release(Releasing, bool),
    /// A run suite's `setup` (ADR 0058), before the first file.
    SuiteSetup(Section),
    /// A run suite's `teardown`, after the last file.
    SuiteTeardown(Section),
    /// The releases of the suite's scope; inside its `teardown` scope when it has one.
    SuiteRelease(Releasing, bool),
}

#[derive(Clone, Debug)]
struct Tests {
    /// The selected tests of the file, in plan order.
    chosen: Vec<usize>,
    next: usize,
    /// The file `setup` failed (S3).
    failed: bool,
    /// Every selected test of the file is skipped (S4): the file scope does not run.
    skipped: bool,
    test: Option<TestRun>,
}

#[derive(Clone, Debug)]
struct TestRun {
    test: usize,
    at: TestAt,
    /// What stopped the setup or the body. The first stop is the one recorded.
    stop: Option<Stop>,
}

#[derive(Clone, Debug)]
enum TestAt {
    Enter,
    Setup(Section),
    Arm,
    /// The event watches are being armed (T1): their subscriptions and barriers.
    Arming(Box<Arming>),
    Body(Section),
    /// The watches are being disarmed (T3): the closing samples of the level watches, then
    /// one closing barrier per stream of the event watches.
    Disarm(Closing),
    Teardown(Section),
    Release(Releasing),
    Leave,
}

/// The closing barriers of the event watches (T3): the streams in line order of their first
/// watch, each with the step of that watch, and the next one due.
#[derive(Clone, Debug, Default)]
struct Closing {
    needs: Option<Vec<(usize, StepRef)>>,
    next: usize,
}

/// What a part is, for the rules of what stops it (section 5.5, design 6.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    FileSetup,
    FileTeardown,
    Setup,
    Body,
    Teardown,
}

impl Part {
    /// Whether nothing stops this part: a teardown goes on.
    fn goes_on(self) -> bool {
        matches!(self, Part::Teardown | Part::FileTeardown)
    }

    /// Whether a line that is no pass stops this part (a setup).
    fn needs_pass(self) -> bool {
        matches!(self, Part::Setup | Part::FileSetup)
    }
}

/// Why a part stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// A failed line in the body under `on fail stop`.
    Failure,
    /// A failed line in the body under `on fail continue`: the innermost `step` stops.
    StepFailure,
    /// An error; any line of a setup that is no pass.
    Error,
    /// A `watch` was violated (T2).
    Watch,
    /// A person's stop (record version 2, FX-STOP). It ends the part as an error does, the
    /// scopes left `stopped_on_error`; the lines that do not run are not evaluated with the
    /// reason `stopped` (FR judgment D-1, FX-ENG2). It is no failure: a file setup it cut did not
    /// fail, and the file's tests are unrun, not 파일 준비 실패.
    Person,
    /// A person line without an answer (record version 4, FX-ASK1): an `operator` in a setup or
    /// a body, an `ask` in a test's setup (judgment C1). It cuts that part of its test, which is
    /// 판정 불가 for it, and the lines that do not run are not evaluated with its reason
    /// (`no_operator`, `operator_timeout`). The teardown runs, and the next test. An `operator`
    /// in a file setup fails that setup (파일 준비 실패), as an error does.
    Unanswered(NotEvaluatedReason),
}

/// Judged observers in record order, each paired with the source line that may stop setup.
type ObserverVerdicts = Vec<(Verdict, StepRef)>;

type DebugFailure = (Stop, Option<Vec<(StepRef, Mode)>>);

/// One part of a file scope or a test: the frames over its nodes, and what stops it.
#[derive(Clone, Debug)]
struct Section {
    part: Part,
    deadline: Option<Nanos>,
    frames: Vec<Frame>,
    /// The original failed line, suspended before any unwind or cleanup. Boxed (package
    /// UXR-W3J): it is rare, and the walk is the run's largest stage.
    debug_failure: Option<Box<DebugFailure>>,
    /// A stop that waits for the reads of the instant it came at.
    stopping: Option<(Stop, Nanos)>,
    /// First setup check that stopped the section, including a window or event observer.
    setup_failure: Option<Box<StepRef>>,
    /// A stop a stream message made at once (an error, a `watch` violation): it is run when the
    /// exchange outstanding was answered.
    halt: Option<Stop>,
    /// What stopped the part.
    stopped: Option<Stop>,
    /// UXR-C4: what noted a stop of the part since its last stop, for what a halt at a failure
    /// shows of its cause. Boxed: most parts never stop, and the walk stays small.
    stop_notes: Option<Box<StopNotes>>,
}

/// UXR-C4: what noted a stop of a part ([`Section::stop_notes`]).
#[derive(Clone, Debug, Default)]
struct StopNotes {
    /// The verdict lines that noted a stop, in the order they noted it.
    lines: Vec<StepRef>,
    /// The line that stopped the part without a verdict line of its own (an action or a read
    /// that did not end `done`, a node that could not run).
    at: Option<StepRef>,
}

impl Section {
    /// Notes that the verdict line at `step` stopped the part (UXR-C4).
    fn note_line(&mut self, step: StepRef) {
        self.stop_notes.get_or_insert_default().lines.push(step);
    }

    /// Notes that the line at `step` stopped the part without a verdict line (UXR-C4).
    fn note_at(&mut self, step: StepRef) {
        self.stop_notes.get_or_insert_default().at = Some(step);
    }
}

/// Where in the plan a list of nodes is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Root {
    FileSetup(usize),
    FileTeardown(usize),
    SuiteSetup,
    SuiteTeardown,
    Setup(usize),
    Body(usize),
    Teardown(usize),
}

#[derive(Clone, Debug)]
struct BlockPath {
    root: Root,
    /// The indices of the nodes whose children are the list, from the root down.
    at: Vec<usize>,
}

/// A loop round in a step path: after the segment `depth` of the loop line's own path, the
/// engine puts `iter:<index>` (S1, `hbs_plan.md` 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Iter {
    depth: usize,
    index: u32,
}

/// A scope a frame opened: its kind, the step its `enter` wrote, and its round.
#[derive(Clone, Debug)]
struct Scope {
    kind: ScopeKind,
    step: StepRef,
    iter: Option<Iter>,
}

#[derive(Clone, Debug)]
struct Frame {
    path: BlockPath,
    next: usize,
    work: Work,
    scope: Option<Scope>,
    /// The event lines of the current node's windows, armed before the window opens (E1); a
    /// slot's lines being armed when it opens, and the next slot's while it is prepared (ADR
    /// 0067).
    armed: Option<Box<Arming>>,
    /// The slot of this frame's step (ADR 0067), from the step's `enter` until its `leave`.
    slot: Option<Box<SlotRun>>,
    /// How the slot of the step this frame ran last ended, and the event lines of the next slot
    /// prepared before its hold (the grid): what a slot step right after it starts from. Any
    /// other node that begins in the frame ends the chain.
    chain: Option<Box<Chain>>,
}

/// What the current node of a frame is doing.
#[derive(Clone, Debug)]
enum Work {
    /// Not begun.
    Start,
    /// An action on its way through the guard and the port.
    Acting(Box<Action>),
    /// The read of an `expect` outside a window is outstanding.
    Checking(Box<(Test, Option<Ground>)>),
    /// The read of a `let` outside a window is outstanding.
    Letting,
    /// `wait D`.
    Waiting { start: Nanos, due: Nanos },
    /// `wait until`: its polled line.
    Until(Box<Polled>),
    /// The subscription of a `start` is outstanding.
    Subscribing,
    /// A child frame runs: a `step` or a `call`.
    Inside,
    /// A child frame runs one round of a loop.
    Looping {
        index: u32,
        count: u32,
        values: Vec<Filled>,
    },
    /// The windows of the node are open.
    Windows(Vec<OpenWindow>),
    /// The event lines of the node's windows are being armed (E1); then the node goes on.
    Arming(Then),
    /// A person line asks a person (FX-ASK1): its request is given, or given again after a
    /// pause or a stop withdrew it.
    Person(Box<PersonWork>),
    /// The read of an end read of the frame's slot is outstanding (ADR 0067).
    EndReading(Box<slots::EndReading>),
}

/// A person line that asks (FX-ASK1): what it asks, when it began to ask, and when the wait
/// for the answer ends.
#[derive(Clone, Debug)]
struct PersonWork {
    step: StepRef,
    line: crate::PersonLine,
    text: String,
    asked: Nanos,
    until: Nanos,
    limit_ms: u64,
}

/// What a node does once its event lines are armed.
#[derive(Clone, Debug)]
enum Then {
    /// The action the windows are attached to is sent (the guard admitted it).
    Act(Box<Action>),
    /// A window at block position opens now.
    Block,
    /// The windows of a `call` open now, the call having ended.
    Call,
    /// The `start` goes on: its own subscription.
    Start,
    /// The step's slot opens (ADR 0067): its observers are prepared.
    Slot,
    /// The next slot's observers are prepared before this slot's hold (the grid, ADR 0067).
    Prepare,
}

/// The arming of event lines before their window opens (E1, T1, `hbs_record.md` 16.5 reading
/// 3): every stream they need, in line order of the first line that needs it, is subscribed
/// where no subscription of it exists yet (B3, B4: a subscription is never asked again), then
/// one barrier per stream that was subscribed, in the same order. The lines wait here, armed,
/// until their window opens.
#[derive(Clone, Debug)]
struct Arming {
    lines: Vec<EventLine>,
    /// The streams the lines need: role, reading, the step of the first line that needs it.
    needs: Vec<(Name, Name, StepRef)>,
    next: usize,
    marking: bool,
}

impl Arming {
    fn new(lines: Vec<EventLine>) -> Arming {
        let mut needs: Vec<(Name, Name, StepRef)> = Vec::new();
        for line in lines.iter().filter(|line| line.unfilled.is_none()) {
            let known = needs
                .iter()
                .any(|(role, reading, _)| *role == line.role && *reading == *line.subscribes());
            if !known {
                needs.push((
                    line.role.clone(),
                    line.subscribes().clone(),
                    line.step.clone(),
                ));
            }
        }
        Arming {
            lines,
            needs,
            next: 0,
            marking: false,
        }
    }
}

/// A line that observes: polled (a level, section 5.3) or of an event reading (section 16.4).
#[derive(Clone, Debug)]
enum Watcher {
    Polled(Box<Polled>),
    Event(Box<EventLine>),
}

impl Watcher {
    fn decided(&self) -> bool {
        match self {
            Watcher::Polled(polled) => polled.line.decided(),
            Watcher::Event(line) => line.decided(),
        }
    }

    fn step(&self) -> &StepRef {
        match self {
            Watcher::Polled(polled) => &polled.step,
            Watcher::Event(line) => &line.step,
        }
    }

    fn mode(&self) -> Mode {
        match self {
            Watcher::Polled(polled) => polled.mode,
            Watcher::Event(line) => line.mode,
        }
    }

    fn slot(&self) -> Option<SlotId> {
        match self {
            Watcher::Polled(polled) => polled.slot,
            Watcher::Event(line) => line.slot,
        }
    }

    fn polled(&self) -> Option<&Polled> {
        match self {
            Watcher::Polled(polled) => Some(polled),
            Watcher::Event(_) => None,
        }
    }
}

/// An action on its way: its line and where it is.
#[derive(Clone, Debug)]
struct Action {
    line: ActionLine,
    state: Acting,
}

#[derive(Clone, Debug)]
struct ActionLine {
    site: ActionSite,
    role: Name,
    verb: Name,
    args: Vec<(Name, Value)>,
    release: bool,
    /// The line of a session's start, update or stop (ADR 0061): then `verb` is its declared
    /// session. With a start, the slot of its handle.
    session: Option<Box<(SessionLine, SlotId)>>,
}

#[derive(Clone, Debug)]
enum ActionSite {
    Script(StepRef),
    Manual(Box<hbs_record::ManualEvent>, Vec<guard::IdentityCheck>),
}
impl ActionLine {
    fn step(&self) -> Option<StepRef> {
        match &self.site {
            ActionSite::Script(step) => Some(step.clone()),
            ActionSite::Manual(..) => None,
        }
    }
    fn read_cause(&self, script: hbs_record::ReadCause) -> hbs_record::ReadCause {
        if matches!(self.site, ActionSite::Manual(..)) {
            hbs_record::ReadCause::Manual
        } else {
            script
        }
    }
    fn record_line(
        &self,
        below_min: Vec<hbs_schema::LimitNote>,
        now: hbs_schema::Nanos,
    ) -> CallLine {
        if let Some(session) = &self.session {
            return CallLine::Session(Box::new(session.0.clone()));
        }
        match &self.site {
            ActionSite::Script(step) => CallLine::Action {
                step: step.clone(),
                role: self.role.clone(),
                verb: self.verb.clone(),
                args: self.args.clone(),
                below_min,
                release: self.release,
            },
            ActionSite::Manual(event, _) => {
                let mut e = event.clone();
                e.at = now;
                e.below_min = below_min.into_iter().map(Into::into).collect();
                CallLine::Manual(e)
            }
        }
    }
}
#[derive(Clone, Debug)]
enum Acting {
    Admitted(Admitted),
    Preconditioning(Awaiting),
    Identifying {
        admitted: Admitted,
        reads: Vec<IdentityRead>,
    },
    Sent,
}

/// A callback verb follows the same action machine as a script verb. There is
/// no path around precondition/identity reads, scope holdings, or the journal.
#[derive(Debug, Clone)]
pub(crate) struct CommandAction(Action);
pub(crate) enum CommandProgress {
    Waiting,
    Refused,
    IdentityMismatch,
}
impl CommandAction {
    pub(crate) fn manual(
        cx: &Context,
        event: hbs_record::ManualEvent,
        args: Vec<(Name, Value)>,
        admitted: Admitted,
    ) -> Result<Self, EngineError> {
        let hbs_record::ManualMember::Verb(verb) = &event.member else {
            return Err(unexpected("manual action requires a verb"));
        };
        let identity = if event.effect == hbs_schema::EffectClass::Destructive {
            crate::fit::manual_identity(cx)?
        } else {
            Vec::new()
        };
        if event.effect == hbs_schema::EffectClass::Destructive && identity.is_empty() {
            return Err(unexpected(
                "manual destructive request has no bound DUT identity conditions",
            ));
        }
        Ok(Self(Action {
            line: ActionLine {
                role: event.role.clone(),
                verb: verb.clone(),
                site: ActionSite::Manual(Box::new(event), identity),
                args,
                release: false,
                session: None,
            },
            state: Acting::Admitted(admitted),
        }))
    }
    pub(crate) fn admit(
        run: &Run,
        cx: &Context,
        role: &Name,
        member: &Name,
        args: Vec<(Name, Value)>,
        active: &crate::command::Active,
        out: &mut Vec<Effect>,
    ) -> Result<Self, hbs_schema::Detail> {
        let why = |kind: &str| hbs_schema::Detail {
            kind: kind.into(),
            text: None,
        };
        let ask = cx
            .ask(&run.opened, run.session.as_ref(), role)
            .map_err(|_| why("role_unavailable"))?;
        let verb = ask
            .kind
            .verb(member)
            .ok_or_else(|| why("undeclared_member"))?;
        let line = ActionLine {
            site: ActionSite::Script(active.step.clone()),
            role: role.clone(),
            verb: member.clone(),
            args: crate::command::ordered_args(&verb.params, &args)?,
            release: false,
            session: None,
        };
        let result = guard::admit(
            &ask,
            verb,
            None,
            &line.args,
            Some(&active.step),
            run.identified,
        )
        .and_then(|admitted| {
            if active.effects.contains(&admitted.effect()) {
                Ok(admitted)
            } else {
                Err(guard::Refusal::Refused(RefusalError::EffectRefused {
                    effect: admitted.effect(),
                }))
            }
        });
        match result {
            Ok(admitted) => Ok(Self(Action {
                line,
                state: Acting::Admitted(admitted),
            })),
            Err(guard::Refusal::Refused(error)) => {
                let detail = why(error.as_str());
                refused_action(out, cx, run.now, &line, error);
                Err(detail)
            }
            Err(guard::Refusal::Undeclared) => Err(why("undeclared_member")),
        }
    }
    pub(crate) fn advance(
        &mut self,
        run: &mut Run,
        cx: &Context,
        owner: Owner,
        out: &mut Vec<Effect>,
    ) -> Result<CommandProgress, EngineError> {
        loop {
            match action_step(run, cx, &mut self.0, owner, out)? {
                Progress::Again => continue,
                Progress::Waiting => return Ok(CommandProgress::Waiting),
                Progress::Refused => return Ok(CommandProgress::Refused),
                Progress::Mismatch => return Ok(CommandProgress::IdentityMismatch),
            }
        }
    }
    pub(crate) fn received(
        &mut self,
        run: &Run,
        cx: &Context,
        received: &Received,
        out: &mut Vec<Effect>,
    ) -> Result<Option<CallReply>, EngineError> {
        match action_reply(run, cx, &mut self.0, received)? {
            Replied::Again => Ok(None),
            Replied::Sent => Ok(Some(received.reply.clone())),
            Replied::Refused(error) => {
                refused_action(out, cx, run.now, &self.0.line, error);
                Ok(Some(crate::command::rejected(
                    "callback precondition refused",
                )))
            }
        }
    }
}

/// One open window (sections 5.3 and 16.6), its lines in line order.
#[derive(Clone, Debug)]
struct OpenWindow {
    end: Nanos,
    full: bool,
    lines: Vec<Watcher>,
}

impl OpenWindow {
    fn decided(&self) -> bool {
        self.lines.iter().all(Watcher::decided)
    }
}

/// One polled line: what it reads and holds against, its record step and mode, its samples.
#[derive(Clone, Debug)]
struct Polled {
    step: StepRef,
    mode: Mode,
    cause: ReadCause,
    role: Name,
    reading: Name,
    field: Name,
    args: Vec<(Name, Value)>,
    test: Test,
    weak: Option<Ground>,
    not_known: Vec<Name>,
    /// The line reads a session's handle: then `reading` is the declared session.
    handle: Option<HandleOf>,
    line: Line,
    /// The slot a `let` in a window fills.
    slot: Option<SlotId>,
    /// A line of a step's slot (ADR 0067): what it decides is kept for the slot's end.
    deferred: bool,
    /// What a deferred line decided.
    kept: Option<Box<Judgement>>,
}

/// The handle a line reads, and what of it: the state the engine knows, without a call, or a
/// field the session is read for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HandleOf {
    slot: SlotId,
    state: bool,
}

/// The level a line reads: a reading of a role, or a session's handle (ADR 0061 decision 4).
struct Level {
    role: Name,
    /// The reading, or the declared session.
    reading: Name,
    field: Name,
    /// The words of the field that mean "not known".
    not_known: Vec<Name>,
    args: Vec<(Name, PlanValue)>,
    period: Option<Nanos>,
    handle: Option<HandleOf>,
}

impl Level {
    fn of(cx: &Context, source: &ObservedSource) -> Result<Level, EngineError> {
        match source {
            ObservedSource::Reading(reading) => Ok(Level {
                role: reading.role.clone(),
                reading: reading.reading.clone(),
                field: reading.field.clone(),
                not_known: not_known_of(cx, &reading.role, &reading.reading, &reading.field)?,
                args: reading.args.clone(),
                period: reading.poll_period,
                handle: None,
            }),
            ObservedSource::Handle(read) => {
                let (field, not_known, state) = match &read.field {
                    HandleField::State => (
                        live::state_name()?,
                        hbs_catalog::session::state_field().not_known,
                        true,
                    ),
                    HandleField::Field(field) => {
                        let declared = cx
                            .kind(&read.role)?
                            .resources
                            .session(&read.session)
                            .and_then(|session| {
                                session.fields.iter().find(|of| of.field.name == *field)
                            })
                            .ok_or_else(|| mismatch(&read.role))?;
                        (field.clone(), declared.field.not_known.clone(), false)
                    }
                };
                Ok(Level {
                    role: read.role.clone(),
                    reading: read.session.clone(),
                    field,
                    not_known,
                    args: Vec::new(),
                    period: read.poll_period,
                    handle: Some(HandleOf {
                        slot: read.slot,
                        state,
                    }),
                })
            }
            _ => Err(lost_place()),
        }
    }

    /// A polled line of this level, judged over `span` from its first sample at `first`. The
    /// engine knows a session's state at every instant, without polling: such a line is sampled
    /// as it opens, whenever the engine learns the state, and at its end (a `for D` line also
    /// every `D`), and no distance between two samples is a gap.
    fn line(
        &self,
        cx: &Context,
        kind: Kind,
        span: Span,
        first: Nanos,
    ) -> Result<Line, EngineError> {
        let state = self.handle.is_some_and(|handle| handle.state);
        let period = match (state, kind) {
            (false, _) => self.period.ok_or_else(|| mismatch(&self.role))?,
            (true, Kind::Hold(length)) => Nanos(length),
            (true, _) => Nanos(u64::MAX),
        };
        Ok(Line::new(kind, period, cadence(cx), span, first))
    }
}

/// What asking for a level gave.
enum Asked {
    /// The call is given to the host.
    Call,
    /// No call: its line says why.
    Refused,
    /// A session's state, and the instant the engine learned it.
    State(Box<Received>, Nanos),
}

/// Asks for a level: a read through the guard, or the state the engine knows.
#[expect(
    clippy::too_many_arguments,
    reason = "the parts of one read line and its call, as `read_call`"
)]
fn ask_level(
    run: &mut Run,
    cx: &Context,
    role: &Name,
    reading: &Name,
    args: &[(Name, Value)],
    handle: Option<HandleOf>,
    cause: ReadCause,
    call_cause: CallCause,
    step: StepRef,
    out: &mut Vec<Effect>,
) -> Result<Asked, EngineError> {
    let Some(handle) = handle else {
        let issued = read_call(
            run,
            cx,
            role,
            reading,
            args,
            cause,
            call_cause,
            Some(step),
            out,
        )?;
        return Ok(if issued { Asked::Call } else { Asked::Refused });
    };
    if handle.state {
        let (received, learned) = run.state_read(cx, handle.slot)?;
        return Ok(Asked::State(Box::new(received), learned));
    }
    let name = slot_name(cx, handle.slot)?;
    let serial = run.handle_session(handle.slot).map(|live| live.serial);
    let line = CallLine::Read {
        step: Some(step.clone()),
        role: role.clone(),
        reading: reading.clone(),
        cause,
        args: Vec::new(),
        handle: Some((name, serial.unwrap_or(SessionSerial(0)))),
    };
    let Some(serial) = serial else {
        let detail = crate::session::reason("not_started", "no session was started");
        let sent = LineOutcome::NotSent;
        record(out, line.lost(run.now, None, cx.clock(), sent, detail));
        return Ok(Asked::Refused);
    };
    let ask = cx.ask(&run.opened, run.session.as_ref(), role)?;
    let declared = ask
        .kind
        .resources
        .session(reading)
        .ok_or_else(|| mismatch(role))?;
    match guard::session_read(&ask, declared, serial, call_cause, Some(step)) {
        Ok(cleared) => {
            run.emit(cx, cleared, line, out)?;
            Ok(Asked::Call)
        }
        Err(Refusal::Refused(error)) => {
            record(out, line.refused(error, cx.clock()));
            Ok(Asked::Refused)
        }
        Err(Refusal::Undeclared) => Err(mismatch(role)),
    }
}

/// A polled line by where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sampler {
    Watch(usize),
    Window(usize, usize),
    Until,
    /// A line of the slot of the frame at this depth, at this index of its lines (ADR 0067).
    Slot(usize, usize),
}

/// The releases at the end of a scope (H2), newest first.
#[derive(Clone, Debug)]
struct Releasing {
    owner: Owner,
    /// The step of the action lines of the releases: the scope's.
    step: StepRef,
    action: Option<Box<Action>>,
    attempted: Vec<Holding>,
}

/// What a step of the walk did.
pub(crate) enum Stepped {
    On,
    Over,
}

impl Walk {
    pub(crate) fn new() -> Walk {
        Walk {
            file: 0,
            at: FileAt::Begin,
            sampling: None,
            watches: Vec::new(),
            handles: Vec::new(),
            unrun_said: false,
            suite: SuiteAt::Before,
        }
    }

    /// The observers armed where the walk stands, not yet judged (FX-LIVE, design 8): the
    /// test's `watch` lines (and those being armed), then frame by frame from the outermost the
    /// lines of its node's open windows, its `wait until` and the event lines armed before their
    /// window opens. Each with the start of its judging interval once its window is open.
    pub(crate) fn observers(&self) -> Vec<crate::ObserverEntry> {
        let mut out = Vec::new();
        for line in &self.watches {
            watcher_entry(line, &mut out);
        }
        if let FileAt::Tests(Tests {
            test: Some(test), ..
        }) = &self.at
            && let TestAt::Arming(arming) = &test.at
        {
            for line in &arming.lines {
                event_entry(line, &mut out);
            }
        }
        if let Some(section) = self.section() {
            section_observers(section, &mut out);
        }
        out
    }

    /// UXR-C4: the slots of the names of the place the walk stands at, in the plan's slot order:
    /// the `let` names and loop variables the lines of its test (its setup, body and teardown,
    /// the groups they call included) and of its file's setup and teardown name; of a file's
    /// setup or teardown only the file scope's; of a run suite's only the suite's. No handle.
    pub(crate) fn names(&self, cx: &Context) -> Result<Vec<SlotId>, EngineError> {
        let plan = cx.script()?.plan();
        let mut out = Vec::new();
        let file = |out: &mut Vec<SlotId>| {
            if let Some(scope) = plan.scopes().get(self.file) {
                names_in(&scope.setup, out);
                names_in(&scope.teardown, out);
            }
        };
        match &self.at {
            FileAt::SuiteSetup(_) | FileAt::SuiteTeardown(_) | FileAt::SuiteRelease(..) => {
                if let Some(suite) = plan.suite() {
                    names_in(&suite.setup, &mut out);
                    names_in(&suite.teardown, &mut out);
                }
            }
            FileAt::Tests(Tests {
                test: Some(test), ..
            }) => {
                file(&mut out);
                if let Some(planned) = plan.tests().get(test.test) {
                    names_in(&planned.setup, &mut out);
                    names_in(&planned.body, &mut out);
                    names_in(&planned.teardown, &mut out);
                }
            }
            _ => file(&mut out),
        }
        out.sort_by_key(|slot| slot.0);
        out.dedup();
        out.retain(|slot| {
            plan.slots().get(slot.0 as usize).is_some_and(|planned| {
                matches!(
                    planned.kind,
                    hbs_plan::SlotKind::Let | hbs_plan::SlotKind::LoopVariable
                )
            })
        });
        Ok(out)
    }

    /// The part the walk stands in, read only ([`section_of`]).
    fn section(&self) -> Option<&Section> {
        match &self.at {
            FileAt::Setup(section)
            | FileAt::Teardown(section)
            | FileAt::SuiteSetup(section)
            | FileAt::SuiteTeardown(section) => Some(section),
            FileAt::Tests(Tests {
                test: Some(test), ..
            }) => match &test.at {
                TestAt::Setup(section) | TestAt::Body(section) | TestAt::Teardown(section) => {
                    Some(section)
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn section_mut(&mut self) -> Option<&mut Section> {
        match &mut self.at {
            FileAt::Setup(section)
            | FileAt::Teardown(section)
            | FileAt::SuiteSetup(section)
            | FileAt::SuiteTeardown(section) => Some(section),
            FileAt::Tests(Tests {
                test: Some(test), ..
            }) => match &mut test.at {
                TestAt::Setup(section) | TestAt::Body(section) | TestAt::Teardown(section) => {
                    Some(section)
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// The observers of a part's frames, from the outermost ([`Walk::observers`]).
fn section_observers(section: &Section, out: &mut Vec<crate::ObserverEntry>) {
    for frame in &section.frames {
        if let Some(arming) = &frame.armed {
            for line in &arming.lines {
                event_entry(line, out);
            }
        }
        match &frame.work {
            Work::Windows(windows) => {
                for line in windows.iter().flat_map(|window| &window.lines) {
                    watcher_entry(line, out);
                }
            }
            Work::Until(polled) => polled_entry(polled, out),
            _ => {}
        }
        // The lines of a step's slot (ADR 0067), not judged yet.
        if let Some(slot) = &frame.slot {
            for line in &slot.lines {
                if let SlotLine::Watcher(watcher) = line {
                    watcher_entry(watcher, out);
                }
            }
        }
    }
}

fn watcher_entry(line: &Watcher, out: &mut Vec<crate::ObserverEntry>) {
    match line {
        Watcher::Polled(polled) => polled_entry(polled, out),
        Watcher::Event(line) => event_entry(line, out),
    }
}

fn polled_entry(polled: &Polled, out: &mut Vec<crate::ObserverEntry>) {
    if !polled.line.decided() {
        out.push(crate::ObserverEntry {
            step: polled.step.clone(),
            mode: polled.mode,
            role: polled.role.clone(),
            reading: polled.reading.clone(),
            from: Some(polled.line.start()),
        });
    }
}

fn event_entry(line: &EventLine, out: &mut Vec<crate::ObserverEntry>) {
    if !line.decided() {
        out.push(crate::ObserverEntry {
            step: line.step.clone(),
            mode: line.mode,
            role: line.role.clone(),
            reading: line.reading.clone(),
            from: line.from(),
        });
    }
}

impl Section {
    fn new(part: Part, root: Root) -> Section {
        Section {
            part,
            deadline: None,
            frames: vec![Frame {
                path: BlockPath {
                    root,
                    at: Vec::new(),
                },
                next: 0,
                work: Work::Start,
                scope: None,
                armed: None,
                slot: None,
                chain: None,
            }],
            stopping: None,
            debug_failure: None,
            setup_failure: None,
            halt: None,
            stopped: None,
            stop_notes: None,
        }
    }
}

/// What a part needs to know of where it stands.
#[derive(Clone, Copy, Debug)]
struct Ctx {
    part: Part,
    on_fail: OnFail,
    /// The lines of the part are asked for as it runs (ADR 0076): a failed expectation stops
    /// nothing, and what asks reads the verdict.
    live: bool,
    owner: Owner,
    test: Option<usize>,
}

/// The current part of the walk and its context, when the walk stands in one.
fn section_of<'w>(at: &'w mut FileAt, file: usize, cx: &Context) -> Option<(&'w mut Section, Ctx)> {
    let file_ctx = |part| Ctx {
        part,
        on_fail: OnFail::Stop,
        live: false,
        owner: Owner::File(file),
        test: None,
    };
    let suite_ctx = |part| Ctx {
        part,
        on_fail: OnFail::Stop,
        live: false,
        owner: Owner::Suite,
        test: None,
    };
    match at {
        FileAt::Setup(section) => Some((section, file_ctx(Part::FileSetup))),
        FileAt::Teardown(section) => Some((section, file_ctx(Part::FileTeardown))),
        // A suite's setup and teardown stop and go on as a file's (ADR 0058).
        FileAt::SuiteSetup(section) => Some((section, suite_ctx(Part::FileSetup))),
        FileAt::SuiteTeardown(section) => Some((section, suite_ctx(Part::FileTeardown))),
        FileAt::Tests(Tests {
            test: Some(test), ..
        }) => {
            let index = test.test;
            let on_fail = cx
                .plan
                .as_ref()?
                .plan()
                .tests()
                .get(index)
                .map_or(OnFail::Stop, |planned| planned.on_fail);
            let ctx = |part| Ctx {
                part,
                on_fail,
                live: cx.live(),
                owner: Owner::Test(index),
                test: Some(index),
            };
            match &mut test.at {
                TestAt::Setup(section) => Some((section, ctx(Part::Setup))),
                TestAt::Body(section) => Some((section, ctx(Part::Body))),
                TestAt::Teardown(section) => Some((section, ctx(Part::Teardown))),
                _ => None,
            }
        }
        _ => None,
    }
}

// ----- plan access -----

fn root_nodes(cx: &Context, root: Root) -> Result<&[PlanNode], EngineError> {
    let plan = cx.script()?.plan();
    let nodes = match root {
        Root::FileSetup(scope) => plan.scopes().get(scope).map(|scope| &scope.setup),
        Root::FileTeardown(scope) => plan.scopes().get(scope).map(|scope| &scope.teardown),
        Root::SuiteSetup => plan.suite().map(|suite| &suite.setup),
        Root::SuiteTeardown => plan.suite().map(|suite| &suite.teardown),
        Root::Setup(test) => plan.tests().get(test).map(|test| &test.setup),
        Root::Body(test) => plan.tests().get(test).map(|test| &test.body),
        Root::Teardown(test) => plan.tests().get(test).map(|test| &test.teardown),
    };
    nodes.map(Vec::as_slice).ok_or_else(lost_place)
}

fn children(node: &PlanNode) -> Option<&[PlanNode]> {
    match &node.kind {
        PlanNodeKind::Step(PlanStep { nodes, .. })
        | PlanNodeKind::Repeat { nodes, .. }
        | PlanNodeKind::ForEach { nodes, .. } => Some(nodes),
        PlanNodeKind::Call(call) => Some(&call.nodes),
        _ => None,
    }
}

pub(crate) fn debug_places(plan: &hbs_plan::RunnablePlan) -> std::collections::HashSet<StepRef> {
    fn collect(nodes: &[PlanNode], out: &mut std::collections::HashSet<StepRef>) {
        for node in nodes {
            if !matches!(
                node.kind,
                PlanNodeKind::Repeat { .. } | PlanNodeKind::ForEach { .. }
            ) {
                out.insert(node.step.clone());
            }
            if let Some(nested) = children(node) {
                collect(nested, out);
            }
        }
    }
    let mut places = std::collections::HashSet::new();
    if let Some(suite) = plan.plan().suite_runs(plan.selected()) {
        collect(&suite.setup, &mut places);
    }
    for scope in plan.plan().scopes() {
        let mut active = false;
        for index in scope
            .tests
            .clone()
            .filter(|i| plan.selected().binary_search(i).is_ok())
        {
            let test = &plan.plan().tests()[index];
            if test.skip.is_none() {
                active = true;
                collect(&test.setup, &mut places);
                collect(&test.body, &mut places);
            }
        }
        if active {
            collect(&scope.setup, &mut places);
        }
    }
    places
}

fn block<'c>(cx: &'c Context, path: &BlockPath) -> Result<&'c [PlanNode], EngineError> {
    let mut nodes = root_nodes(cx, path.root)?;
    for index in &path.at {
        let node = nodes.get(*index).ok_or_else(lost_place)?;
        nodes = children(node).ok_or_else(lost_place)?;
    }
    Ok(nodes)
}

/// The rounds of the frames, outermost first.
fn iters(frames: &[Frame]) -> Vec<Iter> {
    frames
        .iter()
        .filter_map(|frame| frame.scope.as_ref().and_then(|scope| scope.iter))
        .collect()
}

/// The step of a line inside the rounds `iters`: `iter:<i>` after the loop line's own path for
/// each round (S1).
fn rewrite(step: &StepRef, iters: &[Iter]) -> StepRef {
    if iters.is_empty() {
        return step.clone();
    }
    let mut path = Vec::with_capacity(step.path.len() + iters.len());
    for (depth, segment) in step.path.iter().enumerate() {
        for iter in iters.iter().filter(|iter| iter.depth == depth) {
            path.push(ScopeSeg::Iter(iter.index));
        }
        path.push(*segment);
    }
    for iter in iters.iter().filter(|iter| iter.depth >= step.path.len()) {
        path.push(ScopeSeg::Iter(iter.index));
    }
    StepRef {
        input: step.input.clone(),
        line: step.line,
        path,
    }
}

/// The observer lines of windows, with the mode of their verdict lines, in line order.
fn window_lines(windows: &[PlanWindow], iters: &[Iter], out: &mut Vec<(StepRef, Mode)>) {
    for window in windows {
        for entry in &window.entries {
            match entry {
                WindowEntry::Observer(observer) => out.push((
                    rewrite(&observer.step, iters),
                    judge::window_mode(observer.mode),
                )),
                // Every line of an ordered expectation (ADR 0067).
                WindowEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        out.push((rewrite(&line.step, iters), Mode::Expect));
                    }
                }
                WindowEntry::Let(_) => {}
            }
        }
    }
}

/// The judging lines of a node, with the mode of their verdict lines, in line order: the
/// observers of its windows, the line of a check, and the lines of the nodes inside it (a
/// loop's once, without a round: it did not start). A `let` and a `wait until` are no check
/// unless they fail, so one that does not run writes nothing.
fn lines_of(node: &PlanNode, iters: &[Iter], out: &mut Vec<(StepRef, Mode)>) {
    match &node.kind {
        PlanNodeKind::Invoke(invoke) => window_lines(&invoke.windows, iters, out),
        PlanNodeKind::Check(_) => out.push((rewrite(&node.step, iters), Mode::Expect)),
        // An `ask` is a judging line (FX-ASK1); an `operator` is none.
        PlanNodeKind::Ask { .. } => out.push((rewrite(&node.step, iters), Mode::Ask)),
        PlanNodeKind::Window(window) => window_lines(std::slice::from_ref(window), iters, out),
        PlanNodeKind::Start(start) => window_lines(&start.windows, iters, out),
        PlanNodeKind::StartSession(start) => window_lines(&start.windows, iters, out),
        PlanNodeKind::Update(update) => window_lines(&update.windows, iters, out),
        PlanNodeKind::Call(call) => {
            for inner in &call.nodes {
                lines_of(inner, iters, out);
            }
            window_lines(&call.windows, iters, out);
        }
        // A step's slot's lines come first: they stand right under its `slot` line (ADR 0067).
        PlanNodeKind::Step(PlanStep { slot, nodes, .. }) => {
            if let Some(slot) = slot {
                slots::planned_lines(slot, iters, out);
            }
            for inner in nodes {
                lines_of(inner, iters, out);
            }
        }
        PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
            for inner in nodes {
                lines_of(inner, iters, out);
            }
        }
        _ => {}
    }
}

fn node_lines(node: &PlanNode, iters: &[Iter]) -> Vec<(StepRef, Mode)> {
    let mut out = Vec::new();
    lines_of(node, iters, &mut out);
    out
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

fn not_evaluated_under(
    out: &mut Vec<Effect>,
    lines: Vec<(StepRef, Mode)>,
    reason: NotEvaluatedReason,
    owner: &StepRef,
    blocked_by: &StepRef,
) {
    for (planned, mode) in lines {
        let belongs = (planned.input == owner.input
            || matches!(owner.path.last(), Some(ScopeSeg::Call(_))))
            && matches!(
                planned.path.strip_prefix(owner.path.as_slice()),
                Some([] | [ScopeSeg::Setup] | [ScopeSeg::Teardown])
            );
        let mut event = Judgement::not_evaluated(reason).into_event(
            if belongs {
                planned.clone()
            } else {
                owner.clone()
            },
            mode,
            ClockName::Engine,
        );
        if !belongs {
            event.unrun = Some(hbs_record::UnrunPlan {
                planned_step: planned,
                blocked_by: blocked_by.clone(),
            });
        }
        record(out, EventBody::Verdict(event));
    }
}

fn open_owner(cx: &Context, ctx: Ctx, frames: &[Frame]) -> Result<StepRef, EngineError> {
    if let Some(scope) = frames.iter().rev().find_map(|frame| frame.scope.as_ref()) {
        return Ok(scope.step.clone());
    }
    match ctx.owner {
        Owner::Manual => Err(unexpected("a manual holding has no authored scope")),
        Owner::Test(index) => Ok(cx
            .script()?
            .plan()
            .tests()
            .get(index)
            .ok_or_else(lost_place)?
            .step
            .clone()),
        Owner::File(index) => {
            let scope = cx
                .script()?
                .plan()
                .scopes()
                .get(index)
                .ok_or_else(lost_place)?;
            let (nodes, part) = if ctx.part == Part::FileSetup {
                (&scope.setup, ScopeSeg::Setup)
            } else {
                (&scope.teardown, ScopeSeg::Teardown)
            };
            first_step(nodes, part).ok_or_else(lost_place)
        }
        Owner::Suite => {
            let suite = cx.script()?.plan().suite().ok_or_else(lost_place)?;
            let part = if ctx.part == Part::FileSetup {
                ScopeSeg::Setup
            } else {
                ScopeSeg::Teardown
            };
            suite_step(suite, part).ok_or_else(lost_place)
        }
    }
}

fn enter(
    out: &mut Vec<Effect>,
    cx: &Context,
    step: StepRef,
    scope: ScopeKind,
    title: Option<String>,
    iter: Option<IterInfo>,
    at: Nanos,
) {
    record(
        out,
        EventBody::Enter(Enter {
            step,
            scope,
            title,
            at,
            clock: cx.clock(),
            iter,
        }),
    );
}

fn leave(
    out: &mut Vec<Effect>,
    step: StepRef,
    scope: ScopeKind,
    flow: Flow,
    at: Nanos,
    clock: ClockName,
) {
    record(
        out,
        EventBody::Leave(Leave {
            step,
            scope,
            flow,
            at,
            clock,
            reason: None,
        }),
    );
}

/// The step of a file scope's `enter` and `leave` and of the releases that stand in that part:
/// the first line of the part (`part` is [`ScopeSeg::Setup`] or [`ScopeSeg::Teardown`]) at the
/// part's own path, `file`, `setup` or `file`, `teardown` (`hbs_record.md` 16.5, reading 2). It
/// is not the first node's step as it stands: the step of a `call` ends in the call's segment,
/// and the `enter` of that call must stand one segment inside the part's path (`hbs_record.md`
/// 14, row 42), so a part that begins with a `call` would give a record that does not fold.
fn first_step(nodes: &[PlanNode], part: ScopeSeg) -> Option<StepRef> {
    nodes.first().map(|node| StepRef {
        input: node.step.input.clone(),
        line: node.step.line,
        path: vec![ScopeSeg::File, part],
    })
}

/// The step of a run suite's `enter` and `leave` of its setup or teardown and of the releases
/// that stand in that part (ADR 0058): the scope file's `setup` or `teardown` line itself at the
/// path `suite`, `setup` or `suite`, `teardown`, as the plan gives it (the hand record
/// `fixtures/s11/suites/nightly.run.jsonl`). A part without a line to run has none: it is not
/// entered, as a file's is not.
fn suite_step(suite: &hbs_plan::SuiteScope, part: ScopeSeg) -> Option<StepRef> {
    let (nodes, step) = match part {
        ScopeSeg::Setup => (&suite.setup, &suite.setup_step),
        _ => (&suite.teardown, &suite.teardown_step),
    };
    step.clone().filter(|_| !nodes.is_empty())
}

fn verdict(out: &mut Vec<Effect>, cx: &Context, step: StepRef, mode: Mode, judged: Judgement) {
    record(
        out,
        EventBody::Verdict(judged.into_event(step, mode, cx.clock())),
    );
}

// ----- the walk's step -----

/// One step of the walk: a due sample, a stop that is due, or the next thing of the part.
pub(crate) fn step(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    out: &mut Vec<Effect>,
) -> Result<Stepped, EngineError> {
    // A failure held at the debugger occurred before the operator's Stop. Unwind
    // its scope with that verdict before applying Stop to any remaining work.
    if !run.control.paused
        && let Some((section, ctx)) = section_of(&mut walk.at, walk.file, cx)
        && let Some(failure) = section.debug_failure.take()
    {
        let (why, current) = *failure;
        if !section.frames.is_empty() && !run_stop(run, cx, section, ctx, why, current, out)? {
            done(section);
        }
        return Ok(Stepped::On);
    }
    if run.control.stops != 0 {
        // A person's stop cuts what it finds as an error does, but it is said as itself.
        let person = run.control.person.is_some();
        let why = if person { Stop::Person } else { Stop::Error };
        if matches!(walk.at, FileAt::Begin) {
            if let Some(reason) = run.control.unrun
                && !walk.unrun_said
            {
                unrun(walk, cx, run.now, reason, out)?;
                walk.unrun_said = true;
            }
            // A run suite whose setup was entered has its teardown after a stop too, as a file
            // has (ADR 0058: the suite's cleanup runs whenever its setup was entered).
            if matches!(walk.suite, SuiteAt::Files { .. }) {
                return suite_end(cx, walk, run.now, out);
            }
            return Ok(Stepped::Over);
        }
        if let Some((section, ctx)) = section_of(&mut walk.at, walk.file, cx)
            && !section.part.goes_on()
            && !section.frames.is_empty()
        {
            // What stopped the part before the stop came gives the flow and the reason of the
            // lines not evaluated (section 5.5): an error a stream message made, then a failure
            // that waited for the reads of its instant. Only a stop that finds nothing before
            // it cuts the lines as itself (`not_evaluated(stopped)`, FR judgment D-1).
            let why = match section.halt.take() {
                Some(halt) => halt,
                None => first_stop(section.stopping.take(), why),
            };
            run_stop(run, cx, section, ctx, why, None, out)?;
        }
        // The selected tests the stop (or a control loss in a cleanup) leaves unentered, once the
        // test it found is left.
        let left = !walk.unrun_said
            && matches!(&walk.at, FileAt::Tests(tests) if tests.test.is_none() && !tests.failed);
        if let Some(reason) = run.control.unrun.filter(|_| left) {
            unrun(walk, cx, run.now, reason, out)?;
            walk.unrun_said = true;
        }
        if let FileAt::Tests(tests) = &mut walk.at {
            if tests.test.is_none() && !tests.failed {
                tests.next = tests.chosen.len();
            }
            if let Some(test) = &mut tests.test
                && matches!(test.at, TestAt::Arm | TestAt::Arming(_))
            {
                // The stop cuts the test before its body: its watches and its body do not run
                // and are not evaluated for it (`stopped`), as the lines a stop cuts in a setup
                // or a body are (FX-ENG5: before, they were left out of the record).
                let planned = cx
                    .script()?
                    .plan()
                    .tests()
                    .get(test.test)
                    .ok_or_else(lost_place)?;
                not_evaluated(
                    out,
                    test_lines(planned),
                    not_evaluated_reason(Part::Body, why),
                );
                test.stop = Some(why);
                test.at = TestAt::Teardown(Section::new(Part::Teardown, Root::Teardown(test.test)));
            }
        }
    }
    if let Some((section, ctx)) = section_of(&mut walk.at, walk.file, cx)
        && section.deadline.is_some_and(|deadline| run.now >= deadline)
        && !section.frames.is_empty()
    {
        let frame = &section.frames[0];
        if let Some(node) = block(cx, &frame.path)?.get(frame.next) {
            record(
                out,
                EventBody::NodeError(hbs_record::NodeErrorEvent {
                    step: node.step.clone(),
                    phase: hbs_record::NodePhase::Teardown,
                    cause: Detail {
                        kind: "teardown_expired".to_owned(),
                        text: None,
                    },
                    value: None,
                }),
            );
        }
        run_stop(run, cx, section, ctx, Stop::Error, None, out)?;
        run.teardown_at = None;
        walk.sampling = None;
        return Ok(Stepped::On);
    }
    // A slot step whose last line is done notes the instant before any sample of it is read
    // (ADR 0067: `lines_done`).
    if let Some((section, ctx)) = section_of(&mut walk.at, walk.file, cx) {
        // A live test's lines are done when its program ends the slot.
        if !run
            .program
            .as_ref()
            .is_some_and(crate::program::Active::open)
        {
            slots::note_lines_done(cx, section, run.now)?;
        }
        // An error of a slot's line stops the part at once (J192 judgment 7).
        if !run.control.paused {
            slots::erred(section, ctx, run.now);
        }
    }
    if serve(run, cx, walk, out)? {
        if section_of(&mut walk.at, walk.file, cx).is_some_and(|(s, _)| s.stopped.is_some()) {
            run.control.paused = false;
            run.control.pause_requested = false;
        }
        return Ok(Stepped::On);
    }
    if run.control.paused {
        // A halt (a pause, a breakpoint, the end of a step, a failure held) of a run whose clock
        // is real lets the watches go on sampling: the engine waits for their next instant
        // (design 8). A simulated run's halt stops its virtual clock (FX-HALTCLK): no instant
        // comes, so the engine asks for no wait and the run rests until a person continues or
        // stops it. The watches then sample on from the instant it halted at.
        if !cx.simulated() {
            let found = candidates(&walk.watches, None);
            if !found.is_empty() {
                wait_for(run, &found, None, out)?;
            }
        }
        return Ok(Stepped::On);
    }
    let file = walk.file;
    let scopes = cx.script()?.plan().scopes();
    let Walk {
        at,
        watches,
        handles,
        suite,
        ..
    } = walk;
    match at {
        FileAt::Begin => {
            if *suite == SuiteAt::Before {
                return suite_begin(cx, walk, run.now, out);
            }
            if let SuiteAt::Files { failed: true, .. } = suite {
                // The suite's setup failed: each selected test is 오류(묶음 준비 실패), the files'
                // setups and teardowns do not run, and the suite's teardown follows (ADR 0058).
                suite_setup_failed(cx, file, run.now, out)?;
                return suite_end(cx, walk, run.now, out);
            }
            let stopped = matches!(suite, SuiteAt::Files { stopped: true, .. });
            let Some(scope) = scopes.get(file).filter(|_| !stopped) else {
                return match suite {
                    SuiteAt::Files { .. } => suite_end(cx, walk, run.now, out),
                    _ => Ok(Stepped::Over),
                };
            };
            let chosen = chosen(cx.script()?, file);
            if chosen.is_empty() {
                // S4 of section 16.9: a file without a selected test runs nothing.
                walk.file += 1;
                return Ok(Stepped::On);
            }
            let plan = cx.script()?.plan();
            let skipped = chosen.iter().all(|test| {
                plan.tests()
                    .get(*test)
                    .is_some_and(|test| test.skip.is_some())
            });
            match first_step(&scope.setup, ScopeSeg::Setup).filter(|_| !skipped) {
                Some(step) => {
                    enter(out, cx, step, ScopeKind::FileSetup, None, None, run.now);
                    *at = FileAt::Setup(Section::new(Part::FileSetup, Root::FileSetup(file)));
                }
                None => {
                    *at = FileAt::Tests(Tests {
                        chosen,
                        next: 0,
                        failed: false,
                        skipped,
                        test: None,
                    });
                }
            }
            Ok(Stepped::On)
        }
        FileAt::Setup(section) => {
            let ctx = Ctx {
                part: Part::FileSetup,
                on_fail: OnFail::Stop,
                live: false,
                owner: Owner::File(file),
                test: None,
            };
            if part_step(run, cx, section, ctx, watches, handles, out)? {
                return mismatched(&mut run.control, cx, walk, run.now, out);
            }
            if !section.frames.is_empty() {
                return Ok(Stepped::On);
            }
            // A file setup a person's stop cut did not fail: its tests are unrun (FX-STOP).
            let failed = section.stopped.is_some_and(|stop| stop != Stop::Person);
            let scope = scopes.get(file).ok_or_else(lost_place)?;
            let step = first_step(&scope.setup, ScopeSeg::Setup).ok_or_else(lost_place)?;
            let flow = if section.stopped.is_some() {
                Flow::StoppedOnError
            } else {
                Flow::RanToEnd
            };
            leave(out, step, ScopeKind::FileSetup, flow, run.now, cx.clock());
            *at = FileAt::Tests(Tests {
                chosen: chosen(cx.script()?, file),
                next: 0,
                failed,
                skipped: false,
                test: None,
            });
            Ok(Stepped::On)
        }
        FileAt::Tests(tests) => {
            if let Some(test) = &mut tests.test {
                let index = test.test;
                match test_step(run, cx, test, watches, handles, out)? {
                    TestStepped::On => {}
                    TestStepped::Left => {
                        tests.test = None;
                        tests.next += 1;
                        // A run suite's stop policy reads the test that ended (ADR 0058).
                        return suite_policy(run, cx, walk, index, out);
                    }
                    TestStepped::Mismatch => {
                        return mismatched(&mut run.control, cx, walk, run.now, out);
                    }
                }
                return Ok(Stepped::On);
            }
            let Some(&index) = tests.chosen.get(tests.next) else {
                let scope = scopes.get(file).ok_or_else(lost_place)?;
                if tests.skipped {
                    walk.file += 1;
                    walk.at = FileAt::Begin;
                    return Ok(Stepped::On);
                }
                match first_step(&scope.teardown, ScopeSeg::Teardown) {
                    Some(step) => {
                        enter(out, cx, step, ScopeKind::FileTeardown, None, None, run.now);
                        walk.at = FileAt::Teardown(Section::new(
                            Part::FileTeardown,
                            Root::FileTeardown(file),
                        ));
                    }
                    // A file without a teardown releases what its scope holds where its
                    // teardown would stand, outside any open scope (S2-C decision 47's C1, which
                    // corrects decision 41 item 3 (a)).
                    None => match first_step(&scope.setup, ScopeSeg::Setup) {
                        Some(step) => {
                            walk.at = FileAt::Release(
                                Releasing {
                                    owner: Owner::File(file),
                                    step,
                                    action: None,
                                    attempted: Vec::new(),
                                },
                                false,
                            );
                        }
                        None => {
                            walk.file += 1;
                            walk.at = FileAt::Begin;
                        }
                    },
                }
                return Ok(Stepped::On);
            };
            let plan = cx.script()?.plan();
            let test = plan.tests().get(index).ok_or_else(lost_place)?;
            if let Some(reason) = test.skip {
                // S4: a skipped test runs nothing, not even its setup. Its verdict is decided:
                // a run suite's stop policy reads it, as every test's (ADR 0058, J143).
                not_run(out, cx, test, Flow::Skipped, Some(reason), run.now);
                tests.next += 1;
                return suite_policy(run, cx, walk, index, out);
            } else if tests.failed {
                // S3: the file setup failed: the test is 오류(파일 준비 실패), a verdict a run
                // suite's stop policy reads (ADR 0058, J143).
                not_run(out, cx, test, Flow::FileSetupFailed, None, run.now);
                tests.next += 1;
                return suite_policy(run, cx, walk, index, out);
            } else {
                tests.test = Some(TestRun {
                    test: index,
                    at: TestAt::Enter,
                    stop: None,
                });
            }
            Ok(Stepped::On)
        }
        FileAt::Teardown(section) => {
            let ctx = Ctx {
                part: Part::FileTeardown,
                on_fail: OnFail::Stop,
                live: false,
                owner: Owner::File(file),
                test: None,
            };
            if part_step(run, cx, section, ctx, watches, handles, out)? {
                return mismatched(&mut run.control, cx, walk, run.now, out);
            }
            if !section.frames.is_empty() {
                return Ok(Stepped::On);
            }
            let scope = scopes.get(file).ok_or_else(lost_place)?;
            let step = first_step(&scope.teardown, ScopeSeg::Teardown).ok_or_else(lost_place)?;
            *at = FileAt::Release(
                Releasing {
                    owner: Owner::File(file),
                    step,
                    action: None,
                    attempted: Vec::new(),
                },
                true,
            );
            Ok(Stepped::On)
        }
        FileAt::Release(releasing, inside) => {
            match release_step(run, cx, releasing, handles, out)? {
                Released::On => return Ok(Stepped::On),
                Released::Mismatch => return mismatched(&mut run.control, cx, walk, run.now, out),
                Released::Over => {}
            }
            if *inside {
                let step = releasing.step.clone();
                leave(
                    out,
                    step,
                    ScopeKind::FileTeardown,
                    Flow::RanToEnd,
                    run.now,
                    cx.clock(),
                );
            }
            walk.file += 1;
            walk.at = FileAt::Begin;
            Ok(Stepped::On)
        }
        FileAt::SuiteSetup(section) => {
            let ctx = Ctx {
                part: Part::FileSetup,
                on_fail: OnFail::Stop,
                live: false,
                owner: Owner::Suite,
                test: None,
            };
            if part_step(run, cx, section, ctx, watches, handles, out)? {
                return mismatched(&mut run.control, cx, walk, run.now, out);
            }
            if !section.frames.is_empty() {
                return Ok(Stepped::On);
            }
            // A suite setup a person's stop cut did not fail: its tests are unrun (FX-STOP).
            let failed = section.stopped.is_some_and(|stop| stop != Stop::Person);
            let flow = if section.stopped.is_some() {
                Flow::StoppedOnError
            } else {
                Flow::RanToEnd
            };
            let suite_scope = cx.script()?.plan().suite().ok_or_else(lost_place)?;
            let step = suite_step(suite_scope, ScopeSeg::Setup).ok_or_else(lost_place)?;
            leave(out, step, ScopeKind::SuiteSetup, flow, run.now, cx.clock());
            *suite = SuiteAt::Files {
                failed,
                stopped: false,
            };
            *at = FileAt::Begin;
            Ok(Stepped::On)
        }
        FileAt::SuiteTeardown(section) => {
            let ctx = Ctx {
                part: Part::FileTeardown,
                on_fail: OnFail::Stop,
                live: false,
                owner: Owner::Suite,
                test: None,
            };
            if part_step(run, cx, section, ctx, watches, handles, out)? {
                return mismatched(&mut run.control, cx, walk, run.now, out);
            }
            if !section.frames.is_empty() {
                return Ok(Stepped::On);
            }
            let suite_scope = cx.script()?.plan().suite().ok_or_else(lost_place)?;
            let step = suite_step(suite_scope, ScopeSeg::Teardown).ok_or_else(lost_place)?;
            *at = FileAt::SuiteRelease(
                Releasing {
                    owner: Owner::Suite,
                    step,
                    action: None,
                    attempted: Vec::new(),
                },
                true,
            );
            Ok(Stepped::On)
        }
        FileAt::SuiteRelease(releasing, inside) => {
            match release_step(run, cx, releasing, handles, out)? {
                Released::On => return Ok(Stepped::On),
                Released::Mismatch => return mismatched(&mut run.control, cx, walk, run.now, out),
                Released::Over => {}
            }
            // What the suite's scope still held was released by the engine (엔진이 해제, H2).
            if *inside {
                let step = releasing.step.clone();
                leave(
                    out,
                    step,
                    ScopeKind::SuiteTeardown,
                    Flow::RanToEnd,
                    run.now,
                    cx.clock(),
                );
            }
            walk.at = FileAt::Begin;
            Ok(Stepped::Over)
        }
    }
}

/// The first step of a walk (ADR 0058): a run suite's scope runs when the plan is a suite's and
/// a selected test of it runs ([`hbs_plan::Plan::suite_runs`]). Its `setup` is entered before
/// the first file's; a suite without one goes to its files at once.
fn suite_begin(
    cx: &Context,
    walk: &mut Walk,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<Stepped, EngineError> {
    let script = cx.script()?;
    let Some(suite) = script.plan().suite_runs(script.selected()) else {
        walk.suite = SuiteAt::None;
        return Ok(Stepped::On);
    };
    match suite_step(suite, ScopeSeg::Setup) {
        Some(step) => {
            enter(out, cx, step, ScopeKind::SuiteSetup, None, None, now);
            walk.at = FileAt::SuiteSetup(Section::new(Part::FileSetup, Root::SuiteSetup));
            // The files wait for the setup's end (`FileAt::SuiteSetup`).
            walk.suite = SuiteAt::Files {
                failed: false,
                stopped: false,
            };
        }
        None => {
            walk.suite = SuiteAt::Files {
                failed: false,
                stopped: false,
            };
        }
    }
    Ok(Stepped::On)
}

/// The end of a run suite's files (ADR 0058): its `teardown` after the last file's (also after a
/// failed setup, a stop of its policy or a person's first stop), then the releases of what its
/// scope still holds, inside the teardown's scope; a suite without a teardown releases where
/// the teardown would stand, outside any scope, as a file without one does. Then the walk is
/// over.
fn suite_end(
    cx: &Context,
    walk: &mut Walk,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<Stepped, EngineError> {
    let suite = cx.script()?.plan().suite().ok_or_else(lost_place)?;
    walk.suite = SuiteAt::Over;
    walk.file = cx.script()?.plan().scopes().len();
    match suite_step(suite, ScopeSeg::Teardown) {
        Some(step) => {
            enter(out, cx, step, ScopeKind::SuiteTeardown, None, None, now);
            walk.at = FileAt::SuiteTeardown(Section::new(Part::FileTeardown, Root::SuiteTeardown));
        }
        None => match suite_step(suite, ScopeSeg::Setup) {
            Some(step) => {
                walk.at = FileAt::SuiteRelease(
                    Releasing {
                        owner: Owner::Suite,
                        step,
                        action: None,
                        attempted: Vec::new(),
                    },
                    false,
                );
            }
            None => {
                walk.at = FileAt::Begin;
                return Ok(Stepped::Over);
            }
        },
    }
    Ok(Stepped::On)
}

/// The selected tests of the files from `first` on after a run suite's failed setup (ADR 0058):
/// each 오류(묶음 준비 실패), its `enter` and `leave` `suite_setup_failed`, a skipped one
/// `skipped` as ever. Their files' setups and teardowns do not run.
fn suite_setup_failed(
    cx: &Context,
    first: usize,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let script = cx.script()?;
    let plan = script.plan();
    for file in first..plan.scopes().len() {
        for index in chosen(script, file) {
            let test = plan.tests().get(index).ok_or_else(lost_place)?;
            match test.skip {
                Some(reason) => not_run(out, cx, test, Flow::Skipped, Some(reason), now),
                None => not_run(out, cx, test, Flow::SuiteSetupFailed, None, now),
            }
        }
    }
    Ok(())
}

/// A run suite's stop policy after a test whose verdict is decided (ADR 0058, `hbs_engine.md`
/// 「실행 묶음」, judgment J143): one that ran, and one the walk wrote `enter` and `leave` for
/// (오류(파일 준비 실패), a skipped one). The test's verdict, folded from its lines by the
/// record's rules, is put against the suite's `stop_on` (`hbs_schema::StopOn::stops`). When a
/// word stops it: the `suite_stop` line right after the test's `leave`, then a `not_run` line
/// `suite_stopped` for each selected test not entered yet ([`unrun`]); the file's teardown and
/// the suite's teardown still run. No clock is read.
///
/// The policy stops the suite once, and not after its failed setup (every selected test is that
/// failure's, ADR 0058 decision 2). An end of the run that came before (a person's stop, a lost
/// control in a cleanup, a lost port: every end the run accepted is [`Control::unrun`]) wins:
/// its rules say what is left. The fold is then no longer needed and is dropped.
///
/// [`Control::unrun`]: crate::control::Control
fn suite_policy(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    test: usize,
    out: &mut Vec<Effect>,
) -> Result<Stepped, EngineError> {
    let plan = cx.script()?.plan();
    let Some(suite) = plan.suite().filter(|suite| !suite.stop_on.is_empty()) else {
        return Ok(Stepped::On);
    };
    let open = SuiteAt::Files {
        failed: false,
        stopped: false,
    };
    if walk.suite != open || run.control.unrun.is_some() {
        run.suite_fold = None;
        return Ok(Stepped::On);
    }
    // A fold that cannot give the verdict ends the run as an error (`Run::suite_fault`).
    let Some(verdict) = run.suite_verdict(out) else {
        return Ok(Stepped::On);
    };
    if !suite.stop_on.iter().any(|word| word.stops(&verdict)) {
        return Ok(Stepped::On);
    }
    run.suite_fold = None;
    let planned = plan.tests().get(test).ok_or_else(lost_place)?;
    record(
        out,
        EventBody::SuiteStop(SuiteStopEvent {
            step: planned.step.clone(),
            verdict: verdict.kind(),
            at: run.now,
            clock: cx.clock(),
        }),
    );
    unrun(walk, cx, run.now, NotRunReason::SuiteStopped, out)?;
    walk.unrun_said = true;
    if let FileAt::Tests(tests) = &mut walk.at {
        tests.next = tests.chosen.len();
    }
    walk.suite = SuiteAt::Files {
        failed: false,
        stopped: true,
    };
    Ok(Stepped::On)
}

/// An identity mismatch stopped the run (section 16.11 step 7): the open scopes are left,
/// innermost first, with `stopped_on_error`, and nothing else of the plan runs: each selected
/// test not entered yet is unrun for the run's end (FX-ENG4): the mismatch, or the end that came
/// before it (a person's first stop whose cleanup the mismatch cut). The mismatch is said by its
/// `run_end` line where it found the walk, before the scopes are left (FX-END; a later end too,
/// FX-ENG5), and the judging lines it cut are not evaluated for it ([`leave_all`]).
fn mismatched(
    control: &mut crate::control::Control,
    cx: &Context,
    walk: &mut Walk,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<Stepped, EngineError> {
    let end = NotRunReason::IdentityMismatch;
    let first = control.end(end, now);
    // The walk is under way here: the mismatch cuts what is left of it.
    crate::control::say_end(control, Some(walk), true, cx, out)?;
    leave_all(
        walk,
        cx,
        Flow::StoppedOnError,
        Some(end),
        control.cutting,
        now,
        out,
    )?;
    unrun(walk, cx, now, first, out)?;
    walk.unrun_said = true;
    walk.file = usize::MAX;
    walk.at = FileAt::Begin;
    Ok(Stepped::Over)
}

/// The selected tests the run's end leaves unrun, from where the walk stands (record version 2,
/// FX-STOP, FR judgment D-1, widened to every end by FX-ENG4): the tests of the current file
/// not entered yet, then every selected test of the later files, each a `not_run` line with the
/// end's reason (a person's stop, a "make safe", a lost control or port, ...). A test a `duts`
/// or `needs` line skips is skipped as ever (its `enter` and `leave`): the end is not why it
/// does not run. The tests of a file whose setup failed are that file's (the walk, or
/// [`leave_all`], says them `file_setup_failed`); a later file's are unrun. A run suite's stop
/// is the one exception: it stands after the first test it read, so the rest of that file is
/// unrun with it. The tests of a run suite whose setup failed are that failure's
/// ([`suite_setup_failed`]).
pub(crate) fn unrun(
    walk: &Walk,
    cx: &Context,
    now: Nanos,
    reason: hbs_record::NotRunReason,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    if walk.unrun_said {
        return Ok(());
    }
    let script = cx.script()?;
    let plan = script.plan();
    // The tests of a run suite whose setup failed are that failure's (ADR 0058), whatever end
    // comes after it (F1 of the SUITE-N1 review, judgment J143): each selected test not written
    // yet is 오류(묶음 준비 실패), as a file's tests are its failed setup's (FX-STOP). The walk
    // stands between files then: those from `walk.file` on are not written yet.
    if matches!(walk.suite, SuiteAt::Files { failed: true, .. }) {
        return suite_setup_failed(cx, walk.file, now, out);
    }
    let (first, from) = match &walk.at {
        FileAt::Setup(section) if cut_setup_failed(section, Some(reason)) => {
            (walk.file.saturating_add(1), 0)
        }
        FileAt::SuiteSetup(section) if cut_setup_failed(section, Some(reason)) => {
            (plan.scopes().len(), 0)
        }
        FileAt::Begin | FileAt::Setup(_) | FileAt::SuiteSetup(_) => (walk.file, 0),
        FileAt::SuiteTeardown(_) | FileAt::SuiteRelease(..) => (plan.scopes().len(), 0),
        // A run suite's stop after a test of a file whose setup failed (ADR 0058, J143) leaves
        // the rest of that file unentered too: no test is entered after the `suite_stop` line
        // (the record's rule), so they are unrun `suite_stopped` with the later files' tests.
        FileAt::Tests(tests) if tests.failed && reason != NotRunReason::SuiteStopped => {
            (walk.file.saturating_add(1), 0)
        }
        FileAt::Tests(tests) => (
            walk.file,
            tests.next.saturating_add(usize::from(tests.test.is_some())),
        ),
        FileAt::Teardown(_) | FileAt::Release(..) => (walk.file.saturating_add(1), 0),
    };
    for file in first..plan.scopes().len() {
        let skip = if file == walk.file { from } else { 0 };
        for index in chosen(script, file).into_iter().skip(skip) {
            let test = plan.tests().get(index).ok_or_else(lost_place)?;
            match test.skip {
                Some(reason) => not_run(out, cx, test, Flow::Skipped, Some(reason), now),
                None => record(
                    out,
                    EventBody::NotRun(hbs_record::NotRunEvent {
                        step: test.step.clone(),
                        title: test.title.clone(),
                        reason,
                    }),
                ),
            }
        }
    }
    Ok(())
}

/// Where a person's stop finds the run (record version 2): the node of a setup, a body or a
/// teardown under way, or the test whose watches are being armed (the stop cuts it before its
/// body). Nothing between parts, while a test's watches close after its body, or during a
/// release: the stop cuts nothing there that the record could place.
pub(crate) fn stop_step(walk: &Walk, cx: &Context) -> Result<Option<StepRef>, EngineError> {
    match &walk.at {
        FileAt::Release(..) | FileAt::SuiteRelease(..) => Ok(None),
        FileAt::Tests(Tests {
            test: Some(test), ..
        }) if matches!(test.at, TestAt::Release(_) | TestAt::Disarm(_)) => Ok(None),
        _ => control_loss_step(walk, cx),
    }
}

/// The selected tests of a file scope, in plan order.
fn chosen(script: &hbs_plan::RunnablePlan, file: usize) -> Vec<usize> {
    let selected = script.selected();
    script
        .plan()
        .scopes()
        .get(file)
        .map(|scope| {
            scope
                .tests
                .clone()
                .filter(|test| selected.contains(test))
                .collect()
        })
        .unwrap_or_default()
}

/// The `enter` and `leave` of a test that does not run (S3, S4).
fn not_run(
    out: &mut Vec<Effect>,
    cx: &Context,
    test: &PlanTest,
    flow: Flow,
    reason: Option<SkipReason>,
    now: Nanos,
) {
    enter(
        out,
        cx,
        test.step.clone(),
        ScopeKind::Test,
        Some(test.title.clone()),
        None,
        now,
    );
    record(
        out,
        EventBody::Leave(Leave {
            step: test.step.clone(),
            scope: ScopeKind::Test,
            flow,
            at: now,
            clock: cx.clock(),
            reason,
        }),
    );
}

enum TestStepped {
    On,
    Left,
    Mismatch,
}

fn test_step(
    run: &mut Run,
    cx: &Context,
    test: &mut TestRun,
    watches: &mut Vec<Watcher>,
    handles: &mut Vec<(SlotId, HandleState)>,
    out: &mut Vec<Effect>,
) -> Result<TestStepped, EngineError> {
    let plan = cx.script()?.plan();
    let planned = plan.tests().get(test.test).ok_or_else(lost_place)?;
    let ctx = |part| Ctx {
        part,
        on_fail: planned.on_fail,
        live: cx.live(),
        owner: Owner::Test(test.test),
        test: Some(test.test),
    };
    match &mut test.at {
        TestAt::Enter => {
            enter(
                out,
                cx,
                planned.step.clone(),
                ScopeKind::Test,
                Some(planned.title.clone()),
                None,
                run.now,
            );
            test.at = TestAt::Setup(Section::new(Part::Setup, Root::Setup(test.test)));
        }
        TestAt::Setup(section) => {
            if part_step(run, cx, section, ctx(Part::Setup), watches, handles, out)? {
                return Ok(TestStepped::Mismatch);
            }
            if section.frames.is_empty() {
                if section.stopped.is_some() {
                    // A setup that stops leaves the test `stopped_on_error`, whatever stopped it.
                    // Whether the test erred is its lines' (a person line without an answer
                    // failed nothing: its test is 판정 불가, FX-ASK1).
                    test.stop = Some(Stop::Error);
                    test.at =
                        TestAt::Teardown(Section::new(Part::Teardown, Root::Teardown(test.test)));
                } else {
                    test.at = TestAt::Arm;
                }
            }
        }
        TestAt::Arm => {
            let lines = watch_lines(run, cx, planned)?;
            if lines.is_empty() {
                let (armed, _) = arm(run, cx, planned, Vec::new(), out)?;
                *watches = armed;
                test.at = TestAt::Body(Section::new(Part::Body, Root::Body(test.test)));
            } else {
                test.at = TestAt::Arming(Box::new(Arming::new(lines)));
            }
        }
        TestAt::Arming(arming) => {
            if arming_step(run, cx, arming, out)? {
                return Ok(TestStepped::On);
            }
            let lines = std::mem::take(&mut arming.lines);
            let (armed, decided) = arm(run, cx, planned, lines, out)?;
            *watches = armed;
            let mut body = Section::new(Part::Body, Root::Body(test.test));
            // A watch an item decided while the barriers were outstanding is decided before
            // the body: a violation (or an error) stops the body before its first node, which
            // then does not run (T2); an unarmed watch's inconclusive stops nothing (E2).
            for (judged, step) in decided {
                note_stop(&mut body, ctx(Part::Body), judged, step, true, run.now);
            }
            test.at = TestAt::Body(body);
        }
        TestAt::Body(section) => {
            if part_step(run, cx, section, ctx(Part::Body), watches, handles, out)? {
                return Ok(TestStepped::Mismatch);
            }
            if section.frames.is_empty() {
                if test.stop.is_none() {
                    test.stop = section.stopped;
                }
                // The watches are disarmed before the teardown (T1, T3): each closes at now.
                for watch in watches.iter_mut() {
                    match watch {
                        Watcher::Polled(polled) if !polled.line.decided() => {
                            if let Some(judged) = polled.line.close(run.now) {
                                verdict(out, cx, polled.step.clone(), polled.mode, judged);
                            }
                        }
                        Watcher::Event(line) => line.close(run.now),
                        Watcher::Polled(_) => {}
                    }
                }
                test.at = TestAt::Disarm(Closing::default());
            }
        }
        TestAt::Disarm(closing) => {
            // The closing samples are served by `serve`; then the closing barriers (T3).
            if !watches
                .iter()
                .filter_map(Watcher::polled)
                .all(|polled| polled.line.decided())
            {
                wait_for(run, &candidates(watches, None), None, out)?;
                return Ok(TestStepped::On);
            }
            let needs = closing
                .needs
                .get_or_insert_with(|| closing_needs(run, watches));
            if let Some((index, step)) = needs.get(closing.next).cloned() {
                mark(run, index, step, out)?;
                return Ok(TestStepped::On);
            }
            for watch in watches.iter_mut() {
                let Watcher::Event(line) = watch else {
                    continue;
                };
                let watermark = line
                    .stream
                    .and_then(|index| run.streams.get(index))
                    .and_then(|subscription| subscription.watermark);
                if let Some(outcome) = line.at_end(watermark) {
                    // A watch judged while disarming stops nothing.
                    outcome_lines(run, cx, line, outcome, out)?;
                }
            }
            watches.clear();
            test.at = TestAt::Teardown(Section::new(Part::Teardown, Root::Teardown(test.test)));
        }
        TestAt::Teardown(section) => {
            if part_step(run, cx, section, ctx(Part::Teardown), watches, handles, out)? {
                return Ok(TestStepped::Mismatch);
            }
            if section.frames.is_empty() {
                test.at = TestAt::Release(Releasing {
                    owner: Owner::Test(test.test),
                    step: planned.step.clone(),
                    action: None,
                    attempted: Vec::new(),
                });
            }
        }
        TestAt::Release(releasing) => match release_step(run, cx, releasing, handles, out)? {
            Released::On => {}
            Released::Over => test.at = TestAt::Leave,
            Released::Mismatch => return Ok(TestStepped::Mismatch),
        },
        TestAt::Leave => {
            let flow = match test.stop {
                None | Some(Stop::StepFailure) => Flow::RanToEnd,
                Some(Stop::Failure) => Flow::StoppedOnFail,
                Some(Stop::Error | Stop::Person | Stop::Unanswered(_)) => Flow::StoppedOnError,
                Some(Stop::Watch) => Flow::StoppedOnWatch,
            };
            leave(
                out,
                planned.step.clone(),
                ScopeKind::Test,
                flow,
                run.now,
                cx.clock(),
            );
            return Ok(TestStepped::Left);
        }
    }
    Ok(TestStepped::On)
}

/// The event watches of a test (T1), each at `(0, its index)`, to be armed after its setup.
fn watch_lines(run: &Run, cx: &Context, planned: &PlanTest) -> Result<Vec<EventLine>, EngineError> {
    let mut lines = Vec::new();
    for (index, observer) in planned.watches.iter().enumerate() {
        // A handle read is a level.
        let ObservedSource::Reading(reading) = &observer.observation.source else {
            continue;
        };
        if reading.class != ReadingClass::Event {
            continue;
        }
        let notes = if observer.stimulus_unconfirmed {
            vec![VerdictNote::StimulusUnconfirmed]
        } else {
            Vec::new()
        };
        let line = event_line(
            run,
            cx,
            Shape {
                step: observer.step.clone(),
                mode: Mode::WatchNever,
                kind: EventKind::Never,
                place: (0, index),
                slot: None,
                notes,
            },
            reading,
            Some(&observer.observation.test),
        )?;
        if line.unfilled.is_some() {
            return Err(lost_place());
        }
        lines.push(line);
    }
    Ok(lines)
}

/// The closing barriers of the event watches still undecided (T3): one per stream whose
/// subscription is `done`, in line order of its first watch, with the step of that watch.
fn closing_needs(run: &Run, watches: &[Watcher]) -> Vec<(usize, StepRef)> {
    let mut needs: Vec<(usize, StepRef)> = Vec::new();
    for watch in watches {
        let Watcher::Event(line) = watch else {
            continue;
        };
        let Some(index) = line.stream else {
            continue;
        };
        let live = run.streams.get(index).is_some_and(Subscription::done);
        if !line.decided() && live && !needs.iter().any(|(known, _)| *known == index) {
            needs.push((index, line.step.clone()));
        }
    }
    needs
}

/// The test's `watch` lines armed after its setup (T1): a level watch samples now and every
/// poll period after; an event watch, its barrier answered (`lines`), judges from now on. Gives
/// the verdicts of the event watches decided as they were armed: unarmed (E2), or by an item
/// that came after its barrier, before the arming ended.
fn arm(
    run: &mut Run,
    cx: &Context,
    planned: &PlanTest,
    mut lines: Vec<EventLine>,
    out: &mut Vec<Effect>,
) -> Result<(Vec<Watcher>, ObserverVerdicts), EngineError> {
    let mut watches = Vec::new();
    let mut decided = Vec::new();
    for (index, observer) in planned.watches.iter().enumerate() {
        let event = matches!(&observer.observation.source, ObservedSource::Reading(reading) if reading.class == ReadingClass::Event);
        if event {
            let at = lines
                .iter()
                .position(|line| line.place == (0, index))
                .ok_or_else(lost_place)?;
            let mut line = lines.remove(at);
            let watermark = watermark_of(run, line.stream);
            let span = Span {
                start: run.now,
                end: Nanos(u64::MAX),
            };
            if let Some(outcome) = line.open(span, watermark)
                && let Some(judged) = outcome_lines(run, cx, &mut line, outcome, out)?
            {
                decided.push((judged, line.step.clone()));
            }
            watches.push(Watcher::Event(Box::new(line)));
            continue;
        }
        let (test, weak) = value::resolve_test(&observer.observation.test, &run.slots)
            .map_err(|_| lost_place())?;
        let level = Level::of(cx, &observer.observation.source)?;
        let (args, _) = value::resolve_args(&level.args, &run.slots).map_err(|_| lost_place())?;
        let (kind, mode) = match observer.mode {
            ObserveMode::Never => (Kind::Never, Mode::WatchNever),
            _ => (Kind::Always, Mode::WatchAlways),
        };
        let span = Span {
            start: run.now,
            end: Nanos(u64::MAX),
        };
        watches.push(Watcher::Polled(Box::new(Polled {
            step: observer.step.clone(),
            mode,
            cause: ReadCause::Watch,
            line: level.line(cx, kind, span, run.now)?,
            role: level.role,
            reading: level.reading,
            field: level.field,
            args,
            test,
            weak: operand_ground(weak, &run.slots, &observer.observation.test),
            not_known: level.not_known,
            handle: level.handle,
            slot: None,
            deferred: false,
            kept: None,
        })));
    }
    Ok((watches, decided))
}

/// The watermark of a subscription (B16), when the line has one.
fn watermark_of(run: &Run, stream: Option<usize>) -> Option<Nanos> {
    stream
        .and_then(|index| run.streams.get(index))
        .and_then(|subscription| subscription.watermark)
}

/// What an event line's judging writes: its verdict line, and the slot of a `let` that got no
/// value; or the `let` line and its slot (X2); or the verdict lines of an ordered expectation
/// (ADR 0067). Gives the verdict that may stop the part when it wrote one: of an ordered
/// expectation the first error, else the first fail, else the first other verdict. A line of a
/// step's slot keeps its verdicts for the slot's end and gives none (a `let` still names its
/// value at once).
fn outcome_lines(
    run: &mut Run,
    cx: &Context,
    line: &mut EventLine,
    outcome: Outcome,
    out: &mut Vec<Effect>,
) -> Result<Option<Verdict>, EngineError> {
    if line.deferred && !matches!(outcome, Outcome::Valued(_)) {
        if let (Outcome::Judged(judged), Some(slot)) = (&outcome, line.slot) {
            let why = if judged.verdict == Verdict::Error {
                Unfilled::Errored
            } else {
                Unfilled::Failed
            };
            run.slots.set(slot, Slot::Missing(why));
        }
        line.kept = Some(outcome);
        return Ok(None);
    }
    match outcome {
        Outcome::Ordered(lines) => {
            let deciding = lines
                .iter()
                .map(|(_, judged)| judged.verdict)
                .min_by_key(|verdict| match verdict {
                    Verdict::Error => 0,
                    Verdict::Fail => 1,
                    Verdict::Pass => 3,
                    _ => 2,
                });
            for (step, judged) in lines {
                verdict(out, cx, step, Mode::Expect, judged);
            }
            Ok(deciding)
        }
        Outcome::Judged(judged) => {
            let verdict_of = judged.verdict;
            verdict(out, cx, line.step.clone(), line.mode, judged);
            if let Some(slot) = line.slot {
                let why = if verdict_of == Verdict::Error {
                    Unfilled::Errored
                } else {
                    Unfilled::Failed
                };
                run.slots.set(slot, Slot::Missing(why));
            }
            Ok(Some(verdict_of))
        }
        Outcome::Valued(valued) => {
            let slot = line.slot.ok_or_else(lost_place)?;
            let_line(
                run,
                cx,
                &line.step,
                slot,
                &line.role,
                &line.reading,
                valued,
                out,
            )?;
            Ok(None)
        }
    }
}

/// The `let` line of a value a `let` in a window got, and its slot (X2).
#[expect(
    clippy::too_many_arguments,
    reason = "the members of one `let` line; a struct for two callers adds nothing"
)]
fn let_line(
    run: &mut Run,
    cx: &Context,
    step: &StepRef,
    slot: SlotId,
    role: &Name,
    reading: &Name,
    valued: Valued,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    record(
        out,
        EventBody::Let(LetEvent {
            step: step.clone(),
            name: slot_name(cx, slot)?,
            source: LetSource::Reading {
                role: role.clone(),
                reading: reading.clone(),
            },
            value: valued.value.clone().into(),
            origin: Some(valued.origin),
            computed_from: None,
            evidence: Some(valued.evidence),
            clock: Some(cx.clock()),
        }),
    );
    run.slots.set(
        slot,
        Slot::Filled(Filled {
            value: valued.value,
            origin: Some(valued.origin),
            not_known: valued.not_known,
            inputs: None,
            lost: valued.lost,
        }),
    );
    Ok(())
}

/// What a decided line stops in its part (section 5.5, T2): a fail or an inconclusive of a
/// window line waits for the reads of its instant; an error and a `watch` violation stop at
/// once, when the exchange outstanding is answered, with the stop that waited before them
/// ([`first_stop`]). Once a stop at once came, a later stop that would wait is not kept: the
/// first one is the part's stop.
fn note_stop(
    section: &mut Section,
    ctx: Ctx,
    judged: Verdict,
    step: StepRef,
    watch: bool,
    instant: Nanos,
) {
    let Some(stop) = stop_of(ctx, judged, watch) else {
        return;
    };
    section.note_line(step.clone());
    if ctx.part.needs_pass() {
        section.setup_failure.get_or_insert_with(|| Box::new(step));
    }
    if watch || judged == Verdict::Error {
        if section.halt.is_none() {
            section.halt = Some(first_stop(section.stopping.take(), stop));
        }
    } else if section.halt.is_none() {
        section.stopping.get_or_insert((stop, instant));
    }
}

/// The stop of a part when `new` stops it at once while `waiting` waits for the reads of its
/// instant (section 5.5): the first stop of the body gives the flow and the reason of the lines
/// not evaluated ("이유는 먼저 온 실패를 따른다"), but a fail under `on fail continue` stops only
/// its step, so an error or a `watch` violation of the same instant stops the body (T2, design
/// 6.7 "오류와 watch 위반은 언제나 정리로 간다").
fn first_stop(waiting: Option<(Stop, Nanos)>, new: Stop) -> Stop {
    match waiting {
        Some((Stop::StepFailure, _)) | None => new,
        Some((earlier, _)) => earlier,
    }
}

/// Stops the part now with `new`, or with the stop that came before it: a stop a stream message
/// made at once while the exchange was outstanding came first (it is run with the answer), then
/// a stop that waits for the reads of its instant ([`first_stop`]). Either is spent: one stop
/// gives the flow, the reason of the lines not evaluated and the `leave` of every scope left.
/// `false` when the stop stopped nothing (a fail under `on fail continue` outside a step).
fn stop_now(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    new: Stop,
    current: Option<Vec<(StepRef, Mode)>>,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    if section.part.needs_pass() && section.setup_failure.is_none() {
        let frame = section.frames.last().ok_or_else(lost_place)?;
        let node = block(cx, &frame.path)?
            .get(frame.next)
            .ok_or_else(lost_place)?;
        section.setup_failure = Some(Box::new(rewrite(&node.step, &iters(&section.frames))));
    }
    let waiting = section.stopping.take();
    let stop = match section.halt.take() {
        Some(halt) => halt,
        None => first_stop(waiting, new),
    };
    // What noted this stop is spent with it (UXR-C4): a later stop of the part is its own.
    let StopNotes { lines, at } = section
        .stop_notes
        .take()
        .map(|notes| *notes)
        .unwrap_or_default();
    // An `operator` without an answer is no failure to pause at (FX-ASK1).
    if run.control.stops == 0
        && !section.part.goes_on()
        && !matches!(stop, Stop::Watch | Stop::Unanswered(_))
        && section.debug_failure.is_none()
        && let Some(debug) = &mut run.debug
        && debug.pause_on_failure
        && !run.control.paused
    {
        debug.change(crate::DebugPhase::AtFailure, run.now)?;
        // UXR-C4: what the halt shows of its cause. A failure (`on fail stop` and the step of
        // `on fail continue`) or an error (every stop of a setup is one); the line the engine
        // knows stopped it; the verdict lines that noted it.
        debug.failure = Some(crate::debug::FailureStop {
            cause: match stop {
                Stop::Failure | Stop::StepFailure => crate::StopCause::Failure,
                _ => crate::StopCause::Error,
            },
            step: at.or_else(|| lines.first().cloned()),
            lines,
        });
        run.control.pause_requested = true;
        section.debug_failure = Some(Box::new((stop, current)));
        return Ok(true);
    }
    run_stop(run, cx, section, ctx, stop, current, out)
}

/// The parts of an event line its place in the plan gives.
struct Shape {
    step: StepRef,
    mode: Mode,
    kind: EventKind,
    place: (usize, usize),
    slot: Option<SlotId>,
    notes: Vec<VerdictNote>,
}

/// The event line of an observation of the event `reading`, its values resolved now (X3): the
/// chosen field, the filter arguments with the fields they narrow (E4), the test and the origin
/// of an operand on a weak ground. A value that holds no name gives a line judged by that.
fn event_line(
    run: &Run,
    cx: &Context,
    shape: Shape,
    reading: &ObservedReading,
    test: Option<&PlanTestExpr>,
) -> Result<EventLine, EngineError> {
    let kind = cx.kind(&reading.role)?;
    let declared = kind
        .reading(&reading.reading)
        .ok_or_else(|| mismatch(&reading.role))?;
    let not_known = not_known_of(cx, &reading.role, &reading.reading, &reading.field)?;
    let resolved = match test {
        Some(test) => value::resolve_test(test, &run.slots)
            .map(|(resolved, weak)| (resolved, operand_ground(weak, &run.slots, test))),
        None => Ok((Test::Occurs, None)),
    }
    .and_then(|(test, weak)| {
        let (args, _) = value::resolve_args(&reading.args, &run.slots)?;
        Ok((test, weak, args))
    });
    let (resolved_test, weak, args, unfilled) = match resolved {
        Ok((test, weak, args)) => (test, weak, args, None),
        Err(why) => (Test::Occurs, None, Vec::new(), Some(why)),
    };
    // A derived reading's arguments are its extractor's inputs, not filters (section 3.1).
    // The fit held them: a pattern the extractor reads and a unit.
    let derive = match (&declared.derived, &unfilled) {
        (Some(_), None) => {
            Some(derive(kind, declared, &args).ok_or_else(|| mismatch(&reading.role))?)
        }
        _ => None,
    };
    let args = if declared.derived.is_some() {
        Vec::new()
    } else {
        args
    };
    let mut filters = Vec::with_capacity(args.len());
    for (name, value) in args {
        let field = declared
            .params
            .iter()
            .find(|param| param.name == name)
            .and_then(|param| param.filter.clone())
            .ok_or_else(|| mismatch(&reading.role))?;
        filters.push((field, value));
    }
    let line = EventLine::new(
        shape.step,
        shape.mode,
        shape.kind,
        reading.role.clone(),
        reading.reading.clone(),
        reading.field.clone(),
        filters,
        resolved_test,
        weak,
        not_known,
        shape.slot,
        shape.notes,
        shape.place,
    );
    let line = match derive {
        Some(derive) => line.derived(derive),
        None => line,
    };
    Ok(match unfilled {
        Some(why) => line.unfilled(why),
        None => line,
    })
}

/// How the line of the derived reading `declared` of `kind` takes its items (section 3.1): the
/// source the extractor reads (`hbs_catalog::extract::number_source`) and the line's inputs,
/// a pattern it reads and a unit. `None` when either is missing.
fn derive(
    kind: &hbs_catalog::DeviceType,
    declared: &hbs_catalog::Reading,
    args: &[(Name, Value)],
) -> Option<Derive> {
    use hbs_catalog::extract::{NumberPattern, PATTERN, UNIT, number_source};
    let source = number_source(kind, declared)?;
    let input = |wanted: &str| {
        args.iter()
            .find(|(name, _)| name.as_str() == wanted)
            .map(|(_, value)| value)
    };
    let Some(Value::Text(pattern)) = input(PATTERN) else {
        return None;
    };
    let Some(Value::Unit(unit)) = input(UNIT) else {
        return None;
    };
    Some(Derive {
        from: source.from.name.clone(),
        field: source.field.name.clone(),
        pattern: NumberPattern::parse(pattern).ok()?,
        unit: unit.clone(),
    })
}

/// The event lines of the windows of a node, each at its (window, entry), in line order.
fn event_lines(
    run: &Run,
    cx: &Context,
    windows: &[PlanWindow],
    iters: &[Iter],
) -> Result<Vec<EventLine>, EngineError> {
    let mut lines = Vec::new();
    for (w, window) in windows.iter().enumerate() {
        for (e, entry) in window.entries.iter().enumerate() {
            let (shape, reading, test) = match entry {
                WindowEntry::Observer(observer) => {
                    let ObservedSource::Reading(reading) = &observer.observation.source else {
                        continue;
                    };
                    if reading.class != ReadingClass::Event {
                        continue;
                    }
                    // `always` and `for D` on an event reading are plan errors (E9).
                    let kind = match (observer.mode, &observer.hold) {
                        (ObserveMode::Expect, None) => EventKind::Expect,
                        (ObserveMode::Never, None) => EventKind::Never,
                        _ => return Err(mismatch(&reading.role)),
                    };
                    let notes =
                        if observer.mode == ObserveMode::Never && observer.stimulus_unconfirmed {
                            vec![VerdictNote::StimulusUnconfirmed]
                        } else {
                            Vec::new()
                        };
                    let shape = Shape {
                        step: rewrite(&observer.step, iters),
                        mode: judge::window_mode(observer.mode),
                        kind,
                        place: (w, e),
                        slot: None,
                        notes,
                    };
                    (shape, reading, Some(&observer.observation.test))
                }
                WindowEntry::Let(planned) => {
                    let ObservedSource::Reading(reading) = &planned.reading else {
                        continue;
                    };
                    if reading.class != ReadingClass::Event {
                        continue;
                    }
                    let shape = Shape {
                        step: rewrite(&planned.step, iters),
                        mode: Mode::Let,
                        kind: EventKind::Let,
                        place: (w, e),
                        slot: Some(planned.slot),
                        notes: Vec::new(),
                    };
                    (shape, reading, None)
                }
                // An ordered expectation (ADR 0067): one event line for all its lines.
                WindowEntry::Ordered(ordered) => {
                    let line = slots::ordered_line(run, cx, ordered, (w, e), iters)?;
                    lines.push(if window.delay.is_none() {
                        line.counted_from_send()
                    } else {
                        line
                    });
                    continue;
                }
            };
            let line = event_line(run, cx, shape, reading, test)?;
            // Without a delay the window counts from the send instant of its action (design
            // 6.5); with one, from `d + D`, which is known only with the answer.
            lines.push(if window.delay.is_none() {
                line.counted_from_send()
            } else {
                line
            });
        }
    }
    Ok(lines)
}

/// Gives the host a subscription of `reading` of `role` (B3) and waits for its answer: `true`.
/// A subscription the guard refuses (a member of a group the opened endpoint did not report,
/// section 16.11 and decision 47's C5) is not asked for: its `subscribe` line says so, with no
/// time, the outcome `not_sent` and the refusal's spelling as the detail's kind and the group
/// as its text, and it stands as a subscription that did not end `done` (E2, H3): `false`.
fn subscribe(
    run: &mut Run,
    cx: &Context,
    role: &Name,
    reading: &Name,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let refused =
        match guard::subscription(&cx.ask(&run.opened, run.session.as_ref(), role)?, reading) {
            Ok(()) => None,
            Err(Refusal::Refused(error)) => {
                let text = match &error {
                    RefusalError::GroupNotOffered { group } => Some(group.as_str().to_owned()),
                    _ => None,
                };
                Some(Detail {
                    kind: error.as_str().to_owned(),
                    text,
                })
            }
            Err(Refusal::Undeclared) => return Err(mismatch(role)),
        };
    let mut subscription = Subscription::new(role.clone(), reading.clone());
    if let Some(detail) = &refused {
        subscription.answer(false, Some(detail.clone()));
    }
    run.streams.push(subscription);
    let stream = StreamRef(u32::try_from(run.streams.len()).map_err(|_| lost_place())?);
    if let Some(detail) = refused {
        record(
            out,
            EventBody::Subscribe(SubscribeEvent {
                stream,
                role: role.clone(),
                reading: reading.clone(),
                t: None,
                clock: None,
                outcome: LineOutcome::NotSent,
                detail: Some(detail),
            }),
        );
        return Ok(false);
    }
    out.push(Effect::Subscribe {
        stream,
        role: role.clone(),
        reading: reading.clone(),
    });
    run.pending = Pending::Subscribe {
        stream,
        sent: run.now,
    };
    Ok(true)
}

/// Gives the host a barrier on the subscription `index` (B11) for the line at `step`, and
/// waits for its answer.
fn mark(
    run: &mut Run,
    index: usize,
    step: StepRef,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let stream = StreamRef(u32::try_from(index + 1).map_err(|_| lost_place())?);
    out.push(Effect::Mark { stream });
    run.pending = Pending::Mark {
        stream,
        sent: run.now,
        step,
    };
    Ok(())
}

/// The subscription of `reading` of `role`, when the run has one (B4: one per stream).
fn find_stream(run: &Run, role: &Name, reading: &Name) -> Option<usize> {
    run.streams
        .iter()
        .position(|subscription| subscription.role == *role && subscription.reading == *reading)
}

/// The next exchange of an arming: a subscription, then a barrier. `false` when the arming is
/// over and every line is armed or knows why it is not (E2).
fn arming_step(
    run: &mut Run,
    cx: &Context,
    arming: &mut Arming,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    while !arming.marking {
        let Some((role, reading, _)) = arming.needs.get(arming.next).cloned() else {
            arming.marking = true;
            arming.next = 0;
            break;
        };
        let Some(index) = find_stream(run, &role, &reading) else {
            if subscribe(run, cx, &role, &reading, out)? {
                return Ok(true);
            }
            // The guard refused it: it stands now as not `done`, and the lines learn so.
            continue;
        };
        let subscription = run.streams.get(index).ok_or_else(lost_place)?;
        if matches!(subscription.state, Subscribed::Asked) {
            return Err(lost_place());
        }
        let done = subscription.done();
        for line in arming.lines.iter_mut().filter(|line| {
            line.unfilled.is_none() && line.role == role && *line.subscribes() == reading
        }) {
            line.subscribed(index, done);
        }
        arming.next += 1;
    }
    while let Some((role, reading, step)) = arming.needs.get(arming.next).cloned() {
        let index = find_stream(run, &role, &reading).ok_or_else(lost_place)?;
        if run.streams.get(index).is_some_and(Subscription::done) {
            mark(run, index, step, out)?;
            return Ok(true);
        }
        arming.next += 1;
    }
    Ok(false)
}

/// The ground of an operand of a test that makes the condition neither true nor false (X3, L5,
/// an aggregate that lost samples).
fn operand_ground(
    weak: bool,
    slots: &value::Slots,
    test: &hbs_plan::PlanTestExpr,
) -> Option<Ground> {
    if !weak {
        return None;
    }
    let values: Vec<&PlanValue> = match test {
        hbs_plan::PlanTestExpr::Compare { value, .. }
        | hbs_plan::PlanTestExpr::Contains(value)
        | hbs_plan::PlanTestExpr::Matches(value) => vec![value],
        hbs_plan::PlanTestExpr::InRange { low, high } => vec![low, high],
        hbs_plan::PlanTestExpr::Near {
            center, tolerance, ..
        } => vec![center, tolerance],
        _ => Vec::new(),
    };
    values
        .into_iter()
        .find_map(|value| match value {
            PlanValue::Slot(slot) => match slots.get(*slot) {
                Slot::Filled(filled) if filled.weak() => Some(weak_ground(filled)),
                _ => None,
            },
            _ => None,
        })
        .or(Some(Ground::weak(Origin::Unknown)))
}

/// The ground a weak name rests on, with its own origin, or for a computed value (ADR 0059) its
/// first weak input's (a weak origin, or a "not known" value, L5; the first input's when a value
/// it rests on lost samples). A verdict line whose ground is an
/// operand gives that origin and no inputs, so the origin `computed` never stands there without
/// them (record version 5, rule 4).
fn weak_ground(filled: &Filled) -> Ground {
    let input = filled.inputs.as_ref().and_then(|inputs| {
        inputs
            .iter()
            .find(|input| filled.lost || value::weak_input(input))
    });
    let origin = match (filled.origin, input) {
        (Some(Origin::Computed), Some(input)) => input.origin,
        (Some(origin), _) => origin,
        (None, _) => Origin::Unknown,
    };
    if filled.lost {
        Ground::lost(origin)
    } else {
        Ground::weak(origin)
    }
}

/// The words a field of a reading declares "not known".
fn not_known_of(
    cx: &Context,
    role: &Name,
    reading: &Name,
    field: &Name,
) -> Result<Vec<Name>, EngineError> {
    let declared = cx
        .kind(role)?
        .reading(reading)
        .ok_or_else(|| mismatch(role))?;
    Ok(declared
        .fields
        .iter()
        .filter(|candidate| candidate.name == *field)
        .flat_map(|candidate| candidate.not_known.iter().cloned())
        .collect())
}

// ----- sampling -----

/// The polled lines that may be sampled, with their next instants, in line order: the test's
/// watches, then the lines of the windows of the current node, then its `wait until`.
///
/// A watch of a session's state has no next instant of its own until the engine learns the state
/// again: it is not among them.
fn candidates(watches: &[Watcher], section: Option<&Section>) -> Vec<(Sampler, Nanos)> {
    let mut out: Vec<(Sampler, Nanos)> = watches
        .iter()
        .enumerate()
        .filter_map(|(index, watch)| {
            let next = watch.polled()?.line.next()?;
            (next.0 < u64::MAX).then_some((Sampler::Watch(index), next))
        })
        .collect();
    // The polled lines of every open slot (ADR 0067): a slot's lines are judged while the
    // step's lines run, in whatever frame they stand.
    for (depth, frame) in section
        .iter()
        .flat_map(|section| section.frames.iter().enumerate())
    {
        let Some(slot) = frame.slot.as_deref().filter(|slot| slot.open()) else {
            continue;
        };
        for (index, line) in slot.lines.iter().enumerate() {
            if let SlotLine::Watcher(Watcher::Polled(polled)) = line
                && let Some(next) = polled.line.next()
            {
                out.push((Sampler::Slot(depth, index), next));
            }
        }
    }
    if let Some(frame) = section.and_then(|section| section.frames.last()) {
        match &frame.work {
            Work::Windows(windows) => {
                for (w, window) in windows.iter().enumerate() {
                    for (l, line) in window.lines.iter().enumerate() {
                        if let Some(next) = line.polled().and_then(|polled| polled.line.next()) {
                            out.push((Sampler::Window(w, l), next));
                        }
                    }
                }
            }
            Work::Until(polled) => {
                if let Some(next) = polled.line.next() {
                    out.push((Sampler::Until, next));
                }
            }
            _ => {}
        }
    }
    out
}

fn polled_mut<'w>(
    watches: &'w mut [Watcher],
    section: Option<&'w mut Section>,
    sampler: Sampler,
) -> Option<&'w mut Polled> {
    let watcher = match sampler {
        Sampler::Watch(index) => watches.get_mut(index)?,
        Sampler::Window(w, l) => {
            let frame = section?.frames.last_mut()?;
            let Work::Windows(windows) = &mut frame.work else {
                return None;
            };
            windows.get_mut(w)?.lines.get_mut(l)?
        }
        Sampler::Until => {
            let frame = section?.frames.last_mut()?;
            return match &mut frame.work {
                Work::Until(polled) => Some(polled),
                _ => None,
            };
        }
        Sampler::Slot(depth, index) => {
            let slot = section?.frames.get_mut(depth)?.slot.as_deref_mut()?;
            match slot.lines.get_mut(index)? {
                SlotLine::Watcher(watcher) => watcher,
                SlotLine::EndRead(_) | SlotLine::Settled(_) => return None,
            }
        }
    };
    match watcher {
        Watcher::Polled(polled) => Some(polled),
        Watcher::Event(_) => None,
    }
}

/// The event lines of the open windows of the current node whose `je` the engine clock reached
/// are judged at their end (E6, E7, X2), in line order. `true` when one was.
fn close_events(
    run: &mut Run,
    cx: &Context,
    section: Option<&mut Section>,
    ctx: Option<Ctx>,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let (Some(section), Some(ctx)) = (section, ctx) else {
        return Ok(false);
    };
    let Some(frame) = section.frames.last_mut() else {
        return Ok(false);
    };
    let Work::Windows(windows) = &mut frame.work else {
        return Ok(false);
    };
    let mut stops = Vec::new();
    for window in windows.iter_mut() {
        for watcher in &mut window.lines {
            let Watcher::Event(line) = watcher else {
                continue;
            };
            if !line.due(run.now) {
                continue;
            }
            let watermark = watermark_of(run, line.stream);
            let end = line.end().unwrap_or(run.now);
            if let Some(outcome) = line.at_end(watermark)
                && let Some(judged) = outcome_lines(run, cx, line, outcome, out)?
            {
                stops.push((judged, line.step.clone(), end));
            }
        }
    }
    let any = !stops.is_empty();
    for (judged, step, end) in stops {
        note_stop(section, ctx, judged, step, false, end);
    }
    Ok(any)
}

/// Reads the sample that is due, or runs a stop that waited for the reads of its instant. A
/// stop a stream message made at once comes first; then the event lines whose end is reached.
fn serve(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let Walk {
        file,
        at,
        sampling,
        watches,
        ..
    } = walk;
    let watching = matches!(
        at,
        FileAt::Tests(Tests {
            test: Some(TestRun {
                at: TestAt::Body(_) | TestAt::Disarm(_),
                ..
            }),
            ..
        })
    );
    let current = section_of(at, *file, cx);
    let (mut section, ctx) = match current {
        Some((section, ctx)) => (Some(section), Some(ctx)),
        None => (None, None),
    };
    if let (Some(section), Some(ctx)) = (section.as_deref_mut(), ctx)
        && let Some(stop) = section.halt
    {
        stop_now(run, cx, section, ctx, stop, None, out)?;
        return Ok(true);
    }
    let busy = section
        .as_deref()
        .and_then(|section| section.frames.last())
        .is_some_and(|frame| matches!(frame.work, Work::Acting(_) | Work::Arming(_)));
    if busy {
        return Ok(false);
    }
    if close_events(run, cx, section.as_deref_mut(), ctx, out)? {
        return Ok(true);
    }
    let armed: &[Watcher] = if watching { watches } else { &[] };
    // A pause holds the lines of the current node (design 8: no line goes on while paused);
    // only the watches keep sampling (FR-FNA-24). On a simulated run's halt that is only what
    // came due at the instant it halted at: its virtual clock stands (FX-HALTCLK, [`step`]).
    let current = if run.control.paused {
        None
    } else {
        section.as_deref()
    };
    let found = candidates(armed, current);
    let stopping = section.as_deref().and_then(|section| section.stopping);
    let due = match stopping {
        Some((_, instant)) => found
            .iter()
            .find(|(_, next)| *next == instant && *next <= run.now)
            .copied(),
        None => {
            let earliest = found
                .iter()
                .filter(|(_, next)| *next <= run.now)
                .map(|(_, next)| *next)
                .min();
            earliest.and_then(|earliest| found.iter().find(|(_, next)| *next == earliest).copied())
        }
    };
    match (due, stopping) {
        (Some((sampler, instant)), _) => {
            let polled = polled_mut(watches, section.as_deref_mut(), sampler)
                .ok_or_else(lost_place)?
                .clone();
            match issue_sample(run, cx, &polled, out)? {
                Asked::Call => {
                    *sampling = Some((sampler, instant));
                    return Ok(true);
                }
                // The state of a session as the engine knows it now.
                Asked::State(received, _) => {
                    let at = TimeSpan {
                        start: run.now,
                        end: run.now,
                    };
                    let due = (sampler, instant);
                    take_sample(run, cx, watches, section, ctx, due, &received, at, out)?;
                    return Ok(true);
                }
                Asked::Refused => {}
            }
            // The guard refused the read: the line errs at that sample.
            let line =
                polled_mut(watches, section.as_deref_mut(), sampler).ok_or_else(lost_place)?;
            let judged = line.line.refused(instant);
            sampled(
                run,
                cx,
                watches,
                section,
                ctx,
                sampler,
                Sampled::Judged(judged),
                instant,
                None,
                out,
            )?;
            Ok(true)
        }
        (None, Some((stop, _))) => {
            let (Some(section), Some(ctx)) = (section, ctx) else {
                return Err(lost_place());
            };
            stop_now(run, cx, section, ctx, stop, None, out)?;
            Ok(true)
        }
        (None, None) => Ok(false),
    }
}

/// Asks for the sample of a polled line through the guard. `false` when the guard refused the
/// read (its line is written).
fn issue_sample(
    run: &mut Run,
    cx: &Context,
    polled: &Polled,
    out: &mut Vec<Effect>,
) -> Result<Asked, EngineError> {
    let cause = match polled.cause {
        ReadCause::Line | ReadCause::Let => CallCause::Line,
        _ => CallCause::Window,
    };
    ask_level(
        run,
        cx,
        &polled.role,
        &polled.reading,
        &polled.args,
        polled.handle,
        polled.cause,
        cause,
        polled.step.clone(),
        out,
    )
}

/// The answer to a polled line's sample asked for `due` (its line and its instant).
#[expect(
    clippy::too_many_arguments,
    reason = "the sample, its line and the part it stands in; they are borrowed apart from one walk"
)]
fn take_sample(
    run: &mut Run,
    cx: &Context,
    watches: &mut [Watcher],
    mut section: Option<&mut Section>,
    ctx: Option<Ctx>,
    due: (Sampler, Nanos),
    received: &Received,
    at: TimeSpan,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let (sampler, instant) = due;
    let polled = polled_mut(watches, section.as_deref_mut(), sampler).ok_or_else(lost_place)?;
    let Polled {
        line,
        field,
        not_known,
        test,
        weak,
        ..
    } = polled;
    let against = Against {
        field,
        not_known,
        test,
        weak_operand: *weak,
    };
    let what = line.sample(instant, against, received, at);
    sampled(
        run,
        cx,
        watches,
        section,
        ctx,
        sampler,
        what,
        instant,
        Some(at),
        out,
    )
}

/// The engine learned the state of the session `slot` names: every line that reads it is sampled
/// now, before the walk goes on.
pub(crate) fn wake(walk: &mut Walk, slot: SlotId, now: Nanos) {
    let wake = |watcher: &mut Watcher| {
        if let Watcher::Polled(polled) = watcher
            && polled.handle == Some(HandleOf { slot, state: true })
        {
            polled.line.wake(now);
        }
    };
    walk.watches.iter_mut().for_each(wake);
    let Some(section) = walk.section_mut() else {
        return;
    };
    for frame in &mut section.frames {
        match &mut frame.work {
            Work::Windows(windows) => windows
                .iter_mut()
                .flat_map(|window| &mut window.lines)
                .for_each(wake),
            Work::Until(polled) if polled.handle == Some(HandleOf { slot, state: true }) => {
                polled.line.wake(now);
            }
            _ => {}
        }
        if let Some(open) = frame.slot.as_deref_mut() {
            for line in &mut open.lines {
                if let SlotLine::Watcher(watcher) = line {
                    wake(watcher);
                }
            }
        }
    }
}

/// A read through the guard: the call is given to the host (`true`), or the guard refused it
/// and its `read` line is written (`false`).
#[expect(
    clippy::too_many_arguments,
    reason = "the parts of one read line and its call; a struct for one call site per kind adds nothing"
)]
fn read_call(
    run: &mut Run,
    cx: &Context,
    role: &Name,
    reading: &Name,
    args: &[(Name, Value)],
    cause: ReadCause,
    call_cause: CallCause,
    step: Option<StepRef>,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let line = CallLine::Read {
        step: step.clone(),
        role: role.clone(),
        reading: reading.clone(),
        cause,
        args: args.to_vec(),
        handle: None,
    };
    let ask = cx.ask(&run.opened, run.session.as_ref(), role)?;
    match guard::read(&ask, reading, args, call_cause, step) {
        Ok(cleared) => {
            run.emit(cx, cleared, line, out)?;
            Ok(true)
        }
        Err(Refusal::Refused(error)) => {
            record(out, line.refused(error, cx.clock()));
            Ok(false)
        }
        Err(Refusal::Undeclared) => Err(mismatch(role)),
    }
}

/// What a sample did to its polled line, and what follows in the part: the verdict line or
/// the `let` line, then the stop the verdict makes in its part.
#[expect(
    clippy::too_many_arguments,
    reason = "the sample, its line and the part it stands in; they are borrowed apart from one walk"
)]
fn sampled(
    run: &mut Run,
    cx: &Context,
    watches: &mut [Watcher],
    mut section: Option<&mut Section>,
    ctx: Option<Ctx>,
    sampler: Sampler,
    what: Sampled,
    instant: Nanos,
    at: Option<TimeSpan>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let polled = polled_mut(watches, section.as_deref_mut(), sampler)
        .ok_or_else(lost_place)?
        .clone();
    let judged = match what {
        Sampled::Open => return Ok(()),
        Sampled::Valued(valued) => {
            let slot = polled.slot.ok_or_else(lost_place)?;
            return let_line(
                run,
                cx,
                &polled.step,
                slot,
                &polled.role,
                &polled.reading,
                valued,
                out,
            );
        }
        Sampled::Judged(judged) => judged,
    };
    let verdict_of = judged.verdict;
    // A line of a step's slot keeps its verdict for the slot's end, and stops nothing now (ADR
    // 0067 decision 7).
    if polled.deferred {
        if let Some(slot) = polled.slot {
            let why = if verdict_of == Verdict::Error {
                Unfilled::Errored
            } else {
                Unfilled::Failed
            };
            run.slots.set(slot, Slot::Missing(why));
        }
        polled_mut(watches, section.as_deref_mut(), sampler)
            .ok_or_else(lost_place)?
            .kept = Some(Box::new(judged));
        return Ok(());
    }
    if sampler == Sampler::Until && verdict_of == Verdict::Pass {
        // A `wait until` that met its condition writes its `wait` line and is no check (X4).
        let end = at.map_or(run.now, |at| at.end);
        record(
            out,
            EventBody::Wait(WaitEvent {
                step: polled.step.clone(),
                t: TimeSpan {
                    start: polled.line.span().start,
                    end,
                },
                clock: cx.clock(),
                late: None,
                until_met: true,
            }),
        );
        return Ok(());
    }
    verdict(out, cx, polled.step.clone(), polled.mode, judged);
    if let Some(slot) = polled.slot {
        let why = if verdict_of == Verdict::Error {
            Unfilled::Errored
        } else {
            Unfilled::Failed
        };
        run.slots.set(slot, Slot::Missing(why));
    }
    let (Some(section), Some(ctx)) = (section, ctx) else {
        // A watch closed while disarming: nothing is left to stop.
        return Ok(());
    };
    let window = matches!(sampler, Sampler::Window(..));
    let watch = matches!(sampler, Sampler::Watch(_));
    let stop = stop_of(ctx, verdict_of, watch);
    let Some(stop) = stop else {
        return Ok(());
    };
    section.note_line(polled.step.clone());
    // A fail or an inconclusive of a window line waits for the reads of its instant; an
    // error stops at once (section 5.5).
    if ctx.part.needs_pass() {
        section
            .setup_failure
            .get_or_insert_with(|| Box::new(polled.step));
    }
    let later = window && verdict_of != Verdict::Error;
    if later {
        if section.halt.is_none() {
            section.stopping.get_or_insert((stop, instant));
        }
        return Ok(());
    }
    stop_now(run, cx, section, ctx, stop, None, out)?;
    Ok(())
}

/// What a verdict stops in its part (section 5.5, T2, design 6.7): in the body a fail stops
/// under `on fail stop` (the innermost `step` under `continue`) and an error stops; a watch
/// violation stops; a setup stops on anything that is no pass; a teardown goes on.
fn stop_of(ctx: Ctx, verdict: Verdict, watch: bool) -> Option<Stop> {
    if ctx.part.goes_on() {
        return None;
    }
    if ctx.part.needs_pass() {
        return (verdict != Verdict::Pass).then_some(Stop::Error);
    }
    match verdict {
        Verdict::Error => Some(Stop::Error),
        Verdict::Fail if ctx.live => None,
        Verdict::Fail if watch => Some(Stop::Watch),
        Verdict::Fail => Some(match ctx.on_fail {
            OnFail::Stop => Stop::Failure,
            OnFail::Continue => Stop::StepFailure,
        }),
        _ => None,
    }
}

fn slot_name(cx: &Context, slot: SlotId) -> Result<Name, EngineError> {
    cx.script()?
        .plan()
        .slots()
        .get(slot.0 as usize)
        .map(|planned| planned.name.clone())
        .ok_or_else(lost_place)
}

/// Where the polled lines of this run place their next samples (`hbs_engine.md` 5.3.2): the
/// timetable on the simulator's virtual clock, which the host reaches exactly; early where the
/// host reaches a wait when it is told the time passed (a bench run, a rehearsal).
fn cadence(cx: &Context) -> Cadence {
    if cx.simulated() {
        Cadence::Timetable
    } else {
        Cadence::Ahead
    }
}

/// Asks the host to let the engine clock reach the next instant something is due: the first
/// polled line's next instant or `target`, whichever is earlier.
fn wait_for(
    run: &mut Run,
    found: &[(Sampler, Nanos)],
    target: Option<Nanos>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let next = found
        .iter()
        .map(|(_, next)| *next)
        .chain(target)
        .chain(run.teardown_at)
        .min()
        .ok_or_else(lost_place)?;
    if next <= run.now {
        return Err(lost_place());
    }
    out.push(Effect::WaitUntil { at: next });
    run.pending = Pending::Wait {
        at: next,
        streamed: false,
    };
    Ok(())
}

// ----- stops -----

/// Stops the part (section 5.5, design 6.7): the judging lines that do not run get their
/// not-evaluated lines in line order and the scopes left are left with the stop's flow,
/// innermost first. `current` is what of the top frame's current node does not run; `None`
/// takes the undecided lines of its open windows. A stop of the innermost `step` (a fail
/// under `on fail continue`) leaves that step and goes on after it; without a step it stops
/// nothing. A setup that stops leaves the test's watches and body not evaluated as well.
fn run_stop(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    stop: Stop,
    current: Option<Vec<(StepRef, Mode)>>,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    let part = section.part;
    // A person's stop failed no line of a setup, nor an `operator` without an answer (FX-ASK1):
    // what it cuts is said under its own place, not under a line that blocked it.
    let blocked_by = section
        .setup_failure
        .take()
        .filter(|_| !matches!(stop, Stop::Person | Stop::Unanswered(_)));
    let reason = not_evaluated_reason(part, stop);
    let flow = match (part, stop) {
        (Part::Body, Stop::Failure | Stop::StepFailure) => Flow::StoppedOnFail,
        (Part::Body, Stop::Watch) => Flow::StoppedOnWatch,
        _ => Flow::StoppedOnError,
    };
    let depth = match stop {
        Stop::StepFailure => {
            let Some(depth) = section.frames.iter().rposition(
                |frame| matches!(&frame.scope, Some(scope) if scope.kind == ScopeKind::Step),
            ) else {
                // Outside a step, a fail under `on fail continue` stops nothing.
                return Ok(false);
            };
            depth
        }
        _ => 0,
    };
    // The `let` lines that do not run hold no value, by what stopped them (X3): after a fail
    // (or a `watch` violation) of the body their names are not evaluated where they are read,
    // after an error they err; under `on fail continue` too.
    let unrun = match reason {
        NotEvaluatedReason::EarlierFailure => Unfilled::Failed,
        _ => Unfilled::Errored,
    };
    let mut slots = Vec::new();
    let mut current = current;
    while section.frames.len() > depth {
        let iters = iters(&section.frames);
        let Some(frame) = section.frames.last() else {
            break;
        };
        let nodes = block(cx, &frame.path)?;
        let mut lines = match current.take() {
            Some(lines) => lines,
            None => {
                frame_lets(frame, nodes, &mut slots);
                frame_current(frame, nodes, &iters)
            }
        };
        for node in nodes.get(frame.next + 1..).unwrap_or(&[]) {
            lines_of(node, &iters, &mut lines);
            lets_of(node, &mut slots);
        }
        if let Some(cause) = &blocked_by {
            let owner = open_owner(cx, ctx, &section.frames)?;
            not_evaluated_under(out, lines, reason, &owner, cause);
        } else {
            not_evaluated(out, lines, reason);
        }
        let Some(frame) = section.frames.pop() else {
            break;
        };
        // A slot open in the frame (ADR 0067): its lines and its `slot` line before the leave.
        slots::cut(&frame, cx, Some(reason), run.now, &iters, out)?;
        slots::cut_lets(&frame, cx, &mut slots)?;
        if let Some(scope) = frame.scope {
            leave(out, scope.step, scope.kind, flow, run.now, cx.clock());
        }
    }
    for slot in slots {
        run.slots.set(slot, Slot::Missing(unrun));
    }
    if stop == Stop::StepFailure {
        // The part goes on after the step.
        if let Some(parent) = section.frames.last_mut() {
            parent.next += 1;
            parent.work = Work::Start;
            parent.armed = None;
        }
        return Ok(true);
    }
    if part == Part::Setup
        && let Some(test) = ctx
            .test
            .and_then(|test| cx.plan.as_ref()?.plan().tests().get(test))
    {
        let lines = test_lines(test);
        for node in &test.body {
            forget(run, node, unrun);
        }
        if let Some(cause) = &blocked_by {
            not_evaluated_under(out, lines, reason, &test.step, cause);
        } else {
            not_evaluated(out, lines, reason);
        }
    }
    section.stopped = Some(stop);
    Ok(true)
}

/// Why the judging lines a stop of `part` leaves do not run (section 5.5): a person's stop cut
/// them (`stopped`, FX-ENG2); a fail or a `watch` violation of the body came before them; else an
/// error came before them (a setup's line that is no pass is one).
fn not_evaluated_reason(part: Part, stop: Stop) -> NotEvaluatedReason {
    match (part, stop) {
        (_, Stop::Person) => NotEvaluatedReason::Stopped,
        (_, Stop::Unanswered(reason)) => reason,
        (Part::Body, Stop::Failure | Stop::StepFailure | Stop::Watch) => {
            NotEvaluatedReason::EarlierFailure
        }
        _ => NotEvaluatedReason::EarlierError,
    }
}

/// The judging lines of a test after its setup, in line order: its `watch` lines, then the lines
/// of its body. What a cut before the body leaves unrun.
fn test_lines(test: &PlanTest) -> Vec<(StepRef, Mode)> {
    let mut lines = Vec::new();
    for watch in &test.watches {
        lines.push((watch.step.clone(), watch_mode(watch.mode)));
    }
    for node in &test.body {
        lines_of(node, &[], &mut lines);
    }
    lines
}

/// The part an end of the run cut where it stood (FR judgment 96 on the FX-END request 3b,
/// FX-ENG5), as a person's stop cuts it ([`run_stop`]): frame by frame, innermost first, the
/// judging lines of the frame that do not run are not evaluated, then the frame's scope is left
/// with `flow`. What stopped the part before the end came gives its reason and its blocking line
/// (section 5.5, FX-ENG2, as for a stop): a failure held at the debugger, an error or a `watch`
/// violation a stream message made, a failure that waited for the reads of its instant; a fail
/// under `on fail continue` stops the frames from its step only. Every other line is cut by the
/// end: not evaluated for it (`end`). A cut setup leaves the test's watches and body not
/// evaluated as well. Nothing of the part runs after it, so no slot is changed.
fn cut_part(
    cx: &Context,
    section: &Section,
    ctx: Ctx,
    end: NotRunReason,
    flow: Flow,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let (held, mut current) = match section.debug_failure.as_deref() {
        Some((why, lines)) => (Some(*why), lines.clone()),
        None => (None, None),
    };
    let waiting = section
        .stopping
        .map(|(stop, _)| stop)
        .filter(|stop| *stop != Stop::StepFailure);
    let before = held.or(section.halt).or(waiting);
    // The frames the stop before the end stops: every one, or those from the innermost step for
    // a fail under `on fail continue` (none outside a step).
    let stopped_from = match before {
        Some(Stop::StepFailure) => section.frames.iter().rposition(
            |frame| matches!(&frame.scope, Some(scope) if scope.kind == ScopeKind::Step),
        ),
        Some(_) => Some(0),
        None => None,
    };
    if stopped_from.is_none() {
        current = None;
    }
    let blocked_by = section
        .setup_failure
        .as_deref()
        .filter(|_| before.is_some_and(|stop| stop != Stop::Person));
    let clock = cx.clock();
    for depth in (0..section.frames.len()).rev() {
        let frames = &section.frames[..=depth];
        let Some(frame) = frames.last() else {
            break;
        };
        let iters = iters(frames);
        let nodes = block(cx, &frame.path)?;
        let mut lines = match current.take() {
            Some(lines) => lines,
            None => frame_current(frame, nodes, &iters),
        };
        for node in nodes.get(frame.next + 1..).unwrap_or(&[]) {
            lines_of(node, &iters, &mut lines);
        }
        let by_before = before.filter(|_| stopped_from.is_some_and(|from| depth >= from));
        let reason = match by_before {
            Some(stop) => not_evaluated_reason(section.part, stop),
            None => cut_reason(end)?,
        };
        match blocked_by.filter(|_| by_before.is_some()) {
            Some(cause) => {
                let owner = open_owner(cx, ctx, frames)?;
                not_evaluated_under(out, lines, reason, &owner, cause);
            }
            None => not_evaluated(out, lines, reason),
        }
        // A slot open in the frame (ADR 0067): its lines and its `slot` line before the leave.
        slots::cut(frame, cx, Some(reason), now, &iters, out)?;
        if let Some(scope) = &frame.scope {
            leave(out, scope.step.clone(), scope.kind, flow, now, clock);
        }
    }
    if section.part == Part::Setup
        && let Some(index) = ctx.test
    {
        let test = cx
            .script()?
            .plan()
            .tests()
            .get(index)
            .ok_or_else(lost_place)?;
        let reason = match before {
            Some(stop) => not_evaluated_reason(section.part, stop),
            None => cut_reason(end)?,
        };
        match blocked_by {
            Some(cause) => not_evaluated_under(out, test_lines(test), reason, &test.step, cause),
            None => not_evaluated(out, test_lines(test), reason),
        }
    }
    Ok(())
}

/// The reason of the judging lines an end of the run cut ([`NotRunReason::cut_line`]). A run
/// suite's stop is no end that cuts a line: it comes between two tests (ADR 0058).
fn cut_reason(end: NotRunReason) -> Result<NotEvaluatedReason, EngineError> {
    end.cut_line()
        .ok_or_else(|| unexpected("a run suite's stop cuts no line"))
}

fn watch_mode(mode: ObserveMode) -> Mode {
    match mode {
        ObserveMode::Never => Mode::WatchNever,
        _ => Mode::WatchAlways,
    }
}

/// What of a frame's current node does not run when the frame is left: the undecided lines of
/// its open windows; the windows of a `call` whose frame is left inside it or whose windows
/// are being armed; every judging line of a node whose windows are being armed or whose action
/// is on its way (a stop a stream message made, section 16.3).
fn frame_current(frame: &Frame, nodes: &[PlanNode], iters: &[Iter]) -> Vec<(StepRef, Mode)> {
    let mut lines = Vec::new();
    match &frame.work {
        Work::Windows(windows) => {
            for window in windows {
                for line in &window.lines {
                    if !line.decided() && line.slot().is_none() {
                        match line {
                            Watcher::Event(line) => lines.extend(line.verdict_lines()),
                            Watcher::Polled(polled) => {
                                lines.push((polled.step.clone(), polled.mode))
                            }
                        }
                    }
                }
            }
        }
        Work::Arming(Then::Call) => {
            if let Some(PlanNode {
                kind: PlanNodeKind::Call(call),
                ..
            }) = nodes.get(frame.next)
            {
                window_lines(&call.windows, iters, &mut lines);
            }
        }
        // A node not begun yet (a stop between two nodes, or before the first) does not run, nor
        // a person line whose answer did not come (FX-ASK1).
        Work::Start | Work::Arming(_) | Work::Acting(_) | Work::Person(_) => {
            if let Some(node) = nodes.get(frame.next) {
                lines_of(node, iters, &mut lines);
            }
        }
        Work::Inside => {
            if let Some(PlanNode {
                kind: PlanNodeKind::Call(call),
                ..
            }) = nodes.get(frame.next)
            {
                window_lines(&call.windows, iters, &mut lines);
            }
        }
        _ => {}
    }
    lines
}

/// The slots of the `let` lines of a frame's current node that do not run when the frame is
/// left, as [`frame_current`] tells its judging lines: the `let` lines of its open windows that
/// got no value, the windows of a `call`, every `let` of a node not begun or not sent.
fn frame_lets(frame: &Frame, nodes: &[PlanNode], out: &mut Vec<SlotId>) {
    let Some(node) = nodes.get(frame.next) else {
        return;
    };
    match &frame.work {
        Work::Windows(windows) => {
            for window in windows {
                for line in &window.lines {
                    if let Some(slot) = line.slot().filter(|_| !line.decided()) {
                        out.push(slot);
                    }
                }
            }
        }
        Work::Arming(Then::Call) | Work::Inside => {
            if let PlanNodeKind::Call(call) = &node.kind {
                for window in &call.windows {
                    window_lets(window, out);
                }
            }
        }
        Work::Start | Work::Arming(_) | Work::Acting(_) => lets_of(node, out),
        _ => {}
    }
}

/// Leaves every open scope, innermost first, with `flow` (section 5.8 item 3, `hbs_record.md`
/// 16.5 reading 6; section 16.11 step 7). `end` is the end of the run that cuts the walk: it
/// decides whose the tests of a file setup it cuts are ([`cut_setup_failed`]).
///
/// `cut` is the end whose cut leaves the judging lines of the part the walk stands in unrun
/// (FR judgment 96 on the FX-END request 3b, FX-ENG5): the lines of a file setup, a setup or a
/// body that do not run are not evaluated for it, as a person's stop has them ([`cut_part`]), and
/// so are the test's `watch` lines it armed and does not close, or did not arm yet with its body
/// (the end found the test arming its watches). A cleanup it skips is a failed cleanup, said by
/// the end's own line; its lines are not written, as after a person's stop. A lost port cuts the
/// same way (FX-PORT): its lines are `not_evaluated(port_lost)` before its scopes are left with
/// the flow `port_lost` (`hbs_engine.md` 17.12.4).
pub(crate) fn leave_all(
    walk: &Walk,
    cx: &Context,
    flow: Flow,
    end: Option<NotRunReason>,
    cut: Option<NotRunReason>,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let clock = cx.clock();
    let leave_frames = |section: &Section, out: &mut Vec<Effect>| -> Result<(), EngineError> {
        for depth in (0..section.frames.len()).rev() {
            let frames = &section.frames[..=depth];
            let Some(frame) = frames.last() else {
                break;
            };
            // A slot open in the frame (ADR 0067): its decided lines and its `slot` line; the
            // lines a skipped cleanup does not run are not written.
            slots::cut(frame, cx, None, now, &iters(frames), out)?;
            if let Some(scope) = &frame.scope {
                leave(out, scope.step.clone(), scope.kind, flow, now, clock);
            }
        }
        Ok(())
    };
    let scope = cx.script()?.plan().scopes().get(walk.file);
    match &walk.at {
        FileAt::Setup(section) => {
            match cut {
                Some(cut) => {
                    let ctx = Ctx {
                        part: Part::FileSetup,
                        on_fail: OnFail::Stop,
                        live: false,
                        owner: Owner::File(walk.file),
                        test: None,
                    };
                    cut_part(cx, section, ctx, cut, flow, now, out)?;
                }
                None => leave_frames(section, out)?,
            }
            if let Some(step) = scope.and_then(|scope| first_step(&scope.setup, ScopeSeg::Setup)) {
                leave(out, step, ScopeKind::FileSetup, flow, now, clock);
            }
            // A failed file setup prevented its selected tests from starting. Preserve
            // those error results even when a control/port loss bypasses the usual walk. The
            // tests of a file setup an end cut without a failure are unrun for that end
            // ([`unrun`], FX-ENG4): nothing failed for them.
            if !cut_setup_failed(section, end) {
                return Ok(());
            }
            for index in chosen(cx.script()?, walk.file) {
                if let Some(test) = cx.script()?.plan().tests().get(index) {
                    if let Some(reason) = test.skip {
                        not_run(out, cx, test, Flow::Skipped, Some(reason), now);
                    } else {
                        not_run(out, cx, test, Flow::FileSetupFailed, None, now);
                    }
                }
            }
        }
        FileAt::Teardown(section) => {
            leave_frames(section, out)?;
            if let Some(step) =
                scope.and_then(|scope| first_step(&scope.teardown, ScopeSeg::Teardown))
            {
                leave(out, step, ScopeKind::FileTeardown, flow, now, clock);
            }
        }
        // A run suite's setup (ADR 0058), as a file's: when it failed before the end, every
        // selected test is the failure's (오류(묶음 준비 실패)); else they are unrun for the end.
        FileAt::SuiteSetup(section) => {
            match cut {
                Some(cut) => {
                    let ctx = Ctx {
                        part: Part::FileSetup,
                        on_fail: OnFail::Stop,
                        live: false,
                        owner: Owner::Suite,
                        test: None,
                    };
                    cut_part(cx, section, ctx, cut, flow, now, out)?;
                }
                None => leave_frames(section, out)?,
            }
            let suite = cx.script()?.plan().suite();
            if let Some(step) = suite.and_then(|suite| suite_step(suite, ScopeSeg::Setup)) {
                leave(out, step, ScopeKind::SuiteSetup, flow, now, clock);
            }
            if cut_setup_failed(section, end) {
                suite_setup_failed(cx, 0, now, out)?;
            }
        }
        FileAt::SuiteTeardown(section) => {
            leave_frames(section, out)?;
            let suite = cx.script()?.plan().suite();
            if let Some(step) = suite.and_then(|suite| suite_step(suite, ScopeSeg::Teardown)) {
                leave(out, step, ScopeKind::SuiteTeardown, flow, now, clock);
            }
        }
        FileAt::SuiteRelease(releasing, true) => {
            leave(
                out,
                releasing.step.clone(),
                ScopeKind::SuiteTeardown,
                flow,
                now,
                clock,
            );
        }
        FileAt::Release(releasing, true) => {
            leave(
                out,
                releasing.step.clone(),
                ScopeKind::FileTeardown,
                flow,
                now,
                clock,
            );
        }
        FileAt::Tests(Tests {
            test: Some(test), ..
        }) => {
            let planned = cx.script()?.plan().tests().get(test.test);
            let ctx = |part| Ctx {
                part,
                on_fail: planned.map_or(OnFail::Stop, |planned| planned.on_fail),
                live: cx.live(),
                owner: Owner::Test(test.test),
                test: Some(test.test),
            };
            match (&test.at, cut) {
                (TestAt::Setup(section), Some(cut)) => {
                    cut_part(cx, section, ctx(Part::Setup), cut, flow, now, out)?;
                }
                (TestAt::Body(section), Some(cut)) => {
                    cut_part(cx, section, ctx(Part::Body), cut, flow, now, out)?;
                    // The watches it armed do not close: they are not judged to their end.
                    let lines = walk
                        .watches
                        .iter()
                        .filter(|watch| !watch.decided())
                        .map(|watch| (watch.step().clone(), watch.mode()))
                        .collect();
                    not_evaluated(out, lines, cut_reason(cut)?);
                }
                (TestAt::Arm | TestAt::Arming(_), Some(cut)) => {
                    let planned = planned.ok_or_else(lost_place)?;
                    not_evaluated(out, test_lines(planned), cut_reason(cut)?);
                }
                (TestAt::Setup(section) | TestAt::Body(section) | TestAt::Teardown(section), _) => {
                    leave_frames(section, out)?;
                }
                _ => {}
            }
            if !matches!(test.at, TestAt::Enter)
                && let Some(planned) = planned
            {
                leave(out, planned.step.clone(), ScopeKind::Test, flow, now, clock);
            }
        }
        _ => {}
    }
    Ok(())
}

/// Whether a file setup the run's `end` cuts failed: something other than a person's stop
/// stopped it before, or waits to stop it, or the end is itself the setup's failure in the
/// record (a lost control or port, an identity mismatch: the fold reads the file setup failed).
/// Its selected tests are then `file_setup_failed`, the failure's; else they are unrun for the
/// end (FX-ENG4), as a person's stop leaves them (FX-STOP). Without an end, the setup failed.
fn cut_setup_failed(section: &Section, end: Option<hbs_record::NotRunReason>) -> bool {
    use hbs_record::NotRunReason as End;
    let failed_before = [
        section.stopped,
        section.halt,
        section.stopping.map(|(stop, _)| stop),
    ]
    .into_iter()
    .flatten()
    .any(|stop| stop != Stop::Person);
    failed_before
        || matches!(
            end,
            None | Some(End::ControlLost | End::PortLost | End::IdentityMismatch)
        )
}

/// The current node is written on control loss so the record can distinguish setup,
/// body and cleanup. No judging line or measured value is invented for the interruption.
pub(crate) fn control_loss_step(walk: &Walk, cx: &Context) -> Result<Option<StepRef>, EngineError> {
    let section = match &walk.at {
        FileAt::Setup(section)
        | FileAt::Teardown(section)
        | FileAt::SuiteSetup(section)
        | FileAt::SuiteTeardown(section) => section,
        // A release stands at its scope's step: a file's (S2-C decision 47's C1) and a run
        // suite's alike (ADR 0058, F5 of the SUITE-N1 review): its teardown's keyword line inside
        // it, else its setup's, outside every scope. The loss is a loss in a cleanup there.
        FileAt::Release(releasing, _) | FileAt::SuiteRelease(releasing, _) => {
            return Ok(Some(releasing.step.clone()));
        }
        FileAt::Tests(Tests {
            test: Some(test), ..
        }) => match &test.at {
            TestAt::Setup(section) | TestAt::Body(section) | TestAt::Teardown(section) => section,
            TestAt::Release(releasing) => return Ok(Some(releasing.step.clone())),
            TestAt::Arm | TestAt::Arming(_) | TestAt::Disarm(_) => {
                return Ok(Some(
                    cx.script()?
                        .plan()
                        .tests()
                        .get(test.test)
                        .ok_or_else(lost_place)?
                        .step
                        .clone(),
                ));
            }
            TestAt::Enter | TestAt::Leave => return Ok(None),
        },
        _ => return Ok(None),
    };
    let Some(frame) = section.frames.last() else {
        return Ok(None);
    };
    let Some(node) = block(cx, &frame.path)?.get(frame.next) else {
        // A step whose lines are done while its slot holds, reads its end or stops at its end:
        // the run stands at its `slot` line (ADR 0067, round 3 of package SLOT-N2).
        return Ok(slots::standing(frame));
    };
    Ok(Some(rewrite(&node.step, &iters(&section.frames))))
}

/// The scope whose releases a control loss found under way: a test's, or a file's. A run
/// suite's scope is released as a file's is (ADR 0058, F5 of the SUITE-N1 review): the loss
/// says `file` and the suite's step (path `suite`, …), and the remaining releases go on as a
/// file's do.
pub(crate) fn release_scope(walk: &Walk) -> Option<hbs_record::ReleaseScope> {
    match &walk.at {
        FileAt::Release(_, _) | FileAt::SuiteRelease(_, _) => Some(hbs_record::ReleaseScope::File),
        FileAt::Tests(Tests {
            test: Some(test), ..
        }) if matches!(test.at, TestAt::Release(_)) => Some(hbs_record::ReleaseScope::Test),
        _ => None,
    }
}

pub(crate) fn in_cleanup(walk: &Walk) -> bool {
    matches!(
        &walk.at,
        FileAt::Teardown(_)
            | FileAt::Release(_, _)
            | FileAt::SuiteTeardown(_)
            | FileAt::SuiteRelease(_, _)
    ) || matches!(
        &walk.at,
        FileAt::Tests(Tests {
            test: Some(TestRun {
                at: TestAt::Teardown(_) | TestAt::Release(_) | TestAt::Leave,
                ..
            }),
            ..
        })
    )
}

// ----- the part's step -----

/// The current node of a frame is done: the next one is due.
fn done(section: &mut Section) {
    if let Some(frame) = section.frames.last_mut() {
        frame.next += 1;
        frame.work = Work::Start;
        frame.armed = None;
    }
}

fn top(section: &mut Section) -> Result<&mut Frame, EngineError> {
    section.frames.last_mut().ok_or_else(lost_place)
}

/// Where the walk stands in the body of a live test (ADR 0076).
pub(crate) struct LivePlace {
    /// The innermost scope the next line stands in.
    pub(crate) step: StepRef,
    /// The block of the plan the next line is put at the end of.
    pub(crate) at: Vec<usize>,
    /// How many scopes are open, the body itself counted.
    pub(crate) depth: usize,
    /// The path of the slot it stands in: the slot's lines are its own, whatever call asks for
    /// them, since it judges them when those calls are over.
    pub(crate) slot: Option<Vec<hbs_schema::ScopeSeg>>,
}

fn live_body(walk: &Walk) -> Option<(usize, &Section)> {
    match &walk.at {
        FileAt::Tests(Tests {
            test:
                Some(TestRun {
                    test,
                    at: TestAt::Body(section),
                    ..
                }),
            ..
        }) if !section.frames.is_empty() && section.stopped.is_none() => Some((*test, section)),
        _ => None,
    }
}

/// The test whose body the walk stands in.
pub(crate) fn live_test(walk: &Walk) -> Option<usize> {
    live_body(walk).map(|(test, _)| test)
}

pub(crate) fn live_place(walk: &Walk, cx: &Context) -> Result<Option<LivePlace>, EngineError> {
    let Some((test, section)) = live_body(walk) else {
        return Ok(None);
    };
    let Some(top) = section.frames.last() else {
        return Ok(None);
    };
    let step = match section.frames.iter().rev().find_map(|f| f.scope.as_ref()) {
        Some(scope) => scope.step.clone(),
        None => {
            let planned = cx.script()?.plan().tests().get(test);
            planned.ok_or_else(lost_place)?.step.clone()
        }
    };
    Ok(Some(LivePlace {
        step,
        at: top.path.at.clone(),
        depth: section.frames.len(),
        slot: section
            .frames
            .iter()
            .rfind(|frame| frame.slot.is_some())
            .and_then(|frame| frame.scope.as_ref())
            .map(|scope| scope.step.path.clone()),
    }))
}

/// The end of what a live body holds: its program is started, answered, or given what it asked
/// for. `true` when the block the walk stands in is over; else the walk goes on, or waits for
/// the program when it is [`crate::program::Active::resting`].
fn live_next(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    use crate::program::{Active, At, Due, End, ProgramId, failed, note};
    let test = ctx.test.ok_or_else(lost_place)?;
    let depth = section.frames.len();
    let Some(active) = run.program.as_mut().filter(|active| active.test == test) else {
        if let Some(old) = run.program.take().filter(|old| old.at != At::Done) {
            out.push(Effect::Program(crate::program::Effect::Cancel(old.id)));
        }
        run.programs_started += 1;
        let id = ProgramId(run.programs_started);
        run.program = Some(Active::new(id, test));
        out.push(Effect::Program(crate::program::Effect::Launch { id, test }));
        return Ok(false);
    };
    let stop = match active.due.take() {
        None => None,
        Some(Due::Refused(step, why)) => {
            let cause = Detail {
                kind: "line_refused".to_owned(),
                text: Some(why.korean),
            };
            record(out, failed(step, cause));
            Some(Stop::Error)
        }
        // What the line decided as it was taken is looked at before the program is answered.
        Some(Due::Entry(entry)) => {
            slots::add_live(run, cx, section, *entry, out)?;
            return Ok(false);
        }
        Some(Due::Note(step, label, text)) => {
            record(out, note(step, label, text, run.now, cx.clock()));
            None
        }
        Some(Due::Ended(_, End::Returned)) => None,
        Some(Due::Ended(step, End::Asserted { text, .. })) => {
            let label = "assert".to_owned();
            record(out, note(step.clone(), label, text, run.now, cx.clock()));
            let judged = Judgement::bare(Verdict::Fail);
            verdict(out, cx, step, Mode::Expect, judged);
            Some(Stop::Failure)
        }
        Some(Due::Ended(step, End::Failed { why, .. })) => {
            record(out, failed(step, why));
            Some(Stop::Error)
        }
    };
    if let Some(stop) = stop {
        run_stop(run, cx, section, ctx, stop, Some(Vec::new()), out)?;
        return Ok(false);
    }
    let active = run.program.as_mut().ok_or_else(lost_place)?;
    match active.at {
        At::Thinking => {
            active.resting = true;
            Ok(false)
        }
        At::Closing { depth: to, .. } if depth > to => Ok(true),
        At::Working { ticket } | At::Closing { ticket, .. } => {
            active.note(out);
            let value = match run.slots.get(hbs_plan::program::live::VALUE) {
                Slot::Filled(filled) if active.reads => Some(filled.value.clone()),
                _ => None,
            };
            let answer = active.answer(ticket, value);
            out.push(answer);
            Ok(false)
        }
        At::Done => Ok(true),
    }
}

/// One step of the top frame of a part. `true` when an identity mismatch ended the walk.
fn part_step(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    watches: &mut [Watcher],
    handles: &mut Vec<(SlotId, HandleState)>,
    out: &mut Vec<Effect>,
) -> Result<bool, EngineError> {
    if matches!(section.part, Part::Teardown | Part::FileTeardown) {
        let deadline = match section.deadline {
            Some(deadline) => deadline,
            None => {
                let deadline = crate::session::after(run.now, crate::TEARDOWN_LIMIT_MS)?;
                section.deadline = Some(deadline);
                deadline
            }
        };
        run.teardown_at = Some(deadline);
    } else {
        run.teardown_at = None;
    }
    let Some(frame) = section.frames.last_mut() else {
        run.teardown_at = None;
        return Ok(false);
    };
    // A step's slot (ADR 0067): it opens before the step's first line, and it ends after the
    // step's last line.
    match frame.slot.as_deref().map(|slot| slot.phase) {
        Some(SlotPhase::Opening) => {
            if !slots::opening(run, cx, section, out)? {
                return Ok(false);
            }
            // A line of the slot that erred as it opened stops the part before the step's
            // first line (J192 judgment 7).
            if slots::top_erred(section)? {
                return Ok(false);
            }
            // The step's first line begins now, before the first samples of its slot's lines.
            return part_step(run, cx, section, ctx, watches, handles, out);
        }
        Some(SlotPhase::Ending) => {
            slots::ending(run, cx, section, ctx, watches, out)?;
            return Ok(false);
        }
        _ => {}
    }
    let frame = top(section)?;
    let nodes = block(cx, &frame.path)?;
    let Some(node) = nodes.get(frame.next) else {
        if ctx.live && ctx.part == Part::Body && !live_next(run, cx, section, ctx, out)? {
            return Ok(false);
        }
        if slots::lines_ended(section, run.now)? {
            slots::ending(run, cx, section, ctx, watches, out)?;
            return Ok(false);
        }
        let Some(frame) = section.frames.pop() else {
            return Err(lost_place());
        };
        if let Some(scope) = frame.scope {
            leave(
                out,
                scope.step,
                scope.kind,
                Flow::RanToEnd,
                run.now,
                cx.clock(),
            );
            after_child(run, cx, section, ctx, out)?;
        }
        return Ok(false);
    };
    let iters = iters(&section.frames);
    let work = std::mem::replace(&mut top(section)?.work, Work::Start);
    match work {
        Work::Start => {
            if run.control.stops == 0
                && !section.part.goes_on()
                && !matches!(
                    node.kind,
                    PlanNodeKind::Repeat { .. } | PlanNodeKind::ForEach { .. }
                )
                && let Some(debug) = &mut run.debug
            {
                let parents = section
                    .frames
                    .iter()
                    .filter_map(|f| f.scope.as_ref())
                    .filter(|s| matches!(s.kind, ScopeKind::Step | ScopeKind::Call))
                    .map(|s| s.step.clone())
                    .collect();
                let site = crate::debug::Site {
                    owner: ctx.owner,
                    parents,
                    step: rewrite(&node.step, &iters),
                };
                if debug.visit(&node.step, site, run.now)? {
                    run.control.pause_requested = true;
                    return Ok(false);
                }
            }
            slots::note_line(section, rewrite(&node.step, &iters), run.now)?;
            begin(run, cx, section, ctx, node, &iters, handles, out)?;
            // A slot step's slot opens at once (ADR 0067): its step's first line begins before
            // the first samples of its lines.
            if section
                .frames
                .last()
                .and_then(|frame| frame.slot.as_deref())
                .is_some_and(|slot| slot.phase == SlotPhase::Opening)
            {
                return part_step(run, cx, section, ctx, watches, handles, out);
            }
        }
        Work::Acting(mut action) => match action_step(run, cx, &mut action, ctx.owner, out)? {
            Progress::Waiting | Progress::Again => {
                let frame = top(section)?;
                // The action is sent now: the event lines of its windows without a delay know
                // their `js`, and an item that races the answer counts (FR judgment D-2).
                if matches!(action.state, Acting::Sent)
                    && let Some(arming) = frame.armed.as_deref_mut()
                {
                    for line in &mut arming.lines {
                        line.sent(run.now);
                    }
                }
                frame.work = Work::Acting(action);
            }
            Progress::Refused => not_done(run, cx, section, ctx, node, &iters, out)?,
            Progress::Mismatch => return Ok(true),
        },
        Work::Waiting { start, due } => {
            if run.now >= due {
                record(
                    out,
                    EventBody::Wait(WaitEvent {
                        step: rewrite(&node.step, &iters),
                        t: TimeSpan {
                            start,
                            end: run.now,
                        },
                        clock: cx.clock(),
                        late: Some(run.now.0.saturating_sub(due.0)),
                        until_met: false,
                    }),
                );
                done(section);
            } else {
                top(section)?.work = Work::Waiting { start, due };
                let found = candidates(watches, Some(section));
                wait_for(run, &found, Some(due), out)?;
            }
        }
        // A person line (FX-ASK1): on a run whose clock is real the wait ends at `until` without
        // an answer; else the request is given (again, after a pause or a stop withdrew it). A
        // simulated run asks no time to pass while a person answers.
        Work::Person(person) => {
            if !cx.simulated() && run.now >= person.until {
                return person_finished(
                    run,
                    cx,
                    section,
                    ctx,
                    *person,
                    OperatorAnswer::Timeout,
                    out,
                )
                .map(|()| false);
            }
            out.push(Effect::Person(crate::PersonRequest {
                step: person.step.clone(),
                line: person.line,
                text: person.text.clone(),
                until: person.until,
                limit_ms: person.limit_ms,
            }));
            run.pending = Pending::Person {
                until: person.until,
            };
            top(section)?.work = Work::Person(person);
        }
        Work::Until(polled) => {
            if polled.line.decided() {
                done(section);
            } else {
                top(section)?.work = Work::Until(polled);
                let found = candidates(watches, Some(section));
                wait_for(run, &found, None, out)?;
            }
        }
        Work::Windows(windows) => {
            let ended = windows
                .iter()
                .all(|window| window.decided() && (!window.full || run.now >= window.end));
            if ended {
                done(section);
            } else {
                // A `full` window whose lines are all judged ends at `je` (E10); an event line
                // is judged at its `je` when nothing decided it before (E6, E7).
                let full = windows
                    .iter()
                    .filter(|window| window.full && window.decided() && run.now < window.end)
                    .map(|window| window.end);
                let events = windows
                    .iter()
                    .flat_map(|window| &window.lines)
                    .filter_map(|line| match line {
                        Watcher::Event(line) if !line.decided() => line.end(),
                        _ => None,
                    })
                    .filter(|end| *end > run.now);
                let target = full.chain(events).min();
                top(section)?.work = Work::Windows(windows);
                let found = candidates(watches, Some(section));
                wait_for(run, &found, target, out)?;
            }
        }
        Work::Arming(then) => {
            let frame = top(section)?;
            let arming = frame.armed.as_deref_mut().ok_or_else(lost_place)?;
            if arming_step(run, cx, arming, out)? {
                frame.work = Work::Arming(then);
                return Ok(false);
            }
            // Armed: the node goes on (E1). A window that opens now counts from the instant
            // after the last barrier's answer.
            match then {
                Then::Act(action) => frame.work = Work::Acting(action),
                Then::Block => {
                    let PlanNodeKind::Window(window) = &node.kind else {
                        return Err(lost_place());
                    };
                    let (s, d) = (run.now, run.now);
                    open_node_windows(
                        run,
                        cx,
                        section,
                        ctx,
                        std::slice::from_ref(window),
                        (s, d),
                        &iters,
                        out,
                    )?;
                }
                Then::Call => {
                    let PlanNodeKind::Call(call) = &node.kind else {
                        return Err(lost_place());
                    };
                    let (s, d) = (run.now, run.now);
                    open_node_windows(run, cx, section, ctx, &call.windows, (s, d), &iters, out)?;
                }
                Then::Start => start_node(run, cx, section, ctx, node, &iters, handles, out)?,
                // A slot's arming is its own phase (ADR 0067, `slots::opening` and
                // `slots::ending`): it never stands here.
                Then::Slot | Then::Prepare => return Err(lost_place()),
            }
        }
        other => {
            top(section)?.work = other;
            return Err(lost_place());
        }
    }
    Ok(false)
}

/// A child frame was left: the node that opened it goes on (a `call` opens its windows, a loop
/// its next round).
fn after_child(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let iters = iters(&section.frames);
    let frame = top(section)?;
    let nodes = block(cx, &frame.path)?;
    let node = nodes.get(frame.next).ok_or_else(lost_place)?;
    match std::mem::replace(&mut frame.work, Work::Start) {
        Work::Inside => match &node.kind {
            PlanNodeKind::Call(call) if !call.windows.is_empty() => {
                // A call window counts from the instant the call ended (design 6.5); its event
                // lines are armed first (E1).
                let lines = event_lines(run, cx, &call.windows, &iters)?;
                if lines.is_empty() {
                    let (s, d) = (run.now, run.now);
                    open_node_windows(run, cx, section, ctx, &call.windows, (s, d), &iters, out)?;
                } else {
                    let frame = top(section)?;
                    frame.armed = Some(Box::new(Arming::new(lines)));
                    frame.work = Work::Arming(Then::Call);
                }
            }
            _ => done(section),
        },
        Work::Looping {
            index,
            count,
            values,
        } => {
            if index < count {
                round(
                    run,
                    cx,
                    section,
                    node,
                    &iters,
                    index + 1,
                    count,
                    values,
                    out,
                )?;
            } else {
                done(section);
            }
        }
        other => {
            frame.work = other;
            return Err(lost_place());
        }
    }
    Ok(())
}

/// Enters round `index` of a loop node and pushes its frame (S1).
#[expect(
    clippy::too_many_arguments,
    reason = "a round is the loop node, its place in the part and its count and values"
)]
fn round(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    node: &PlanNode,
    iters: &[Iter],
    index: u32,
    count: u32,
    values: Vec<Filled>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let iter = Iter {
        depth: node.step.path.len(),
        index,
    };
    let mut rounds = iters.to_vec();
    rounds.push(iter);
    let step = rewrite(&node.step, &rounds);
    // What the round's `let` lines and inner loops named in an earlier round is not this round's
    // (package UXR-W3J, fix rounds 1 and 2): a halt shows them not reached until they run again in
    // it (an inner loop's variable until its own round). The walk reads them as before. The
    // loop's own variable is set below, which clears its mark.
    let mut named = Vec::new();
    names_in(std::slice::from_ref(node), &mut named);
    for slot in named {
        run.slots.begin_round(slot);
    }
    let mut vars = Vec::new();
    if let PlanNodeKind::ForEach { slot, .. } = &node.kind {
        let filled = values
            .get(index.saturating_sub(1) as usize)
            .cloned()
            .ok_or_else(lost_place)?;
        vars.push((slot_name(cx, *slot)?, filled.value.clone().into()));
        run.slots.set(*slot, Slot::Filled(filled));
    }
    enter(
        out,
        cx,
        step.clone(),
        ScopeKind::Iteration,
        None,
        Some(IterInfo {
            index,
            count: Some(count),
            vars,
        }),
        run.now,
    );
    let frame = top(section)?;
    frame.work = Work::Looping {
        index,
        count,
        values,
    };
    let mut path = frame.path.clone();
    path.at.push(frame.next);
    section.frames.push(Frame {
        path,
        next: 0,
        work: Work::Start,
        scope: Some(Scope {
            kind: ScopeKind::Iteration,
            step,
            iter: Some(iter),
        }),
        armed: None,
        slot: None,
        chain: None,
    });
    Ok(())
}

/// Pushes the frame of a `step` or a `call`.
fn inside(section: &mut Section, kind: ScopeKind, step: StepRef) -> Result<(), EngineError> {
    let frame = top(section)?;
    frame.work = Work::Inside;
    let mut path = frame.path.clone();
    path.at.push(frame.next);
    section.frames.push(Frame {
        path,
        next: 0,
        work: Work::Start,
        scope: Some(Scope {
            kind,
            step,
            iter: None,
        }),
        armed: None,
        slot: None,
        chain: None,
    });
    Ok(())
}

/// The duration a value gives, in ns: a time that is a whole number of ns from 0 to `u64` ns.
fn nanos(value: &Value) -> Option<Nanos> {
    match value {
        Value::Quantity(quantity) => quantity.to_nanos().ok(),
        _ => None,
    }
}

/// The duration a plan value gives now. A name that holds no value answers why (X3). A value
/// that is no duration (a negative time a `let` read, decision 47's C9) errs as a name the run
/// could not fill does (16.25 #8): it is never clipped to a duration the node could run with.
/// The planner checks every value it knows, so only a name the run fills meets this.
fn duration_now(value: &PlanValue, slots: &value::Slots) -> Result<Nanos, Unfilled> {
    let resolved = value::resolve(value, slots)?;
    nanos(&resolved.value).ok_or(Unfilled::Errored)
}

/// Every time of `windows` (each length, delay and `for` hold) is a duration now
/// ([`duration_now`]), checked when their node begins, before anything of it is sent.
fn times_of_windows(windows: &[PlanWindow], slots: &value::Slots) -> Result<(), Unfilled> {
    for window in windows {
        let holds = window.entries.iter().filter_map(|entry| match entry {
            WindowEntry::Observer(observer) => observer.hold.as_ref(),
            // An ordered expectation has no hold (ADR 0067).
            WindowEntry::Let(_) | WindowEntry::Ordered(_) => None,
        });
        for time in std::iter::once(&window.length)
            .chain(&window.delay)
            .chain(holds)
        {
            duration_now(time, slots)?;
        }
    }
    Ok(())
}

/// The rounds a `repeat` count gives: a whole number from 0 to `MAX_REPEAT`, the planner's
/// bound (`repeat-limit`). `None` for any other value: a count a `let` read below 0 or above the
/// bound is the node's error (decision 47's C9), never 0 rounds or the bound.
fn rounds(value: &Value) -> Option<u32> {
    match value {
        Value::Int(count) => u32::try_from(*count)
            .ok()
            .filter(|count| *count <= MAX_REPEAT),
        _ => None,
    }
}

fn errored() -> Judgement {
    Judgement::bare_error()
}

/// The node does not run because a name it reads holds no value (X3), or because a value it
/// reads is outside its place (a `repeat` count, a time: decision 47's C9, as an erred name):
/// its judging lines are not evaluated (the `let` failed) or err (the `let` erred, the value is
/// outside); an erring node errs in its part.
#[expect(
    clippy::too_many_arguments,
    reason = "the node, its place in the part and why its value is missing"
)]
fn unfilled(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    why: Unfilled,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let lines = node_lines(node, iters);
    // A node without a judging line has no line to err on: its error is a `node_error` line
    // (`hbs_record.md` events table, FR-FNA-4), so that the test or the cleanup is no pass.
    let error = match why {
        Unfilled::Errored if lines.is_empty() => node_error(cx, node, iters, &run.slots)?,
        _ => None,
    };
    // The `let` lines of the node do not run either: their names hold no value, for the same
    // reason (X3).
    forget(run, node, why);
    match why {
        Unfilled::Failed => {
            not_evaluated(out, lines, NotEvaluatedReason::EarlierFailure);
            done(section);
            Ok(())
        }
        Unfilled::Errored => {
            // Only a part that stops notes what stopped it (fix round 2, F3): a cleanup goes on
            // and never takes the notes.
            let stops = !ctx.part.goes_on();
            if stops {
                section.note_at(rewrite(&node.step, iters));
            }
            for (step, mode) in lines {
                if stops {
                    section.note_line(step.clone());
                }
                verdict(out, cx, step, mode, errored());
            }
            if let Some(error) = error {
                record(out, EventBody::NodeError(error));
            }
            if ctx.part.goes_on()
                || !stop_now(run, cx, section, ctx, Stop::Error, Some(Vec::new()), out)?
            {
                done(section);
            }
            Ok(())
        }
    }
}

/// The `node_error` line of a `wait`, a `repeat` or a `for each` that cannot run (FR-FNA-4,
/// `hbs_record.md` events table): its own step, its phase, and the mechanical cause with the
/// value when one is known. A name that holds no value (X3) is `value_unavailable` with the name
/// and no value; a value outside the place is `invalid_duration` (a `wait` time that is no
/// duration, such as a negative one) or `invalid_count` (a `repeat` count outside 0 to
/// `MAX_REPEAT`) with the value as read. Nothing is clipped and nothing is filled in. `None` for
/// every other node: it has judging lines, or another line says its error.
fn node_error(
    cx: &Context,
    node: &PlanNode,
    iters: &[Iter],
    slots: &value::Slots,
) -> Result<Option<hbs_record::NodeErrorEvent>, EngineError> {
    let cause = |kind: &str, text: Option<String>| Detail {
        kind: kind.to_owned(),
        text,
    };
    let unavailable = |value: &PlanValue| -> Result<Detail, EngineError> {
        let text = match value {
            PlanValue::Slot(slot) => Some(format!("${}", slot_name(cx, *slot)?.as_str())),
            _ => None,
        };
        Ok(cause("value_unavailable", text))
    };
    let (phase, cause, value) = match &node.kind {
        PlanNodeKind::Wait { duration } => match value::resolve(duration, slots) {
            Err(_) => (hbs_record::NodePhase::Wait, unavailable(duration)?, None),
            Ok(resolved) => (
                hbs_record::NodePhase::Wait,
                cause("invalid_duration", None),
                Some(resolved.value),
            ),
        },
        // An `operator` whose text holds no value (FX-ASK1): its text is unavailable.
        PlanNodeKind::Operator { text } => {
            (hbs_record::NodePhase::Operator, unavailable(text)?, None)
        }
        PlanNodeKind::Repeat { count, .. } => match value::resolve(count, slots) {
            Err(_) => (hbs_record::NodePhase::Repeat, unavailable(count)?, None),
            Ok(resolved) => (
                hbs_record::NodePhase::Repeat,
                cause("invalid_count", None),
                Some(resolved.value),
            ),
        },
        PlanNodeKind::ForEach { values, .. } => {
            let Some(missing) = values
                .iter()
                .find(|value| value::resolve(value, slots).is_err())
            else {
                return Ok(None);
            };
            (hbs_record::NodePhase::ForEach, unavailable(missing)?, None)
        }
        _ => return Ok(None),
    };
    Ok(Some(hbs_record::NodeErrorEvent {
        step: rewrite(&node.step, iters),
        phase,
        cause,
        value: value.map(hbs_record::LineValue::Known),
    }))
}

/// The slots the lines of `nodes` name (UXR-C4): their `let` lines ([`lets_of`]) and the
/// variables of their `for each` lines, the nodes inside them included.
fn names_in(nodes: &[PlanNode], out: &mut Vec<SlotId>) {
    for node in nodes {
        lets_of(node, out);
        loop_variables(node, out);
    }
}

fn loop_variables(node: &PlanNode, out: &mut Vec<SlotId>) {
    if let PlanNodeKind::ForEach { slot, .. } = &node.kind {
        out.push(*slot);
    }
    for inner in children(node).unwrap_or_default() {
        loop_variables(inner, out);
    }
}

/// The slots of the `let` lines of a node: its own, its windows', the nodes inside it.
fn lets_of(node: &PlanNode, out: &mut Vec<SlotId>) {
    let windowed = |windows: &[PlanWindow], out: &mut Vec<SlotId>| {
        for window in windows {
            window_lets(window, out);
        }
    };
    match &node.kind {
        PlanNodeKind::Let { slot, .. } => out.push(*slot),
        PlanNodeKind::Invoke(invoke) => windowed(&invoke.windows, out),
        PlanNodeKind::Window(window) => window_lets(window, out),
        PlanNodeKind::Start(start) => windowed(&start.windows, out),
        PlanNodeKind::StartSession(start) => windowed(&start.windows, out),
        PlanNodeKind::Update(update) => windowed(&update.windows, out),
        PlanNodeKind::Call(call) => {
            for inner in &call.nodes {
                lets_of(inner, out);
            }
            windowed(&call.windows, out);
        }
        PlanNodeKind::Step(PlanStep { slot, nodes, .. }) => {
            if let Some(slot) = slot {
                slots::planned_lets(slot, out);
            }
            for inner in nodes {
                lets_of(inner, out);
            }
        }
        PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
            for inner in nodes {
                lets_of(inner, out);
            }
        }
        _ => {}
    }
}

fn window_lets(window: &PlanWindow, out: &mut Vec<SlotId>) {
    for entry in &window.entries {
        if let WindowEntry::Let(planned) = entry {
            out.push(planned.slot);
        }
    }
}

/// The `let` lines of `node` did not run: each name holds no value, and why (X3). A value an
/// earlier round of a loop gave is no value of this one.
fn forget(run: &mut Run, node: &PlanNode, why: Unfilled) {
    let mut slots = Vec::new();
    lets_of(node, &mut slots);
    for slot in slots {
        run.slots.set(slot, Slot::Missing(why));
    }
}

/// A node that did not end `done` (an action, a read, a refusal): in a setup or the body it
/// stops them; in a teardown the judging lines of the node are not evaluated and the next node
/// runs (section 5.5).
fn not_done(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let lines = node_lines(node, iters);
    if ctx.part.goes_on() {
        not_evaluated(out, lines, NotEvaluatedReason::EarlierError);
        done(section);
        return Ok(());
    }
    section.note_at(rewrite(&node.step, iters));
    if !stop_now(run, cx, section, ctx, Stop::Error, Some(lines), out)? {
        done(section);
    }
    Ok(())
}

/// A judging line outside a window gave `verdict`: it stops its part, or the next node runs.
fn judged_line(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    judged: Verdict,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    match stop_of(ctx, judged, false) {
        Some(stop) => {
            // Every caller wrote the line's verdict right before (UXR-C4: the line that stopped).
            if let Some(step) = out.iter().rev().find_map(|effect| match effect {
                Effect::Record(EventBody::Verdict(line)) => Some(line.step.clone()),
                _ => None,
            }) {
                section.note_line(step);
            }
            if !stop_now(run, cx, section, ctx, stop, Some(Vec::new()), out)? {
                done(section);
            }
        }
        None => done(section),
    }
    Ok(())
}

/// The action of a session's line.
fn session_action(step: StepRef, line: SessionLine, slot: SlotId) -> ActionLine {
    ActionLine {
        site: ActionSite::Script(step),
        role: line.role.clone(),
        verb: line.session.clone(),
        args: line.args.clone(),
        release: line.release,
        session: Some(Box::new((line, slot))),
    }
}

/// A session's start or update before the guard.
fn admit_session(
    run: &Run,
    cx: &Context,
    line: &ActionLine,
    step: &StepRef,
) -> Result<Result<Admitted, Refusal>, EngineError> {
    let (session, _) = line.session.as_deref().ok_or_else(lost_place)?;
    let ask = cx.ask(&run.opened, run.session.as_ref(), &session.role)?;
    let declared = ask
        .kind
        .resources
        .session(&session.session)
        .ok_or_else(|| mismatch(&session.role))?;
    let update = session.op == ResourceOp::Update;
    Ok(guard::admit_session(
        &ask,
        declared,
        (session.serial, update),
        &session.args,
        step,
        run.identified,
    ))
}

/// Sends the stop of `live`, at the line `step` or as the engine's release (`at`: the scope's
/// step): the action that waits for its answer.
fn stop_session(
    run: &mut Run,
    cx: &Context,
    live: live::LiveSession,
    (step, at, release): (Option<StepRef>, StepRef, bool),
    out: &mut Vec<Effect>,
) -> Result<Box<Action>, EngineError> {
    let slot = live.slot;
    let line = SessionLine {
        step,
        op: ResourceOp::Stop,
        role: live.role,
        session: live.session,
        serial: live.serial,
        handle: live.handle,
        args: Vec::new(),
        release,
    };
    let ask = cx.ask(&run.opened, run.session.as_ref(), &line.role)?;
    let declared = ask
        .kind
        .resources
        .session(&line.session)
        .ok_or_else(|| mismatch(&line.role))?;
    let cleared = guard::session_stop(&ask, declared, line.serial, line.step.clone());
    let action = session_action(at, line, slot);
    let call = action.record_line(Vec::new(), run.now);
    run.emit(cx, cleared, call, out)?;
    Ok(Box::new(Action {
        line: action,
        state: Acting::Sent,
    }))
}

/// An action the guard answered: once it is let through, the event lines of its windows are armed
/// before it is sent (E1); a refusal is its line, and the node did not end `done`.
#[expect(
    clippy::too_many_arguments,
    reason = "the node, its place in the part, and the guard's answer"
)]
fn begin_action(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    (line, admitted): (ActionLine, Result<Admitted, Refusal>),
    windows: &[PlanWindow],
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    match admitted {
        Ok(admitted) => {
            let action = Box::new(Action {
                line,
                state: Acting::Admitted(admitted),
            });
            let lines = event_lines(run, cx, windows, iters)?;
            let frame = top(section)?;
            if lines.is_empty() {
                frame.work = Work::Acting(action);
            } else {
                frame.armed = Some(Box::new(Arming::new(lines)));
                frame.work = Work::Arming(Then::Act(action));
            }
            Ok(())
        }
        Err(Refusal::Refused(error)) => {
            refused_action(out, cx, run.now, &line, error);
            not_done(run, cx, section, ctx, node, iters, out)
        }
        Err(Refusal::Undeclared) => Err(mismatch(&line.role)),
    }
}

/// Begins the current node of the top frame.
#[expect(
    clippy::too_many_arguments,
    reason = "the node, its place in the part, and the run's handles"
)]
fn begin(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    handles: &mut Vec<(SlotId, HandleState)>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let step = rewrite(&node.step, iters);
    // How the slot before it in this list ended (ADR 0067): a slot step on the grid starts from
    // it; any other node ends the chain.
    let chain = top(section)?.chain.take();
    match &node.kind {
        PlanNodeKind::Invoke(invoke) => {
            let args = match value::resolve_args(&invoke.args, &run.slots) {
                Ok((args, _)) => args,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            if let Err(why) = times_of_windows(&invoke.windows, &run.slots) {
                return unfilled(run, cx, section, ctx, node, iters, why, out);
            }
            let ask = cx.ask(&run.opened, run.session.as_ref(), &invoke.role)?;
            let verb = ask
                .kind
                .verb(&invoke.verb)
                .ok_or_else(|| mismatch(&invoke.role))?;
            let line = ActionLine {
                site: ActionSite::Script(step.clone()),
                role: invoke.role.clone(),
                verb: invoke.verb.clone(),
                args: args.clone(),
                release: false,
                session: None,
            };
            let admitted = guard::admit(
                &ask,
                verb,
                invoke.vendor.as_ref(),
                &args,
                Some(&step),
                run.identified,
            );
            begin_action(
                run,
                cx,
                section,
                ctx,
                node,
                iters,
                (line, admitted),
                &invoke.windows,
                out,
            )?;
        }
        PlanNodeKind::StartSession(start) => {
            run.begin_handle(start.slot);
            let args = match value::resolve_args(&start.args, &run.slots) {
                Ok((args, _)) => args,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            if let Err(why) = times_of_windows(&start.windows, &run.slots) {
                return unfilled(run, cx, section, ctx, node, iters, why, out);
            }
            let line = SessionLine {
                step: Some(step.clone()),
                op: ResourceOp::Start,
                role: start.role.clone(),
                session: start.session.clone(),
                serial: run.next_session()?,
                handle: slot_name(cx, start.slot)?,
                args,
                release: false,
            };
            let line = session_action(step.clone(), line, start.slot);
            let admitted = admit_session(run, cx, &line, &step)?;
            begin_action(
                run,
                cx,
                section,
                ctx,
                node,
                iters,
                (line, admitted),
                &start.windows,
                out,
            )?;
        }
        PlanNodeKind::Update(update) => {
            let Some(live) = run.handle_session(update.slot).cloned() else {
                // The handle's start took none (H3).
                resource(
                    out,
                    Resource {
                        step: Some(step),
                        op: ResourceOp::Update,
                        handle: slot_name(cx, update.slot)?,
                        reading: None,
                        outcome: ResourceOutcome::NotStarted,
                        release: false,
                        path: None,
                        items: None,
                        detail: None,
                        session: None,
                    },
                );
                return not_done(run, cx, section, ctx, node, iters, out);
            };
            let args = match value::resolve_args(&update.args, &run.slots) {
                Ok((args, _)) => args,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            if let Err(why) = times_of_windows(&update.windows, &run.slots) {
                return unfilled(run, cx, section, ctx, node, iters, why, out);
            }
            let line = SessionLine {
                step: Some(step.clone()),
                op: ResourceOp::Update,
                role: live.role,
                session: live.session,
                serial: live.serial,
                handle: live.handle,
                args,
                release: false,
            };
            let line = session_action(step.clone(), line, update.slot);
            let admitted = admit_session(run, cx, &line, &step)?;
            begin_action(
                run,
                cx,
                section,
                ctx,
                node,
                iters,
                (line, admitted),
                &update.windows,
                out,
            )?;
        }
        PlanNodeKind::Wait { duration } => {
            let duration = match duration_now(duration, &run.slots) {
                Ok(duration) => duration,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            // Times beyond `u64` ns cannot be asked for: the engine clock ends there.
            let due = Nanos(run.now.0.saturating_add(duration.0));
            top(section)?.work = Work::Waiting {
                start: run.now,
                due,
            };
        }
        // A person line (FX-ASK1): its text as the run shows it, and the wait for the answer,
        // as long as the pause limit (the engine constant the DUT profile only shortens).
        PlanNodeKind::Ask { text } | PlanNodeKind::Operator { text } => {
            let shown = match value::resolve(text, &run.slots) {
                Ok(resolved) => match resolved.value {
                    Value::Text(shown) => shown,
                    // The plan types the text as a text; anything else is no text to show.
                    _ => {
                        return unfilled(
                            run,
                            cx,
                            section,
                            ctx,
                            node,
                            iters,
                            Unfilled::Errored,
                            out,
                        );
                    }
                },
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            let line = match node.kind {
                PlanNodeKind::Ask { .. } => crate::PersonLine::Ask,
                _ => crate::PersonLine::Operator,
            };
            let until = crate::session::duration_deadline(
                run.now,
                cx.dut.pause_limit.as_ref(),
                crate::PAUSE_LIMIT_MS,
            )?;
            let limit_ms = until.0.saturating_sub(run.now.0) / 1_000_000;
            top(section)?.work = Work::Person(Box::new(PersonWork {
                step,
                line,
                text: shown,
                asked: run.now,
                until,
                limit_ms,
            }));
        }
        PlanNodeKind::Check(observation) => {
            let (test, weak) = match value::resolve_test(&observation.test, &run.slots) {
                Ok(resolved) => resolved,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            let weak = operand_ground(weak, &run.slots, &observation.test);
            match &observation.source {
                ObservedSource::Code {
                    id, args, roles, ..
                } => {
                    let computed = value::computed_of(args, &run.slots);
                    let (args, _) = match value::resolve_args(args, &run.slots) {
                        Ok(a) => a,
                        Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                    };
                    run.begin_command(
                        cx,
                        crate::command::Bound {
                            id,
                            args,
                            roles,
                            computed,
                        },
                        step,
                        ctx.owner,
                        out,
                    )?;
                    top(section)?.work = Work::Checking(Box::new((test, weak)));
                }
                source @ (ObservedSource::Reading(_) | ObservedSource::Handle(_)) => {
                    let level = Level::of(cx, source)?;
                    let args = match value::resolve_args(&level.args, &run.slots) {
                        Ok((args, _)) => args,
                        Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                    };
                    let asked = ask_level(
                        run,
                        cx,
                        &level.role,
                        &level.reading,
                        &args,
                        level.handle,
                        ReadCause::Line,
                        CallCause::Line,
                        step.clone(),
                        out,
                    )?;
                    match asked {
                        Asked::Call => {
                            top(section)?.work = Work::Checking(Box::new((test, weak)));
                        }
                        Asked::Refused => {
                            verdict(out, cx, step, Mode::Expect, errored());
                            judged_line(run, cx, section, ctx, Verdict::Error, out)?;
                        }
                        // The state of a session: judged at once, by what the engine knows.
                        Asked::State(received, learned) => {
                            let against = Against {
                                field: &level.field,
                                not_known: &level.not_known,
                                test: &test,
                                weak_operand: weak,
                            };
                            let at = TimeSpan {
                                start: learned,
                                end: learned,
                            };
                            let judged = judge::check(against, &received, at);
                            let verdict_of = judged.verdict;
                            verdict(out, cx, step, Mode::Expect, judged);
                            judged_line(run, cx, section, ctx, verdict_of, out)?;
                        }
                    }
                }
                ObservedSource::Slot(slot) => {
                    let judged = slot_check(&run.slots, *slot, &test, weak);
                    let verdict_of = judged.verdict;
                    verdict(out, cx, step, Mode::Expect, judged);
                    judged_line(run, cx, section, ctx, verdict_of, out)?;
                }
                _ => return Err(lost_place()),
            }
        }
        PlanNodeKind::Step(planned) => {
            // The length of its slot (ADR 0067), a time now: a name that holds none is the
            // node's, as a `wait`'s is (X3).
            let length = match &planned.slot {
                Some(slot) => match duration_now(&slot.length, &run.slots) {
                    Ok(length) => Some((slot, length)),
                    Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                },
                None => None,
            };
            enter(
                out,
                cx,
                step.clone(),
                ScopeKind::Step,
                planned.title.clone(),
                None,
                run.now,
            );
            inside(section, ScopeKind::Step, step)?;
            if let Some((slot, length)) = length {
                slots::begin(run, cx, section, slot, length, chain, iters)?;
            }
        }
        PlanNodeKind::Call(call) => {
            if let Err(why) = times_of_windows(&call.windows, &run.slots) {
                return unfilled(run, cx, section, ctx, node, iters, why, out);
            }
            if let hbs_plan::CallOrigin::Code { id } = &call.origin {
                let computed = value::computed_of(&call.args, &run.slots);
                let (args, _) = match value::resolve_args(&call.args, &run.slots) {
                    Ok(a) => a,
                    Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                };
                enter(
                    out,
                    cx,
                    step.clone(),
                    ScopeKind::Call,
                    Some(call.name.as_str().to_owned()),
                    None,
                    run.now,
                );
                inside(section, ScopeKind::Call, step.clone())?;
                return run.begin_command(
                    cx,
                    crate::command::Bound {
                        id,
                        args,
                        roles: &call.roles,
                        computed,
                    },
                    step,
                    ctx.owner,
                    out,
                );
            }
            enter(
                out,
                cx,
                step.clone(),
                ScopeKind::Call,
                Some(call.name.as_str().to_owned()),
                None,
                run.now,
            );
            inside(section, ScopeKind::Call, step)?;
        }
        PlanNodeKind::WaitUntil {
            observation,
            timeout,
        } => {
            let resolved = value::resolve_test(&observation.test, &run.slots).and_then(|test| {
                let timeout = duration_now(timeout, &run.slots)?;
                Ok((test, timeout))
            });
            let ((test, weak), timeout) = match resolved {
                Ok(resolved) => resolved,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            let level = Level::of(cx, &observation.source)?;
            let args = match value::resolve_args(&level.args, &run.slots) {
                Ok((args, _)) => args,
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            let span = Span {
                start: run.now,
                end: Nanos(run.now.0.saturating_add(timeout.0)),
            };
            let polled = Polled {
                step,
                mode: Mode::WaitUntil,
                cause: ReadCause::WaitUntil,
                line: level.line(cx, Kind::Until, span, run.now)?,
                role: level.role,
                reading: level.reading,
                field: level.field,
                args,
                test,
                weak: operand_ground(weak, &run.slots, &observation.test),
                not_known: level.not_known,
                handle: level.handle,
                slot: None,
                deferred: false,
                kept: None,
            };
            top(section)?.work = Work::Until(Box::new(polled));
        }
        PlanNodeKind::Let { slot, reading } => match reading {
            ObservedSource::Code {
                id, args, roles, ..
            } => {
                let computed = value::computed_of(args, &run.slots);
                let (args, _) = match value::resolve_args(args, &run.slots) {
                    Ok(a) => a,
                    Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                };
                run.begin_command(
                    cx,
                    crate::command::Bound {
                        id,
                        args,
                        roles,
                        computed,
                    },
                    step,
                    ctx.owner,
                    out,
                )?;
                top(section)?.work = Work::Letting;
            }
            source @ (ObservedSource::Reading(_) | ObservedSource::Handle(_)) => {
                let level = Level::of(cx, source)?;
                let args = match value::resolve_args(&level.args, &run.slots) {
                    Ok((args, _)) => args,
                    Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                };
                let asked = ask_level(
                    run,
                    cx,
                    &level.role,
                    &level.reading,
                    &args,
                    level.handle,
                    ReadCause::Let,
                    CallCause::Line,
                    step,
                    out,
                )?;
                match asked {
                    Asked::Call => top(section)?.work = Work::Letting,
                    Asked::Refused => {
                        run.slots.set(*slot, Slot::Missing(Unfilled::Errored));
                        not_done(run, cx, section, ctx, node, iters, out)?;
                    }
                    Asked::State(received, learned) => {
                        let at = TimeSpan {
                            start: learned,
                            end: learned,
                        };
                        let_answered(run, cx, section, ctx, node, iters, &received, at, out)?;
                    }
                }
            }
            ObservedSource::Slot(from) => {
                let copied = run.slots.get(*from).clone();
                // The value a copy got is recorded as any `let`'s (FR-FNA-25, design 6.4): with
                // the name it came from and the origin that name holds. A name without a value
                // gives none, and no line: its own line or node error says why.
                if let Slot::Filled(filled) = &copied {
                    record(
                        out,
                        EventBody::Let(LetEvent {
                            step,
                            name: slot_name(cx, *slot)?,
                            source: LetSource::From(slot_name(cx, *from)?),
                            value: filled.value.clone().into(),
                            origin: filled.origin,
                            computed_from: filled.inputs.clone(),
                            evidence: None,
                            clock: None,
                        }),
                    );
                }
                run.slots.set(*slot, copied);
                done(section);
            }
            _ => return Err(lost_place()),
        },
        PlanNodeKind::Window(window) => {
            // A window at block position counts from the instant the run reached it, after the
            // barriers of its event lines (E1).
            let windows = std::slice::from_ref(window);
            if let Err(why) = times_of_windows(windows, &run.slots) {
                return unfilled(run, cx, section, ctx, node, iters, why, out);
            }
            let lines = event_lines(run, cx, windows, iters)?;
            if lines.is_empty() {
                let (s, d) = (run.now, run.now);
                open_node_windows(run, cx, section, ctx, windows, (s, d), iters, out)?;
            } else {
                let frame = top(section)?;
                frame.armed = Some(Box::new(Arming::new(lines)));
                frame.work = Work::Arming(Then::Block);
            }
        }
        PlanNodeKind::Start(start) => {
            if let Err(why) = times_of_windows(&start.windows, &run.slots) {
                return unfilled(run, cx, section, ctx, node, iters, why, out);
            }
            let lines = event_lines(run, cx, &start.windows, iters)?;
            if lines.is_empty() {
                start_node(run, cx, section, ctx, node, iters, handles, out)?;
            } else {
                let frame = top(section)?;
                frame.armed = Some(Box::new(Arming::new(lines)));
                frame.work = Work::Arming(Then::Start);
            }
        }
        PlanNodeKind::Stop { slot } if run.handle_session(*slot).is_some() => {
            let live = run.handle_session(*slot).cloned().ok_or_else(lost_place)?;
            let at = (Some(step.clone()), step, false);
            let action = stop_session(run, cx, live, at, out)?;
            top(section)?.work = Work::Acting(action);
        }
        PlanNodeKind::Stop { slot } => {
            let name = slot_name(cx, *slot)?;
            let (outcome, items) = match handle_state(handles, *slot) {
                Some(HandleState::Started(_, items) | HandleState::Stopped(items)) => {
                    set_handle(handles, *slot, HandleState::Stopped(items));
                    run.held.retain(|held| held.what != Holding::Handle(*slot));
                    (ResourceOutcome::Done, Some(items))
                }
                _ => (ResourceOutcome::NotStarted, None),
            };
            resource(
                out,
                Resource {
                    step: Some(step),
                    op: ResourceOp::Stop,
                    handle: name,
                    reading: None,
                    outcome,
                    release: false,
                    path: None,
                    items,
                    detail: None,
                    session: None,
                },
            );
            done(section);
        }
        PlanNodeKind::Attach { slot } => {
            let name = slot_name(cx, *slot)?;
            let session = run.handle_session(*slot).map(|live| live.serial);
            let (outcome, path, items) = match handle_state(handles, *slot) {
                // What a session saved is attached with it.
                _ if session.is_some() => (ResourceOutcome::Done, None, None),
                Some(HandleState::Started(_, items) | HandleState::Stopped(items)) => (
                    ResourceOutcome::Done,
                    Some(format!("attachments/{}.jsonl", name.as_str())),
                    Some(items),
                ),
                _ => (ResourceOutcome::NotStarted, None, None),
            };
            resource(
                out,
                Resource {
                    step: Some(step),
                    op: ResourceOp::Attach,
                    handle: name,
                    reading: None,
                    outcome,
                    release: false,
                    path,
                    items,
                    detail: None,
                    session,
                },
            );
            done(section);
        }
        PlanNodeKind::Repeat { count, .. } => {
            let count = match value::resolve(count, &run.slots).map(|count| rounds(&count.value)) {
                Ok(Some(count)) => count,
                Ok(None) => {
                    return unfilled(run, cx, section, ctx, node, iters, Unfilled::Errored, out);
                }
                Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
            };
            if count == 0 {
                done(section);
            } else {
                round(run, cx, section, node, iters, 1, count, Vec::new(), out)?;
            }
        }
        PlanNodeKind::ForEach { values, .. } => {
            let mut resolved = Vec::with_capacity(values.len());
            for value in values {
                match value::listed(value, &run.slots) {
                    Ok(filled) => resolved.push(filled),
                    Err(why) => return unfilled(run, cx, section, ctx, node, iters, why, out),
                }
            }
            let count = u32::try_from(resolved.len()).unwrap_or(u32::MAX);
            if count == 0 {
                done(section);
            } else {
                round(run, cx, section, node, iters, 1, count, resolved, out)?;
            }
        }
        _ => return Err(lost_place()),
    }
    Ok(())
}

/// A `start` whose event lines are armed (H3, B4): its stream is subscribed when no
/// subscription of it exists yet; an existing one is used as it ended.
#[expect(
    clippy::too_many_arguments,
    reason = "the start node, its place in the part, and the run's handles"
)]
fn start_node(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    handles: &mut Vec<(SlotId, HandleState)>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let PlanNodeKind::Start(start) = &node.kind else {
        return Err(lost_place());
    };
    let index = match find_stream(run, &start.role, &start.stream) {
        // The stream is subscribed already: no second subscription (B4).
        Some(index) => index,
        None => {
            if subscribe(run, cx, &start.role, &start.stream, out)? {
                top(section)?.work = Work::Subscribing;
                return Ok(());
            }
            // The guard refused the subscription: the start fails with that detail (H3).
            find_stream(run, &start.role, &start.stream).ok_or_else(lost_place)?
        }
    };
    let subscription = run.streams.get(index).ok_or_else(lost_place)?;
    let (done_now, detail) = match &subscription.state {
        Subscribed::Done => (true, None),
        Subscribed::Failed(detail) => (false, detail.clone()),
        Subscribed::Asked => return Err(lost_place()),
    };
    started(
        run, cx, section, ctx, node, iters, handles, done_now, detail, None, out,
    )
}

/// The verdict of a check whose left side is a name the run filled: the value is held against
/// the test at once, without a read.
fn slot_check(slots: &value::Slots, slot: SlotId, test: &Test, weak: Option<Ground>) -> Judgement {
    match slots.get(slot) {
        // A name that holds a computed value (ADR 0059): judged with the inputs it rests on.
        Slot::Filled(Filled {
            value,
            origin: Some(Origin::Computed),
            inputs: Some(inputs),
            lost,
            ..
        }) => {
            let rests = Computed {
                inputs: inputs.clone(),
                lost: *lost,
            };
            judge::computed(value, &rests, test, weak)
        }
        Slot::Filled(filled) => {
            let weak = if filled.weak() {
                Some(weak_ground(filled))
            } else {
                weak
            };
            if let Some(ground) = weak {
                let mut judged = Judgement::bare(ground.verdict());
                judged.origin = Some(ground.origin);
                return judged;
            }
            let verdict = match judge::holds(test, &filled.value) {
                judge::Holds::Yes => Verdict::Pass,
                judge::Holds::No => Verdict::Fail,
                judge::Holds::Incomparable => return errored(),
            };
            let mut judged = Judgement::bare(verdict);
            judged.value = Some(filled.value.clone());
            judged.origin = filled.origin;
            judged
        }
        Slot::Missing(Unfilled::Failed) => {
            Judgement::not_evaluated(NotEvaluatedReason::EarlierFailure)
        }
        _ => errored(),
    }
}

fn handle_state(handles: &[(SlotId, HandleState)], slot: SlotId) -> Option<HandleState> {
    handles
        .iter()
        .find(|(candidate, _)| *candidate == slot)
        .map(|(_, state)| state.clone())
}

fn set_handle(handles: &mut Vec<(SlotId, HandleState)>, slot: SlotId, state: HandleState) {
    match handles.iter_mut().find(|(candidate, _)| *candidate == slot) {
        Some((_, place)) => *place = state,
        None => handles.push((slot, state)),
    }
}

/// The members of one `resource` line.
struct Resource {
    step: Option<StepRef>,
    op: ResourceOp,
    handle: Name,
    reading: Option<(Name, Name)>,
    outcome: ResourceOutcome,
    release: bool,
    path: Option<String>,
    items: Option<u64>,
    detail: Option<Detail>,
    /// The session an `attach` names.
    session: Option<SessionSerial>,
}

fn resource(out: &mut Vec<Effect>, line: Resource) {
    record(
        out,
        EventBody::Resource(ResourceEvent {
            step: line.step,
            op: line.op,
            handle: line.handle,
            reading: line.reading,
            outcome: line.outcome,
            engine_release: line.release,
            path: line.path,
            items: line.items,
            detail: line.detail,
            session: line.session.map(|serial| {
                Box::new(SessionPart {
                    session_id: Some(serial.as_text()),
                    ..SessionPart::default()
                })
            }),
        }),
    );
}

/// A `start` whose subscription is known: its `resource` line, its handle, its windows (H3).
/// A start that did not end `done` leaves its handle not started and the run goes on (design
/// 6.6); its windows' lines are not evaluated (the earlier error).
#[expect(
    clippy::too_many_arguments,
    reason = "the start node, its place in the part, and how its subscription ended"
)]
fn started(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    handles: &mut Vec<(SlotId, HandleState)>,
    done_now: bool,
    detail: Option<Detail>,
    at: Option<TimeSpan>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let PlanNodeKind::Start(start) = &node.kind else {
        return Err(lost_place());
    };
    let name = slot_name(cx, start.slot)?;
    resource(
        out,
        Resource {
            step: Some(rewrite(&node.step, iters)),
            op: ResourceOp::Start,
            handle: name,
            reading: Some((start.role.clone(), start.stream.clone())),
            outcome: if done_now {
                ResourceOutcome::Done
            } else {
                ResourceOutcome::Failed
            },
            release: false,
            path: None,
            items: None,
            detail: detail.filter(|_| !done_now),
            session: None,
        },
    );
    if done_now {
        let index = find_stream(run, &start.role, &start.stream).ok_or_else(lost_place)?;
        set_handle(handles, start.slot, HandleState::Started(index, 0));
        run.held.push(Held {
            owner: ctx.owner,
            what: Holding::Handle(start.slot),
            step: Some(rewrite(&node.step, iters)),
            stream: Some((start.role.clone(), start.stream.clone())),
        });
        if start.windows.is_empty() {
            done(section);
        } else {
            let (s, d) = at.map_or((run.now, run.now), |at| (at.start, at.end));
            open_node_windows(run, cx, section, ctx, &start.windows, (s, d), iters, out)?;
        }
    } else {
        set_handle(handles, start.slot, HandleState::NotStarted);
        let mut lines = Vec::new();
        window_lines(&start.windows, iters, &mut lines);
        not_evaluated(out, lines, NotEvaluatedReason::EarlierError);
        done(section);
    }
    Ok(())
}

/// A time of a window, resolved now. Its node checked every time of its windows when it began
/// ([`times_of_windows`]).
fn duration_of(value: &PlanValue, slots: &value::Slots) -> Result<Nanos, EngineError> {
    duration_now(value, slots).map_err(|_| lost_place())
}

/// The windows of the top frame's current node open with `(s, d)` (sections 5.3, 16.4 to
/// 16.6), its event lines armed before (the frame's `armed`). What a line decided as the windows
/// opened stops its part as a window line does, at the instant `d`.
#[expect(
    clippy::too_many_arguments,
    reason = "the windows, their instants and the part they open in"
)]
fn open_node_windows(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    windows: &[PlanWindow],
    (s, d): (Nanos, Nanos),
    iters: &[Iter],
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let armed = top(section)?.armed.take();
    let (open, decided) = open_windows(run, cx, windows, s, d, iters, armed, out)?;
    top(section)?.work = Work::Windows(open);
    for (judged, step) in decided {
        note_stop(section, ctx, judged, step, false, run.now);
    }
    Ok(())
}

/// The windows under a line, opened (sections 5.3, 16.4 to 16.6): each judges over
/// `[s, d + T]`, or `[d + D, d + T]` with a delay, and its polled lines sample from `d` (or
/// `d + D`). Its event lines are the ones `armed` holds, at their (window, entry). A line whose
/// value is a name that holds none is judged at once (X3), and so is an event line whose stream
/// or barrier did not end `done` (E2); the verdicts of the event lines decided so are given.
#[expect(
    clippy::too_many_arguments,
    reason = "the windows, their instants, and the event lines armed for them"
)]
fn open_windows(
    run: &mut Run,
    cx: &Context,
    windows: &[PlanWindow],
    s: Nanos,
    d: Nanos,
    iters: &[Iter],
    mut armed: Option<Box<Arming>>,
    out: &mut Vec<Effect>,
) -> Result<(Vec<OpenWindow>, ObserverVerdicts), EngineError> {
    let mut open = Vec::with_capacity(windows.len());
    let mut decided = Vec::new();
    for (w, window) in windows.iter().enumerate() {
        let length = duration_of(&window.length, &run.slots)?;
        let delay = match &window.delay {
            Some(delay) => Some(duration_of(delay, &run.slots)?),
            None => None,
        };
        let end = Nanos(d.0.saturating_add(length.0));
        let first = delay.map_or(d, |delay| Nanos(d.0.saturating_add(delay.0)));
        let start = if delay.is_some() { first } else { s };
        let span = Span { start, end };
        let mut lines = Vec::new();
        for (e, entry) in window.entries.iter().enumerate() {
            let event = armed.as_deref_mut().and_then(|arming| {
                let at = arming.lines.iter().position(|line| line.place == (w, e))?;
                Some(arming.lines.remove(at))
            });
            if let Some(mut line) = event {
                if let (Some(why), Some(slot)) = (line.unfilled, line.slot) {
                    // A `let` that does not run gives no value, for the same reason (X3).
                    run.slots.set(slot, Slot::Missing(why));
                }
                match line.unfilled {
                    Some(Unfilled::Failed) => {
                        not_evaluated(
                            out,
                            line.verdict_lines(),
                            NotEvaluatedReason::EarlierFailure,
                        );
                    }
                    Some(Unfilled::Errored) => {
                        for (step, mode) in line.verdict_lines() {
                            verdict(out, cx, step, mode, errored());
                        }
                    }
                    None => {
                        let watermark = watermark_of(run, line.stream);
                        if let Some(outcome) = line.open(span, watermark)
                            && let Some(judged) = outcome_lines(run, cx, &mut line, outcome, out)?
                        {
                            decided.push((judged, line.step.clone()));
                        }
                        lines.push(Watcher::Event(Box::new(line)));
                    }
                }
                continue;
            }
            let (step, mode, kind, source, test, slot, notes) = match entry {
                WindowEntry::Observer(observer) => {
                    let kind = match (observer.mode, &observer.hold) {
                        (ObserveMode::Expect, Some(hold)) => {
                            Kind::Hold(duration_of(hold, &run.slots)?.0)
                        }
                        (ObserveMode::Expect, None) => Kind::Expect,
                        (ObserveMode::Always, _) => Kind::Always,
                        (ObserveMode::Never, _) => Kind::Never,
                    };
                    let notes =
                        if observer.mode == ObserveMode::Never && observer.stimulus_unconfirmed {
                            vec![VerdictNote::StimulusUnconfirmed]
                        } else {
                            Vec::new()
                        };
                    (
                        &observer.step,
                        judge::window_mode(observer.mode),
                        kind,
                        &observer.observation.source,
                        Some(&observer.observation.test),
                        None,
                        notes,
                    )
                }
                WindowEntry::Let(planned) => (
                    &planned.step,
                    Mode::Let,
                    Kind::Let,
                    &planned.reading,
                    None,
                    Some(planned.slot),
                    Vec::new(),
                ),
                // An ordered expectation is an event line, armed above (ADR 0067).
                WindowEntry::Ordered(_) => return Err(lost_place()),
            };
            let step = rewrite(step, iters);
            // A window line over a `$name` or a `call` does not fit (FR judgment D-4: the
            // planner refuses it as `source-not-sampled`, `Engine::new` as unexpected).
            let level = Level::of(cx, source)?;
            let resolved = match test {
                Some(test) => value::resolve_test(test, &run.slots)
                    .map(|(resolved, weak)| (resolved, operand_ground(weak, &run.slots, test))),
                None => Ok((Test::Occurs, None)),
            }
            .and_then(|(test, weak)| {
                let (args, _) = value::resolve_args(&level.args, &run.slots)?;
                Ok((test, weak, args))
            });
            let (test, weak, args) = match resolved {
                Ok(resolved) => resolved,
                Err(why) => {
                    // A `let` that does not run gives no value, for the same reason (X3).
                    if let Some(slot) = slot {
                        run.slots.set(slot, Slot::Missing(why));
                    }
                    match why {
                        Unfilled::Failed => {
                            let lines = vec![(step, mode)];
                            not_evaluated(out, lines, NotEvaluatedReason::EarlierFailure);
                        }
                        Unfilled::Errored => verdict(out, cx, step, mode, errored()),
                    }
                    continue;
                }
            };
            lines.push(Watcher::Polled(Box::new(Polled {
                step,
                mode,
                cause: ReadCause::Window,
                line: level.line(cx, kind, span, first)?.with_notes(notes),
                role: level.role,
                reading: level.reading,
                field: level.field,
                args,
                test,
                weak,
                not_known: level.not_known,
                handle: level.handle,
                slot,
                deferred: false,
                kept: None,
            })));
        }
        open.push(OpenWindow {
            end,
            full: window.full,
            lines,
        });
    }
    Ok((open, decided))
}

// ----- actions -----

/// What a step of an action did.
enum Progress {
    /// An exchange is outstanding.
    Waiting,
    /// The action moved on without an exchange: the next step goes on with it.
    Again,
    /// The guard refused the action: its line is written.
    Refused,
    /// The identity of the run did not match: the refused action and the fault are written.
    Mismatch,
}

fn refused_action(
    out: &mut Vec<Effect>,
    cx: &Context,
    now: hbs_schema::Nanos,
    line: &ActionLine,
    error: RefusalError,
) {
    let call = line.record_line(Vec::new(), now);
    record(out, call.refused(error, cx.clock()));
}

/// The next step of an admitted action: a precondition read, an identity read, or the call
/// (section 16.11 steps 6 and 7).
fn action_step(
    run: &mut Run,
    cx: &Context,
    action: &mut Action,
    owner: Owner,
    out: &mut Vec<Effect>,
) -> Result<Progress, EngineError> {
    let state = std::mem::replace(&mut action.state, Acting::Sent);
    match state {
        Acting::Admitted(admitted) => {
            let ask = cx.ask(&run.opened, run.session.as_ref(), &action.line.role)?;
            let next = match admitted.next(&ask) {
                Ok(next) => next,
                // The arming changed while a precondition or identity read was out (a
                // control loss in a teardown revokes the token): the action is refused at its
                // line, as at its admission (section 5.6), and its part goes on.
                Err(guard::Refusal::Refused(error)) => {
                    refused_action(out, cx, run.now, &action.line, error);
                    return Ok(Progress::Refused);
                }
                Err(guard::Refusal::Undeclared) => return Err(mismatch(&action.line.role)),
            };
            match next {
                Next::Read(cleared, awaiting) => {
                    let line = CallLine::Read {
                        step: action.line.step(),
                        role: action.line.role.clone(),
                        reading: awaiting.reading().clone(),
                        cause: action.line.read_cause(ReadCause::Precondition),
                        args: Vec::new(),
                        handle: None,
                    };
                    run.emit(cx, cleared, line, out)?;
                    action.state = Acting::Preconditioning(awaiting);
                    Ok(Progress::Waiting)
                }
                Next::ReadRefused(error, reading) => {
                    let line = CallLine::Read {
                        step: action.line.step(),
                        role: action.line.role.clone(),
                        reading: reading.clone(),
                        cause: action.line.read_cause(ReadCause::Precondition),
                        args: Vec::new(),
                        handle: None,
                    };
                    record(out, line.refused(error, cx.clock()));
                    refused_action(out, cx, run.now, &action.line, Awaiting::refused(reading));
                    Ok(Progress::Refused)
                }
                Next::Identify(admitted) => {
                    action.state = Acting::Identifying {
                        admitted,
                        reads: Vec::new(),
                    };
                    identify(run, cx, action, out)
                }
                Next::Send(cleared, below_min) => {
                    match action.line.session.as_deref() {
                        // Its safe plan is stored first ([`Run::emit`]).
                        Some((line, slot)) if line.op == ResourceOp::Start => {
                            if !run.start_session(cx, line, *slot, owner, out)? {
                                return Ok(Progress::Refused);
                            }
                        }
                        Some(_) => {}
                        None => take_holding(run, cx, &action.line, owner)?,
                    }
                    let line = action.line.record_line(below_min, run.now);
                    run.emit(cx, cleared, line, out)?;
                    action.state = Acting::Sent;
                    Ok(Progress::Waiting)
                }
            }
        }
        identifying @ Acting::Identifying { .. } => {
            action.state = identifying;
            identify(run, cx, action, out)
        }
        other => {
            action.state = other;
            Err(lost_place())
        }
    }
}

/// The identity reads of the run, one per `[identify]` condition in file order, then the
/// answer (section 16.11 step 7).
fn identify(
    run: &mut Run,
    cx: &Context,
    action: &mut Action,
    out: &mut Vec<Effect>,
) -> Result<Progress, EngineError> {
    let checks = match &action.line.site {
        ActionSite::Manual(_, checks) => checks,
        ActionSite::Script(_) => &cx.fitted.identify,
    };
    loop {
        let Acting::Identifying { reads, .. } = &action.state else {
            return Err(lost_place());
        };
        let Some(check) = checks.get(reads.len()) else {
            break;
        };
        let issued = read_call(
            run,
            cx,
            &check.role,
            &check.reading,
            &check.args,
            action.line.read_cause(ReadCause::Identity),
            CallCause::Precondition,
            action.line.step(),
            out,
        )?;
        if issued {
            return Ok(Progress::Waiting);
        }
        if let Acting::Identifying { reads, .. } = &mut action.state {
            reads.push(IdentityRead::Refused);
        }
    }
    let Acting::Identifying { admitted, reads } =
        std::mem::replace(&mut action.state, Acting::Sent)
    else {
        return Err(lost_place());
    };
    match guard::identity(cx.dut.identify.len(), checks, &reads) {
        // The fit bound no condition for this call: nothing shows the identity, and the
        // plan does not fit the declarations (fail-closed; `Engine::new` refuses such a plan).
        Identity::Unbound => Err(mismatch(&action.line.role)),
        Identity::Verified => {
            run.identified = true;
            action.state = Acting::Admitted(admitted.verified());
            Ok(Progress::Again)
        }
        Identity::Mismatch(note) => {
            refused_action(
                out,
                cx,
                run.now,
                &action.line,
                RefusalError::IdentityMismatch(Box::new(note)),
            );
            record(
                out,
                EventBody::Fault(FaultEvent {
                    kind: FaultKind::IdentityMismatch,
                    detail: None,
                    at: Some(run.now),
                    clock: Some(cx.clock()),
                }),
            );
            Ok(Progress::Mismatch)
        }
        Identity::Unverified { check, cause } => {
            refused_action(
                out,
                cx,
                run.now,
                &action.line,
                RefusalError::IdentityUnverified { check, cause },
            );
            Ok(Progress::Refused)
        }
    }
}

/// A call of a verb of a state pair that is not the role's safe verb takes the holding of the
/// pair on the role (H1): one per (role, pair), the newest last.
fn take_holding(
    run: &mut Run,
    cx: &Context,
    line: &ActionLine,
    owner: Owner,
) -> Result<(), EngineError> {
    let kind = cx.kind(&line.role)?;
    let verb = kind.verb(&line.verb).ok_or_else(|| mismatch(&line.role))?;
    let what = if let Some(release) = &verb.released_by {
        Holding::ReleasedBy {
            role: line.role.clone(),
            verb: release.clone(),
        }
    } else if let Some(pair) = &verb.pair {
        let SafeFit::Reach { verb: safe, .. } = &cx.role(&line.role)?.safe else {
            return Ok(());
        };
        if *safe == line.verb {
            return Ok(());
        }
        Holding::Pair {
            role: line.role.clone(),
            pair: pair.clone(),
            release: safe.clone(),
        }
    } else {
        return Ok(());
    };
    run.held.retain(|held| held.what != what);
    run.held.push(Held {
        owner,
        what,
        step: line.step(),
        stream: None,
    });
    Ok(())
}

/// What an answer did to an action.
enum Replied {
    /// The action goes on: its next step is due.
    Again,
    /// The guard refused the action on what the read showed.
    Refused(RefusalError),
    /// The call itself was answered.
    Sent,
}

fn action_reply(
    run: &Run,
    cx: &Context,
    action: &mut Action,
    received: &Received,
) -> Result<Replied, EngineError> {
    match std::mem::replace(&mut action.state, Acting::Sent) {
        Acting::Preconditioning(awaiting) => {
            let ask = cx.ask(&run.opened, run.session.as_ref(), &action.line.role)?;
            match awaiting.judge(&ask, received) {
                Ok(admitted) => {
                    action.state = Acting::Admitted(admitted);
                    Ok(Replied::Again)
                }
                Err(Refusal::Refused(error)) => Ok(Replied::Refused(error)),
                Err(Refusal::Undeclared) => Err(mismatch(&action.line.role)),
            }
        }
        Acting::Identifying {
            admitted,
            mut reads,
        } => {
            reads.push(IdentityRead::Answered(received.clone()));
            action.state = Acting::Identifying { admitted, reads };
            Ok(Replied::Again)
        }
        Acting::Sent => Ok(Replied::Sent),
        other => {
            action.state = other;
            Err(lost_place())
        }
    }
}

// ----- answers -----

/// The answer to the person line that asks (FX-ASK1): the line of the current node, which must
/// be asking. An answer that came `late` (at the end of the wait or after it, on a run whose
/// clock is real) is not taken: the line ends `timeout` (F1).
pub(crate) fn person_answered(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    answer: OperatorAnswer,
    late: bool,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let (section, ctx) = section_of(&mut walk.at, walk.file, cx).ok_or_else(lost_place)?;
    let frame = top(section)?;
    let Work::Person(person) = std::mem::replace(&mut frame.work, Work::Start) else {
        return Err(lost_place());
    };
    let fits = match person.line {
        crate::PersonLine::Ask => answer.of_ask(),
        crate::PersonLine::Operator => answer.of_operator(),
    };
    if !fits {
        return Err(unexpected(
            "an ask is answered yes, no, none or timeout; an operator confirmed, none or timeout",
        ));
    }
    let answer = if late {
        OperatorAnswer::Timeout
    } else {
        answer
    };
    person_finished(run, cx, section, ctx, *person, answer, out)
}

/// A person line ended with `answer` (FX-ASK1, design 6.6): its line, from the asking to now.
/// An `ask` is judged by its answer, as a judging line outside a window is, but one of a test's
/// setup without an answer cuts that setup as an `operator` does (judgment C1: the test is
/// 판정 불가, not 준비 실패). An `operator` without an answer cuts its setup or body
/// ([`Stop::Unanswered`]); in a teardown it cuts nothing.
fn person_finished(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    person: PersonWork,
    answer: OperatorAnswer,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let line = hbs_record::PersonEvent {
        step: person.step.clone(),
        text: person.text,
        answer,
        t: TimeSpan {
            start: person.asked,
            end: run.now,
        },
        clock: cx.clock(),
    };
    match person.line {
        crate::PersonLine::Ask => {
            record(out, EventBody::Ask(line));
            let judged = answer.ask_verdict().ok_or_else(lost_place)?;
            record(
                out,
                EventBody::Verdict(hbs_record::VerdictEvent {
                    step: person.step,
                    unrun: None,
                    mode: Mode::Ask,
                    ordinal: None,
                    window: None,
                    evidence: None,
                    clock: None,
                    value: None,
                    origin: None,
                    computed_from: None,
                    samples: 0,
                    gap: None,
                    read_late: None,
                    verdict: judged,
                    hold: None,
                    through: None,
                    notes: Vec::new(),
                    basis: None,
                }),
            );
            match answer.cut().filter(|_| ctx.part == Part::Setup) {
                Some(reason) => unanswered(run, cx, section, ctx, reason, out),
                None => judged_line(run, cx, section, ctx, judged, out),
            }
        }
        crate::PersonLine::Operator => {
            record(out, EventBody::Operator(line));
            match answer.cut().filter(|_| !ctx.part.goes_on()) {
                Some(reason) => unanswered(run, cx, section, ctx, reason, out),
                None => {
                    done(section);
                    Ok(())
                }
            }
        }
    }
}

/// A person line without an answer cuts its part (FX-ASK1): [`Stop::Unanswered`] with the
/// reason of its lines.
fn unanswered(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    reason: NotEvaluatedReason,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    if !stop_now(
        run,
        cx,
        section,
        ctx,
        Stop::Unanswered(reason),
        Some(Vec::new()),
        out,
    )? {
        done(section);
    }
    Ok(())
}

/// The answer to a call of the walk: a sample of a polled line, or the call of the current
/// node or of a release.
pub(crate) fn answered(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    received: &Received,
    at: TimeSpan,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let Walk {
        file,
        at: place,
        sampling,
        watches,
        ..
    } = walk;
    if let Some((sampler, instant)) = sampling.take() {
        let current = section_of(place, *file, cx);
        let (section, ctx) = match current {
            Some((section, ctx)) => (Some(section), Some(ctx)),
            None => (None, None),
        };
        let due = (sampler, instant);
        return take_sample(run, cx, watches, section, ctx, due, received, at, out);
    }
    let releasing = match place {
        FileAt::Release(releasing, _) | FileAt::SuiteRelease(releasing, _) => Some(releasing),
        FileAt::Tests(Tests {
            test:
                Some(TestRun {
                    at: TestAt::Release(releasing),
                    ..
                }),
            ..
        }) => Some(releasing),
        _ => None,
    };
    if let Some(releasing) = releasing {
        let mut action = releasing.action.take().ok_or_else(lost_place)?;
        match action_reply(run, cx, &mut action, received)? {
            Replied::Again => releasing.action = Some(action),
            Replied::Refused(error) => refused_action(out, cx, run.now, &action.line, error),
            // A release that did not end `done` is a cleanup failure; the fold tells it.
            Replied::Sent => {}
        }
        return Ok(());
    }
    let (section, ctx) = section_of(place, *file, cx).ok_or_else(lost_place)?;
    // The read of an end read of a slot (ADR 0067).
    if matches!(
        section.frames.last().map(|frame| &frame.work),
        Some(Work::EndReading(_))
    ) {
        return slots::end_read_answered(section, received, at);
    }
    let iters = iters(&section.frames);
    let frame = top(section)?;
    let nodes = block(cx, &frame.path)?;
    let node = nodes.get(frame.next).ok_or_else(lost_place)?;
    match std::mem::replace(&mut frame.work, Work::Start) {
        Work::Acting(mut action) => match action_reply(run, cx, &mut action, received)? {
            Replied::Again => top(section)?.work = Work::Acting(action),
            Replied::Refused(error) => {
                refused_action(out, cx, run.now, &action.line, error);
                not_done(run, cx, section, ctx, node, &iters, out)?;
            }
            Replied::Sent => {
                let windows = match &node.kind {
                    PlanNodeKind::Invoke(invoke) => invoke.windows.as_slice(),
                    PlanNodeKind::StartSession(start) => start.windows.as_slice(),
                    PlanNodeKind::Update(update) => update.windows.as_slice(),
                    _ => &[],
                };
                match received.reply.values() {
                    Some(_) if windows.is_empty() => done(section),
                    Some(_) => {
                        let (s, d) = (at.start, at.end);
                        open_node_windows(run, cx, section, ctx, windows, (s, d), &iters, out)?;
                    }
                    None => not_done(run, cx, section, ctx, node, &iters, out)?,
                }
            }
        },
        Work::Checking(checking) => {
            let (test, weak) = *checking;
            let PlanNodeKind::Check(observation) = &node.kind else {
                return Err(lost_place());
            };
            let level = Level::of(cx, &observation.source)?;
            let against = Against {
                field: &level.field,
                not_known: &level.not_known,
                test: &test,
                weak_operand: weak,
            };
            let judged = judge::check(against, received, at);
            let verdict_of = judged.verdict;
            verdict(out, cx, rewrite(&node.step, &iters), Mode::Expect, judged);
            judged_line(run, cx, section, ctx, verdict_of, out)?;
        }
        Work::Letting => let_answered(run, cx, section, ctx, node, &iters, received, at, out)?,
        other => {
            top(section)?.work = other;
            return Err(lost_place());
        }
    }
    Ok(())
}

/// What the read of a `let` outside a window gave: its value, or why its name holds none.
#[expect(
    clippy::too_many_arguments,
    reason = "the `let` node, its place in the part, and the answer to its read"
)]
fn let_answered(
    run: &mut Run,
    cx: &Context,
    section: &mut Section,
    ctx: Ctx,
    node: &PlanNode,
    iters: &[Iter],
    received: &Received,
    at: TimeSpan,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let PlanNodeKind::Let { slot, reading } = &node.kind else {
        return Err(lost_place());
    };
    let level = Level::of(cx, reading)?;
    match judge::field(&received.reply, &level.field) {
        Some(seen) => {
            record(
                out,
                EventBody::Let(LetEvent {
                    step: rewrite(&node.step, iters),
                    name: slot_name(cx, *slot)?,
                    source: LetSource::Reading {
                        role: level.role,
                        reading: level.reading,
                    },
                    value: seen.value.clone().into(),
                    origin: Some(seen.origin),
                    computed_from: None,
                    evidence: Some(judge::interval(at)),
                    clock: Some(cx.clock()),
                }),
            );
            run.slots.set(
                *slot,
                Slot::Filled(Filled {
                    value: seen.value.clone(),
                    origin: Some(seen.origin),
                    not_known: judge::not_known(&seen.value, &level.not_known),
                    inputs: None,
                    lost: received.lost,
                }),
            );
            done(section);
        }
        None if received.missing().is_some() => {
            // An aggregate without a value for the field: the line is inconclusive, as a `let`
            // in a window that got no value (X2).
            run.slots.set(*slot, Slot::Missing(Unfilled::Failed));
            let judged = judge::no_value(received, at);
            let verdict_of = judged.verdict;
            verdict(out, cx, rewrite(&node.step, iters), Mode::Let, judged);
            judged_line(run, cx, section, ctx, verdict_of, out)?;
        }
        None => {
            // A read that did not give its value errs (X1, design 6.6).
            run.slots.set(*slot, Slot::Missing(Unfilled::Errored));
            not_done(run, cx, section, ctx, node, iters, out)?;
        }
    }
    Ok(())
}

/// The answer to a subscription: of the current `start` node, or of an arming (which goes on
/// with its next step).
pub(crate) fn subscribed(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    at: TimeSpan,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let Walk {
        file,
        at: place,
        handles,
        ..
    } = walk;
    if let FileAt::Tests(Tests {
        test: Some(TestRun {
            at: TestAt::Arming(_),
            ..
        }),
        ..
    }) = place
    {
        return Ok(());
    }
    let (section, ctx) = section_of(place, *file, cx).ok_or_else(lost_place)?;
    let iters = iters(&section.frames);
    let frame = top(section)?;
    if matches!(frame.work, Work::Arming(_)) {
        return Ok(());
    }
    if !matches!(frame.work, Work::Subscribing) {
        return Err(lost_place());
    }
    let nodes = block(cx, &frame.path)?;
    let node = nodes.get(frame.next).ok_or_else(lost_place)?;
    let PlanNodeKind::Start(start) = &node.kind else {
        return Err(lost_place());
    };
    let subscription = run
        .streams
        .iter()
        .find(|subscription| {
            subscription.role == start.role && subscription.reading == start.stream
        })
        .ok_or_else(lost_place)?;
    let (done_now, detail) = match &subscription.state {
        Subscribed::Done => (true, None),
        Subscribed::Failed(detail) => (false, detail.clone()),
        Subscribed::Asked => return Err(lost_place()),
    };
    started(
        run,
        cx,
        section,
        ctx,
        node,
        &iters,
        handles,
        done_now,
        detail,
        Some(at),
        out,
    )
}

// ----- barriers and stream messages -----

/// The answer to a barrier on the subscription `index` (E1, T3): the lines it arms (`armed`:
/// the mark number, the barrier's end and the stream's watermark then, `None` when it did not
/// end `done`), or the next closing barrier of the watches.
pub(crate) fn marked(
    cx: &Context,
    walk: &mut Walk,
    index: usize,
    armed: Option<(u64, Nanos, Option<Nanos>)>,
) -> Result<(), EngineError> {
    let Walk {
        file, at: place, ..
    } = walk;
    if let FileAt::Tests(Tests {
        test: Some(TestRun { at, .. }),
        ..
    }) = place
    {
        match at {
            TestAt::Arming(arming) => {
                arm_marked(arming, index, armed);
                return Ok(());
            }
            TestAt::Disarm(closing) => {
                closing.next += 1;
                return Ok(());
            }
            _ => {}
        }
    }
    let (section, _) = section_of(place, *file, cx).ok_or_else(lost_place)?;
    let frame = top(section)?;
    if !matches!(frame.work, Work::Arming(_)) {
        return Err(lost_place());
    }
    let arming = frame.armed.as_deref_mut().ok_or_else(lost_place)?;
    arm_marked(arming, index, armed);
    Ok(())
}

fn arm_marked(arming: &mut Arming, index: usize, armed: Option<(u64, Nanos, Option<Nanos>)>) {
    for line in arming
        .lines
        .iter_mut()
        .filter(|line| line.unfilled.is_none() && line.stream == Some(index))
    {
        line.marked(armed);
    }
    arming.next += 1;
}

/// One message of the subscription `index`, handed over at `at`, its `event` line written
/// (`line`): the started captures of the stream take that line (H4), and the lines that observe
/// the stream judge its items, in item order and, for one item, in line order (W2): the test's
/// watches, then the event lines of the current node. `gap` says that its `seq` does not follow
/// the last one (B12). A stop an item makes waits for the answer of the exchange outstanding.
#[expect(
    clippy::too_many_arguments,
    reason = "the message, where it stands on its stream, and the line it wrote"
)]
pub(crate) fn streamed(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    index: usize,
    batch: &StreamBatch,
    at: Nanos,
    gap: bool,
    line: &EventBody,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let Walk {
        file,
        at: place,
        watches,
        handles,
        ..
    } = walk;
    for (slot, state) in handles.iter_mut() {
        if let HandleState::Started(stream, lines) = state
            && *stream == index
        {
            *lines = lines.saturating_add(1);
            out.push(Effect::Capture {
                handle: slot_name(cx, *slot)?,
                body: line.clone(),
            });
        }
    }
    let message = Message {
        index,
        batch,
        at,
        gap,
    };
    if let FileAt::Tests(Tests {
        test: Some(TestRun {
            at: TestAt::Arming(arming),
            ..
        }),
        ..
    }) = place
    {
        let mut lines: Vec<(&mut EventLine, bool)> = arming
            .lines
            .iter_mut()
            .filter(|line| line.stream == Some(index))
            .map(|line| (line, true))
            .collect();
        judge_message(run, cx, &mut lines, &message, out)?;
        return Ok(());
    }
    let watching = matches!(
        place,
        FileAt::Tests(Tests {
            test: Some(TestRun {
                at: TestAt::Body(_) | TestAt::Disarm(_),
                ..
            }),
            ..
        })
    );
    let mut lines: Vec<(&mut EventLine, bool)> = Vec::new();
    if watching {
        for watch in watches.iter_mut() {
            if let Watcher::Event(line) = watch
                && line.stream == Some(index)
            {
                lines.push((line, true));
            }
        }
    }
    let Some((section, ctx)) = section_of(place, *file, cx) else {
        judge_message(run, cx, &mut lines, &message, out)?;
        return Ok(());
    };
    let top_at = section.frames.len().saturating_sub(1);
    for (depth, frame) in section.frames.iter_mut().enumerate() {
        let Frame {
            work,
            armed,
            slot,
            chain,
            ..
        } = frame;
        if depth == top_at {
            if let Work::Windows(windows) = work {
                for watcher in windows
                    .iter_mut()
                    .flat_map(|window| window.lines.iter_mut())
                {
                    if let Watcher::Event(line) = watcher
                        && line.stream == Some(index)
                    {
                        lines.push((line, false));
                    }
                }
            }
            if let Some(arming) = armed {
                for line in arming
                    .lines
                    .iter_mut()
                    .filter(|line| line.stream == Some(index))
                {
                    lines.push((line, false));
                }
            }
        }
        // The lines of a step's slot and of the next slot prepared before its hold, in every
        // frame (ADR 0067): what they decide is kept for their slot's end.
        for line in slots::event_lines_mut(slot, chain) {
            if line.stream == Some(index) {
                lines.push((line, false));
            }
        }
    }
    let stops = judge_message(run, cx, &mut lines, &message, out)?;
    drop(lines);
    for (judged, step, watch) in stops {
        note_stop(section, ctx, judged, step, watch, at);
    }
    Ok(())
}

/// A stream message as the lines judge it.
struct Message<'b> {
    index: usize,
    batch: &'b StreamBatch,
    at: Nanos,
    gap: bool,
}

/// The lines judge one message: its continuity and its items not understood first (E5), then
/// each understood item, in order. Gives the verdicts written, with whether each was a watch's.
fn judge_message(
    run: &mut Run,
    cx: &Context,
    lines: &mut [(&mut EventLine, bool)],
    message: &Message<'_>,
    out: &mut Vec<Effect>,
) -> Result<Vec<(Verdict, StepRef, bool)>, EngineError> {
    let batch = message.batch;
    let raw = batch
        .items
        .iter()
        .any(|item| matches!(item, ItemIn::Raw(_)));
    for (line, _) in lines.iter_mut() {
        line.message(batch.seq, message.gap, raw);
    }
    let watermark = run
        .streams
        .get(message.index)
        .and_then(|subscription| subscription.watermark);
    let trusted_clock = cx.simulated()
        || run.session.as_ref().is_some_and(|session| {
            run.streams
                .get(message.index)
                .and_then(|stream| session.device(&stream.role))
                .is_some_and(|device| {
                    session.description.connections.iter().any(|connection| {
                        connection.name == device.description.connection
                            && connection.common_counter
                    })
                })
        });
    let run_clock = trusted_clock.then(|| cx.clock());
    let mut stops = Vec::new();
    for item in &batch.items {
        let ItemIn::Understood(item) = item else {
            continue;
        };
        for (line, watch) in lines.iter_mut() {
            if run.control.paused && !*watch {
                continue;
            }
            let Some(outcome) = line.item(batch.seq, message.at, item, watermark, run_clock) else {
                continue;
            };
            if let Some(judged) = outcome_lines(run, cx, line, outcome, out)? {
                stops.push((judged, line.step.clone(), *watch));
            }
        }
    }
    Ok(stops)
}

/// Pausing permanently disqualifies windows already open; later stream data stays recorded
/// but cannot turn those windows into passes. Watch lines are deliberately untouched.
pub(crate) fn pause_windows(
    cx: &Context,
    walk: &mut Walk,
    slots: &mut value::Slots,
    now: Nanos,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let Some((section, _)) = section_of(&mut walk.at, walk.file, cx) else {
        return Ok(());
    };
    for frame in &mut section.frames {
        if let Work::Windows(windows) = &mut frame.work {
            for window in windows {
                for watcher in &mut window.lines {
                    let judged = match watcher {
                        Watcher::Polled(polled) => polled
                            .line
                            .pause()
                            .map(|judged| vec![(polled.step.clone(), polled.mode, judged)]),
                        Watcher::Event(line) => {
                            let mode = line.mode;
                            line.pause(now).map(|outcome| match outcome {
                                Outcome::Judged(judged) => vec![(line.step.clone(), mode, judged)],
                                Outcome::Ordered(lines) => lines
                                    .into_iter()
                                    .map(|(step, judged)| (step, Mode::Expect, judged))
                                    .collect(),
                                Outcome::Valued(_) => Vec::new(),
                            })
                        }
                    };
                    if let Some(judged) = judged {
                        for (step, mode, judged) in judged {
                            verdict(out, cx, step, mode, judged);
                        }
                        if let Some(slot) = watcher.slot() {
                            slots.set(slot, Slot::Missing(Unfilled::Failed));
                        }
                    }
                }
            }
        }
        // A step's slot open in the frame (ADR 0067): its lines not decided are paused, kept
        // for its end.
        if let Some(slot) = frame.slot.as_deref_mut() {
            slots::pause(slot, slots, now);
        }
        // A pause between two slots of the grid: the next one starts after it (J192).
        if let Some(chain) = frame.chain.as_deref_mut() {
            slots::pause_chain(chain);
        }
    }
    Ok(())

    // ----- releases (H2) -----
}

/// What a step of a scope's releases did.
enum Released {
    /// A release is outstanding or the next one is due.
    On,
    /// Nothing of the scope is left to release.
    Over,
    /// The identity read before a `destructive` release did not match (section 16.11 step 7):
    /// the refused action and the fault are written, and the run stops as for any mismatch.
    Mismatch,
}

/// The next release of the scope's holdings and handles, newest first.
fn release_step(
    run: &mut Run,
    cx: &Context,
    releasing: &mut Releasing,
    handles: &mut [(SlotId, HandleState)],
    out: &mut Vec<Effect>,
) -> Result<Released, EngineError> {
    if let Some(mut action) = releasing.action.take() {
        match action_step(run, cx, &mut action, releasing.owner, out)? {
            Progress::Waiting | Progress::Again => releasing.action = Some(action),
            // A refused release is a cleanup failure; the next release follows.
            Progress::Refused => {}
            // Another board: nothing but the end safing goes to it (section 16.11 step 7).
            Progress::Mismatch => return Ok(Released::Mismatch),
        }
        return Ok(Released::On);
    }
    let Some(index) = run.held.iter().rposition(|held| {
        held.owner == releasing.owner && !releasing.attempted.contains(&held.what)
    }) else {
        return Ok(Released::Over);
    };
    let held = run.held[index].clone();
    releasing.attempted.push(held.what.clone());
    match held.what {
        Holding::Pair {
            role,
            release: verb,
            ..
        }
        | Holding::ReleasedBy { role, verb } => {
            let ask = cx.ask(&run.opened, run.session.as_ref(), &role)?;
            let declared = ask.kind.verb(&verb).ok_or_else(|| mismatch(&role))?;
            let line = ActionLine {
                site: ActionSite::Script(releasing.step.clone()),
                role: role.clone(),
                verb: verb.clone(),
                args: Vec::new(),
                release: true,
                session: None,
            };
            match guard::admit(
                &ask,
                declared,
                None,
                &[],
                Some(&releasing.step),
                run.identified,
            ) {
                Ok(admitted) => {
                    releasing.action = Some(Box::new(Action {
                        line,
                        state: Acting::Admitted(admitted),
                    }));
                }
                Err(Refusal::Refused(error)) => refused_action(out, cx, run.now, &line, error),
                Err(Refusal::Undeclared) => return Err(mismatch(&role)),
            }
        }
        // A session is stopped, one that ended by itself too. One whose stop does not end `done`
        // stays held: the end safing stops it.
        Holding::Session(serial) => {
            let live = run.session_of(serial).cloned().ok_or_else(lost_place)?;
            let step = (releasing.owner == Owner::Suite).then(|| releasing.step.clone());
            let at = (step, releasing.step.clone(), true);
            releasing.action = Some(stop_session(run, cx, live, at, out)?);
        }
        Holding::Handle(slot) => {
            run.held.remove(index);
            if let Some((_, state)) = handles.iter_mut().find(|(candidate, _)| *candidate == slot)
                && let HandleState::Started(_, items) = *state
            {
                *state = HandleState::Stopped(items);
                // A run suite's release stands at the suite's step (ADR 0058, F3 of the SUITE-N1
                // review): the fold tells its scope by it, after the files whose stepless
                // releases are theirs (record version 5).
                let step = (releasing.owner == Owner::Suite).then(|| releasing.step.clone());
                resource(
                    out,
                    Resource {
                        step,
                        op: ResourceOp::Stop,
                        handle: slot_name(cx, slot)?,
                        reading: None,
                        outcome: ResourceOutcome::Done,
                        release: true,
                        path: None,
                        items: Some(items),
                        detail: None,
                        session: None,
                    },
                );
            }
        }
    }
    Ok(Released::On)
}

/// The `let` line of `let <name> = call <id> …` (FR-FNA-25, design 6.4: a `let` is recorded as
/// a measured value): the command's id as its `command_value` lines spell it and the output it
/// took (`seen`, the command's own answer, by name), the value and the origin the command gave,
/// the command's interval on the engine clock.
pub(crate) fn output_let(
    step: StepRef,
    name: Name,
    id: &hbs_catalog::CommandId,
    seen: &crate::Observed,
    at: TimeSpan,
    clock: ClockName,
    computed: Option<&[ComputedInput]>,
) -> EventBody {
    // A computed value (record version 5, ADR 0059) carries its inputs and has no device time.
    let (computed_from, evidence, clock) = match computed {
        Some(inputs) => (Some(inputs.to_vec()), None, None),
        None => (None, Some(judge::interval(at)), Some(clock)),
    };
    EventBody::Let(LetEvent {
        step,
        name,
        source: LetSource::Command {
            command: id.as_text(),
            output: seen.name.clone(),
        },
        value: seen.value.clone().into(),
        origin: Some(seen.origin),
        computed_from,
        evidence,
        clock,
    })
}

/// Resume exactly the enclosing script node, preserving the command scope and the
/// same judging and missing-slot rules as a device reading.
pub(crate) fn command_ended(
    run: &mut Run,
    cx: &Context,
    walk: &mut Walk,
    reply: &CallReply,
    at: TimeSpan,
    computed: Option<&Computed>,
    out: &mut Vec<Effect>,
) -> Result<(), EngineError> {
    let (section, ctx) = section_of(&mut walk.at, walk.file, cx).ok_or_else(lost_place)?;
    let child = section.frames.last().is_some_and(|f| {
        f.scope.as_ref().is_some_and(|s| s.kind == ScopeKind::Call)
            && block(cx, &f.path).is_ok_and(<[PlanNode]>::is_empty)
    });
    let success = reply.values().is_some();
    let stopped_child = if child {
        if success {
            return Ok(());
        }
        Some(
            section
                .frames
                .pop()
                .and_then(|f| f.scope)
                .ok_or_else(lost_place)?,
        )
    } else {
        None
    };
    let iters = iters(&section.frames);
    let frame = top(section)?;
    let node = block(cx, &frame.path)?
        .get(frame.next)
        .ok_or_else(lost_place)?;
    if !success {
        let cause = match reply {
            CallReply::Unknown { cause, detail } => hbs_schema::Detail {
                kind: cause.as_str().into(),
                text: detail.text.clone().or_else(|| Some(detail.kind.clone())),
            },
            CallReply::DeviceRejected { detail }
            | CallReply::AdapterRejected { detail }
            | CallReply::NotSent { detail }
            | CallReply::Failed { detail } => detail.clone(),
            CallReply::Done { .. } | CallReply::Aggregate { .. } | CallReply::Session { .. } => {
                return Err(lost_place());
            }
        };
        record(
            out,
            EventBody::NodeError(hbs_record::NodeErrorEvent {
                step: rewrite(&node.step, &iters),
                phase: hbs_record::NodePhase::Command,
                cause,
                value: None,
            }),
        );
    }
    if let Some(scope) = stopped_child {
        leave(
            out,
            scope.step,
            scope.kind,
            Flow::StoppedOnError,
            run.now,
            cx.clock(),
        );
    }
    match (&node.kind, std::mem::replace(&mut frame.work, Work::Start)) {
        (PlanNodeKind::Call(_), Work::Inside) => not_done(run, cx, section, ctx, node, &iters, out),
        (
            PlanNodeKind::Check(hbs_plan::Observation {
                source: ObservedSource::Code { output, .. },
                ..
            }),
            Work::Checking(check),
        ) => {
            let (test, weak) = *check;
            let judged = match computed {
                // A computed output (ADR 0059): judged with the inputs it rests on, no device time.
                Some(rests) => match judge::field(reply, output) {
                    Some(seen) => judge::computed(&seen.value, rests, &test, weak),
                    None => errored(),
                },
                None => judge::check(
                    Against {
                        field: output,
                        not_known: &[],
                        test: &test,
                        weak_operand: weak,
                    },
                    &Received::plain(reply.clone()),
                    at,
                ),
            };
            let result = judged.verdict;
            verdict(out, cx, rewrite(&node.step, &iters), Mode::Expect, judged);
            judged_line(run, cx, section, ctx, result, out)
        }
        (
            PlanNodeKind::Let {
                slot,
                reading: ObservedSource::Code { id, output, .. },
            },
            Work::Letting,
        ) => {
            if let Some(value) = judge::field(reply, output) {
                let step = rewrite(&node.step, &iters);
                let name = slot_name(cx, *slot)?;
                let inputs = computed.map(|rests| rests.inputs.as_slice());
                record(
                    out,
                    output_let(step, name, id, value, at, cx.clock(), inputs),
                );
                run.slots.set(
                    *slot,
                    Slot::Filled(Filled {
                        value: value.value.clone(),
                        origin: Some(value.origin),
                        not_known: false,
                        inputs: inputs.map(<[ComputedInput]>::to_vec),
                        lost: computed.is_some_and(|rests| rests.lost),
                    }),
                );
                done(section);
                Ok(())
            } else {
                run.slots.set(*slot, Slot::Missing(Unfilled::Errored));
                not_done(run, cx, section, ctx, node, &iters, out)
            }
        }
        _ => Err(lost_place()),
    }
}
