//! The program that asks for a test's lines while it runs (ADR 0076 decision 3).
//!
//! A test of a live plan ([`hbs_plan::program::live`]) has an empty body. When the walk reaches
//! the end of what the body holds, the program is asked for the next line: the line is bound,
//! put at the end of the body and walked as any other, and its result goes back. So the guard,
//! the judging, the slots, the releases and the record are the ones every test has.
//!
//! The program judges nothing: an expectation's verdict is the engine's. A failed expectation
//! stops nothing. An error stops the test, and the program is told to end ([`Effect::Cancel`]);
//! whatever way it ends, the walk leaves the body and cleans up.

use hbs_plan::PlanNode;
use hbs_plan::program::live::{LiveBound, LivePlace};
use hbs_plan::step_slot::SlotEntry;
use hbs_record::{CommandValue, EventBody, NodeErrorEvent, NodePhase};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Detail, Nanos, StepRef, Value, Verdict};

use crate::engine::{Engine, EngineError};
use crate::run::{Run, Stage, unexpected};
use crate::walk;

// What a line is made of, for the host that reads it from the program.
pub use hbs_plan::ObserveMode;
pub use hbs_plan::program::live::{LiveCondition, LiveLine, LiveReading, LiveValue};

/// The lines one test may ask for: a loop that never ends stops here when every round asks.
pub const MAX_ASKS: u32 = 20_000;
/// The scopes a test may have open at once; the record holds a few more
/// ([`hbs_record::MAX_SCOPE_DEPTH`]).
pub const MAX_OPEN: usize = 48;
const _: () = assert!(MAX_OPEN + 4 <= hbs_record::MAX_SCOPE_DEPTH);

/// What the record calls the test's own code where it notes a value or judges.
const TEST_CODE: &str = "test code";

/// One run of a test's program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProgramId(pub u64);

/// What the program asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// The next line of the test.
    Line(LiveLine),
    /// The innermost open scope ends.
    Leave,
    /// A note for the record: no measurement and no judgement.
    Note { label: String, text: String },
}

/// How the program ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// The test's code ran to its end.
    Returned,
    /// An `assert` of the test's code failed.
    Asserted { line: u32, text: String },
    /// Its code raised, it died, or it did not answer.
    Failed { line: u32, why: Detail },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Ask {
        id: ProgramId,
        ticket: u64,
        /// The line of the test file that asks.
        line: u32,
        ask: Box<Ask>,
        now: Nanos,
    },
    Ended {
        id: ProgramId,
        end: End,
        now: Nanos,
    },
}

/// The answer to an [`Ask`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The worst verdict the line gave; in a slot its lines are judged when the slot ends.
    pub verdict: Option<Verdict>,
    /// The value a read gave.
    pub value: Option<Value>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    /// Run the test at this place of the plan.
    Launch { id: ProgramId, test: usize },
    Answer {
        id: ProgramId,
        ticket: u64,
        answer: Answer,
    },
    /// End the program now: nothing it asks for is taken any more.
    Cancel(ProgramId),
}

/// The program of the test under way.
#[derive(Debug, Clone)]
pub(crate) struct Active {
    pub(crate) id: ProgramId,
    pub(crate) test: usize,
    pub(crate) at: At,
    /// What the walk takes at the end of the body before anything else.
    pub(crate) due: Option<Due>,
    /// The walk waits for the program.
    pub(crate) resting: bool,
    seen: u64,
    asks: u32,
    scopes: u32,
    pub(crate) reads: bool,
    verdict: Option<Verdict>,
    /// How many effects of this answer were looked at for a verdict.
    noted: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum At {
    /// The program runs its own code.
    Thinking,
    /// The walk does what `ticket` asked for.
    Working { ticket: u64 },
    /// The walk ends the scopes above `depth`.
    Closing { ticket: u64, depth: usize },
    /// The program ended.
    Done,
}

#[derive(Debug, Clone)]
pub(crate) enum Due {
    /// The line cannot be done.
    Refused(StepRef, LocalizedText),
    /// A line the open slot judges.
    Entry(Box<SlotEntry>),
    Note(StepRef, String, String),
    Ended(StepRef, End),
}

/// An input bound to where the walk stands.
#[derive(Debug, Clone)]
pub(crate) enum Bound {
    /// The node is in the plan already.
    Node,
    Close(usize),
    Due(Due),
}

impl Active {
    pub(crate) fn new(id: ProgramId, test: usize) -> Active {
        Active {
            id,
            test,
            at: At::Thinking,
            due: None,
            resting: true,
            seen: 0,
            asks: 0,
            scopes: 0,
            reads: false,
            verdict: None,
            noted: 0,
        }
    }

    /// The worst verdict among the lines written since the last look.
    pub(crate) fn note(&mut self, out: &[crate::Effect]) {
        let rank = |verdict: &Verdict| match verdict {
            Verdict::Error => 0,
            Verdict::Fail => 1,
            Verdict::Pass => 3,
            _ => 2,
        };
        for effect in out.get(self.noted..).unwrap_or(&[]) {
            if let crate::Effect::Record(EventBody::Verdict(line)) = effect
                && self
                    .verdict
                    .is_none_or(|had| rank(&line.verdict) < rank(&had))
            {
                self.verdict = Some(line.verdict);
            }
        }
        self.noted = out.len();
    }

    pub(crate) fn answer(&mut self, ticket: u64, value: Option<Value>) -> crate::Effect {
        self.at = At::Thinking;
        self.resting = true;
        crate::Effect::Program(Effect::Answer {
            id: self.id,
            ticket,
            answer: Answer {
                verdict: self.verdict.take(),
                value,
            },
        })
    }

    /// Whether the lines of the scope the walk stands in are still to come.
    pub(crate) fn open(&self) -> bool {
        !matches!(self.at, At::Closing { .. } | At::Done)
    }
}

/// The line that says why the test's code went no further.
pub(crate) fn failed(step: StepRef, cause: Detail) -> EventBody {
    EventBody::NodeError(NodeErrorEvent {
        step,
        phase: NodePhase::Command,
        cause,
        value: None,
    })
}

/// A note of the test's code: it carries no origin, so it reads as no measurement.
pub(crate) fn note(
    step: StepRef,
    label: String,
    text: String,
    at: Nanos,
    clock: hbs_schema::ClockName,
) -> EventBody {
    EventBody::CommandValue(CommandValue {
        step,
        command: TEST_CODE.to_owned(),
        label,
        value: Value::Text(text).into(),
        origin: None,
        from: None,
        at,
        clock,
    })
}

impl Run {
    /// Before an input is taken.
    pub(crate) fn program_begins(&mut self) {
        if let Some(active) = &mut self.program {
            active.resting = false;
            active.noted = 0;
        }
    }

    /// After an input was taken: the program of a body the walk left is over. It is told so
    /// before anything else of the answer.
    pub(crate) fn program_ends(&mut self, out: &mut Vec<crate::Effect>) {
        let Some(active) = &mut self.program else {
            return;
        };
        active.note(out);
        let stands = self.safety.is_none()
            && self.emergency.is_none()
            && matches!(&self.stage, Stage::Walking(walk) if walk::live_test(walk) == Some(active.test));
        if !stands {
            if active.at != At::Done {
                out.insert(0, crate::Effect::Program(Effect::Cancel(active.id)));
            }
            self.program = None;
        }
    }

    pub(crate) fn program_input(&mut self, input: Input) -> Result<(), EngineError> {
        let bound = self
            .program_bound
            .take()
            .ok_or_else(|| unexpected("a program's input was not bound"))?;
        let (Input::Ask { now, .. } | Input::Ended { now, .. }) = &input;
        let now = *now;
        if now < self.now {
            return Err(unexpected("a program's input precedes the engine clock"));
        }
        self.now = now;
        let active = self
            .program
            .as_mut()
            .ok_or_else(|| unexpected("no program runs"))?;
        match input {
            Input::Ask { ticket, ask, .. } => {
                active.seen = ticket;
                active.asks += 1;
                active.verdict = None;
                active.at = At::Working { ticket };
                active.reads = matches!(*ask, Ask::Line(LiveLine::Read(_) | LiveLine::Receive(..)));
                match bound {
                    Bound::Node => {
                        if matches!(*ask, Ask::Line(LiveLine::Call(_) | LiveLine::Slot(..))) {
                            active.scopes += 1;
                        }
                    }
                    Bound::Close(depth) => active.at = At::Closing { ticket, depth },
                    Bound::Due(due) => active.due = Some(due),
                }
            }
            Input::Ended { .. } => {
                active.at = At::Done;
                if let Bound::Due(due) = bound {
                    active.due = Some(due);
                }
            }
        }
        Ok(())
    }
}

/// Where a line was put in the plan: the test and the block.
pub(crate) type Grown = Option<(usize, Vec<usize>)>;

impl Engine {
    /// Binds what the program sent to where the walk stands, and puts a line it asks for in the
    /// plan. `None`: the input is of a program that is over, or not the next one of its program,
    /// and nothing follows it.
    pub(crate) fn grow(&mut self, input: &Input) -> Result<Option<(Bound, Grown)>, EngineError> {
        let (Input::Ask { id, .. } | Input::Ended { id, .. }) = input;
        let Some(active) = self.run.program.as_ref().filter(|active| active.id == *id) else {
            return Ok(None);
        };
        let Stage::Walking(walk) = &self.run.stage else {
            return Ok(None);
        };
        let Some(place) = walk::live_place(walk, &self.context)? else {
            return Ok(None);
        };
        let step = |line: u32| StepRef {
            line,
            ..place.step.clone()
        };
        let (ticket, line, ask) = match input {
            Input::Ended { .. } if active.at == At::Done => return Ok(None),
            Input::Ended { end, .. } => {
                let line = match end {
                    End::Returned => place.step.line,
                    End::Asserted { line, .. } | End::Failed { line, .. } => *line,
                };
                let due = Due::Ended(step(line), end.clone());
                return Ok(Some((Bound::Due(due), None)));
            }
            Input::Ask {
                ticket, line, ask, ..
            } => (*ticket, *line, ask),
        };
        if active.at != At::Thinking || ticket <= active.seen {
            return Err(unexpected(
                "a program asks before its last line was answered",
            ));
        }
        let refused =
            |why: LocalizedText| Ok(Some((Bound::Due(Due::Refused(step(line), why)), None)));
        if active.asks >= MAX_ASKS {
            return refused(hbs_schema::human_text!(
                "the test asked for more than {MAX_ASKS} lines",
                "테스트가 {MAX_ASKS}줄보다 많이 불렀음"
            ));
        }
        let asked = match &**ask {
            Ask::Note { label, text } => {
                let due = Due::Note(step(line), label.clone(), text.clone());
                return Ok(Some((Bound::Due(due), None)));
            }
            Ask::Leave => {
                return Ok(match place.depth.checked_sub(1) {
                    Some(depth) if depth > 0 => Some((Bound::Close(depth), None)),
                    _ => {
                        return refused(hbs_schema::human_text!(
                            "no call or slot is open",
                            "열린 명령 호출이나 슬롯이 없음"
                        ));
                    }
                });
            }
            Ask::Line(asked) => asked,
        };
        let mut path = match (&place.slot, asked) {
            (Some(slot), LiveLine::Expect { .. }) => slot.clone(),
            _ => place.step.path.clone(),
        };
        if matches!(asked, LiveLine::Call(_) | LiveLine::Slot(..)) {
            if place.depth > MAX_OPEN {
                return refused(hbs_schema::human_text!(
                    "more than {MAX_OPEN} calls stand inside one another",
                    "명령 호출이 {MAX_OPEN}겹보다 깊음"
                ));
            }
            path.push(hbs_schema::ScopeSeg::Step(active.scopes + 1));
        }
        let test = active.test;
        let plan = self.context.script()?.plan();
        let place_of = LivePlace { line, path };
        let bound = plan
            .bind_live(
                &self.context.registry,
                place_of,
                asked,
                place.slot.is_some(),
            )
            .and_then(|bound| {
                crate::fit::live(&bound, plan, &self.context.registry, &self.context.fitted)?;
                Ok(bound)
            });
        match bound {
            Err(why) => refused(why),
            Ok(LiveBound::Entry(entry)) => {
                Ok(Some((Bound::Due(Due::Entry(Box::new(entry))), None)))
            }
            Ok(LiveBound::Node(node)) => {
                self.append(test, &place.at, node)?;
                Ok(Some((Bound::Node, Some((test, place.at)))))
            }
        }
    }

    fn append(&mut self, test: usize, at: &[usize], node: PlanNode) -> Result<(), EngineError> {
        let grown = self
            .context
            .plan
            .as_mut()
            .is_some_and(|plan| plan.append_live(test, at, node));
        grown
            .then_some(())
            .ok_or_else(|| unexpected("the plan has no place for the line"))
    }

    /// Takes a line back that the run did not take.
    pub(crate) fn shrink(&mut self, grown: &Grown) {
        if let (Some((test, at)), Some(plan)) = (grown, self.context.plan.as_mut()) {
            plan.take_back_live(*test, at);
        }
    }
}
