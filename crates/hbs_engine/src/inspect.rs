//! What a debug halt shows of its run (design 8 "실시간 들여다보기", DEB-5, UC-5.4 flow 2,
//! FX-LIVE): what the scopes hold, the state of the debugger targets and the observers that are
//! armed. Only what the engine already has: nothing is read for it and no call is made.
use hbs_catalog::DeviceType;
use hbs_record::version5::ComputedInput;
use hbs_record::{ActionOutcome, EventBody, Mode, ReadValue, VerdictEvent};
use hbs_schema::{Name, Nanos, Origin, Source, StepRef, Value, Verdict};

use crate::run::{Context, Run, Stage};

/// The most entries of each list of an inspection [출발점]; the entries past it are counted, not
/// dropped in silence (RS-5: a code constant, not a setting).
pub const INSPECTION_ENTRIES_MAX: usize = 64;

/// The type of design 3 whose roles are the targets behind a debugger driver, and its reading of
/// the target's run state (`running`, `halted`, `disconnected`, `unknown`). A dotless type id is
/// the std pack's alone (`hbs_catalog.md` 23.4 rule 6), so the id names that declaration.
const TARGET_TYPE: (&str, u32) = ("debugger", 1);
const TARGET_STATE: &str = "state";

/// A list of an inspection: its first [`INSPECTION_ENTRIES_MAX`] entries in order, and how many
/// more there were.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounded<T> {
    pub entries: Vec<T>,
    pub omitted: u64,
}

impl<T> Bounded<T> {
    fn of(mut all: Vec<T>) -> Self {
        let omitted = all.len().saturating_sub(INSPECTION_ENTRIES_MAX);
        all.truncate(INSPECTION_ENTRIES_MAX);
        Self {
            entries: all,
            omitted: u64::try_from(omitted).unwrap_or(u64::MAX),
        }
    }
}

/// The inspection of a debug halt ([`crate::Engine::inspection`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inspection {
    /// What the scopes hold (H1), oldest first.
    pub held: Bounded<HeldEntry>,
    /// The run's opened roles of the debugger type, in the order they were opened. Empty: the
    /// run has no target.
    pub targets: Bounded<TargetEntry>,
    /// The observers armed and not yet judged.
    pub observers: Bounded<ObserverEntry>,
    /// UXR-C4: the names of the halt's place (its test's and its file scope's `let` names and
    /// loop variables) and what each holds now, in the plan's slot order.
    pub bindings: Bounded<BindingEntry>,
    /// UXR-C4: what stopped a halt at a failure. `None` at a breakpoint and at a person's pause.
    pub stopped_by: Option<StoppedBy>,
    /// The source of the run's values: what the host runs (honesty rule 5).
    pub source: Source,
}

/// One name of a halt's place (UXR-C4): the line that names it and what it holds now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingEntry {
    pub name: Name,
    pub kind: BindingKind,
    /// The line that names it, in the plan's form (no `iter:` segment).
    pub step: StepRef,
    pub state: BindingState,
}

/// What names a binding: a `let`, or a `for each` line's variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingKind {
    Let,
    Loop,
}

/// What a name holds now, as the engine holds it (16.8 X3): nothing is filled in for a name
/// without a value, and the value of a sensitive reading's `let` is never given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingState {
    /// A value. A `let`'s with its origin; a loop variable's without.
    Value {
        value: Value,
        origin: Option<Origin>,
        /// A word its field declares "not known".
        not_known: bool,
        /// The inputs of a computed value, exactly when its origin is computed.
        inputs: Option<Vec<ComputedInput>>,
    },
    /// The run did not reach the line that names it yet.
    Empty,
    /// The line that names it ran and gave no value.
    Missing(MissingWhy),
    /// A `let` of a sensitive reading (ADR 0062): its value is not given, filled or not.
    Sensitive,
}

/// Why a name holds no value after its line ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingWhy {
    /// Its `let` ended without a value by a verdict (a fail or an inconclusive).
    Failed,
    /// Its `let` did not end `done`, or a stop kept it from running.
    Errored,
}

/// What stopped a halt at a failure (UXR-C4): its cause, the line that stopped it when the engine
/// knows it, and the verdict lines that made the stop as the engine wrote them, in record order.
/// Empty verdicts: no verdict line stopped it (an action, a read or a refusal did).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoppedBy {
    pub cause: StopCause,
    pub step: Option<StepRef>,
    pub verdicts: Bounded<VerdictEvent>,
}

/// The cause of a halt at a failure: a fail verdict, or an error (a line that did not end
/// `done`, a guard's refusal, an error verdict, any verdict of a setup that is no pass).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopCause {
    Failure,
    Error,
}

/// Who holds a holding (S5, H1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldBy {
    Test,
    File,
    /// A manual call at a halt or at idle (kept in the session safe plan).
    Manual,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeldWhat {
    /// The state pair `pair` on `role`, which the role's safe verb `release` ends.
    Pair {
        role: Name,
        pair: Name,
        release: Name,
    },
    /// What the verb `release` ends on `role`: the `released_by` of the verb that took it.
    Release { role: Name, release: Name },
    /// The handle `handle` that a `start` made of the stream `stream` of `role` (H3).
    Handle {
        handle: Name,
        role: Name,
        stream: Name,
    },
}

/// One thing the run holds and the line that took it (`None`: a manual call's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldEntry {
    pub what: HeldWhat,
    pub by: HeldBy,
    pub step: Option<StepRef>,
}

/// A target and what the run knows of its run state: the last read of its `state` this run made.
/// `None`: the run did not read it, and the engine does not know it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetEntry {
    pub role: Name,
    pub last: Option<TargetRead>,
}

/// How that read ended, and the field `state` of its answer when it was `done` and gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetRead {
    /// The reading read: the type's `state`.
    pub reading: Name,
    pub outcome: ActionOutcome,
    pub state: Option<ReadValue>,
}

/// An armed observer: its line, its mode (a `watch`, a window line, a `wait until`), what it
/// reads, and the start of its judging interval on the engine clock once its window is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObserverEntry {
    pub step: StepRef,
    pub mode: Mode,
    pub role: Name,
    pub reading: Name,
    pub from: Option<Nanos>,
}

fn is_target(kind: &DeviceType) -> bool {
    kind.id.name.as_str() == TARGET_TYPE.0 && kind.id.major == TARGET_TYPE.1
}

/// The last `state` read of each target role in this run's record, kept by the engine across the
/// inputs of the run (the effects of [`crate::Engine::handle`], the review's F1): the run's own
/// reads and a person's manual reads at its halts. The run's start forgets what was noted before
/// it (the idle bench's manual reads, a finished run's reads).
#[derive(Clone, Debug, Default)]
pub(crate) struct TargetReads(Vec<(Name, TargetRead)>);

impl TargetReads {
    /// Takes the `state` reads of target roles among `effects`' record lines, whatever their
    /// cause (the run's line or a manual read).
    pub(crate) fn note(&mut self, cx: &Context, effects: &[crate::Effect]) {
        for effect in effects {
            let crate::Effect::Record(EventBody::Read(read)) = effect else {
                continue;
            };
            if read.reading.as_str() != TARGET_STATE || !cx.kind(&read.role).is_ok_and(is_target) {
                continue;
            }
            let last = TargetRead {
                reading: read.reading.clone(),
                outcome: read.outcome.clone(),
                state: read
                    .values
                    .iter()
                    .find(|value| value.field.as_str() == TARGET_STATE)
                    .cloned(),
            };
            match self.0.iter_mut().find(|(role, _)| *role == read.role) {
                Some((_, held)) => *held = last,
                None => self.0.push((read.role.clone(), last)),
            }
        }
    }

    fn of(&self, role: &Name) -> Option<TargetRead> {
        self.0
            .iter()
            .find(|(held, _)| held == role)
            .map(|(_, read)| read.clone())
    }
}

/// The most verdict lines that are no pass the engine keeps of a run for what a halt at a failure
/// shows of its cause [출발점]: the newest ones. The lines that stop a part come right before the
/// halt, so the bound is not met by them; a line past it is not shown (a code constant, RS-5).
pub(crate) const VERDICT_LEDGER_MAX: usize = 4 * INSPECTION_ENTRIES_MAX;

/// The newest verdict lines of the run that are no pass, as the record took them (UXR-C4): what a
/// halt at a failure copies of the lines that stopped it. The run's start forgets those of before.
#[derive(Clone, Debug, Default)]
pub(crate) struct VerdictLedger(std::collections::VecDeque<VerdictEvent>);

impl VerdictLedger {
    pub(crate) fn note(&mut self, effects: &[crate::Effect]) {
        for effect in effects {
            if let crate::Effect::Record(EventBody::Verdict(line)) = effect
                && line.verdict != Verdict::Pass
            {
                if self.0.len() == VERDICT_LEDGER_MAX {
                    self.0.pop_front();
                }
                self.0.push_back(line.clone());
            }
        }
    }

    /// The newest line of each of `steps`, in the order the record took them.
    fn of(&self, steps: &[StepRef]) -> Vec<VerdictEvent> {
        let mut found: Vec<(usize, &VerdictEvent)> = steps
            .iter()
            .filter_map(|step| {
                self.0
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, line)| line.step == *step)
            })
            .collect();
        found.sort_by_key(|(at, _)| *at);
        found.dedup_by_key(|(at, _)| *at);
        found.into_iter().map(|(_, line)| line.clone()).collect()
    }
}

/// The names of the halt's place and what each holds (UXR-C4), from the walk's slots of that
/// place and the run's slot states.
fn bindings(cx: &Context, run: &Run) -> Result<Vec<BindingEntry>, crate::EngineError> {
    let Stage::Walking(walk) = &run.stage else {
        return Ok(Vec::new());
    };
    let plan = cx.script()?.plan();
    let mut out = Vec::new();
    for slot in walk.names(cx)? {
        let Some(planned) = plan.slots().get(slot.0 as usize) else {
            continue;
        };
        let kind = match planned.kind {
            hbs_plan::SlotKind::Let => BindingKind::Let,
            hbs_plan::SlotKind::LoopVariable => BindingKind::Loop,
            _ => continue,
        };
        out.push(BindingEntry {
            name: planned.name.clone(),
            kind,
            step: planned.step.clone(),
            state: shown(
                kind,
                binding_state(
                    planned.sensitive,
                    run.slots.get(slot),
                    run.slots.earlier_round(slot),
                ),
            ),
        });
    }
    Ok(out)
}

/// A name's state as a halt shows it: a loop variable's value without an origin, which the
/// control's `loop` binding does not hold (`hbs_wire.md`, "UXR-C4"), also one over a `let`'s value.
fn shown(kind: BindingKind, state: BindingState) -> BindingState {
    match (kind, state) {
        (
            BindingKind::Loop,
            BindingState::Value {
                value, not_known, ..
            },
        ) => BindingState::Value {
            value,
            origin: None,
            not_known,
            inputs: None,
        },
        (_, state) => state,
    }
}

/// What a slot holds, as a name's state. A sensitive reading's `let` gives no value whatever it
/// holds; a slot no line filled is `Empty`, not a value, and so is one whose line has not run in
/// the loop round the walk stands in (`earlier_round`, package UXR-W3J fix round 1): an earlier
/// round's value or reason is not given as this round's.
pub(crate) fn binding_state(
    sensitive: bool,
    slot: &crate::value::Slot,
    earlier_round: bool,
) -> BindingState {
    use crate::value::{Slot, Unfilled};
    if sensitive {
        return BindingState::Sensitive;
    }
    if earlier_round {
        return BindingState::Empty;
    }
    match slot {
        Slot::Empty => BindingState::Empty,
        Slot::Filled(filled) => BindingState::Value {
            value: filled.value.clone(),
            origin: filled.origin,
            not_known: filled.not_known,
            inputs: filled.inputs.clone(),
        },
        Slot::Missing(Unfilled::Failed) => BindingState::Missing(MissingWhy::Failed),
        Slot::Missing(Unfilled::Errored) => BindingState::Missing(MissingWhy::Errored),
    }
}

/// The inspection of `run` as it stands.
pub(crate) fn inspect(
    cx: &Context,
    run: &Run,
    reads: &TargetReads,
    verdicts: &VerdictLedger,
) -> Result<Inspection, crate::EngineError> {
    let held = run
        .held
        .iter()
        .map(|held| held.inspected(run, cx))
        .collect::<Result<Vec<_>, _>>()?;
    let targets = run
        .opened
        .iter()
        .filter(|opened| cx.kind(&opened.role).is_ok_and(is_target))
        .map(|opened| TargetEntry {
            role: opened.role.clone(),
            last: reads.of(&opened.role),
        })
        .collect();
    let observers = match &run.stage {
        Stage::Walking(walk) => walk.observers(),
        _ => Vec::new(),
    };
    let stopped_by = run
        .debug
        .as_ref()
        .filter(|debug| debug.phase == crate::DebugPhase::AtFailure)
        .and_then(|debug| debug.failure.as_ref())
        .map(|failure| StoppedBy {
            cause: failure.cause,
            step: failure.step.clone(),
            verdicts: Bounded::of(verdicts.of(&failure.lines)),
        });
    Ok(Inspection {
        held: Bounded::of(held),
        targets: Bounded::of(targets),
        observers: Bounded::of(observers),
        bindings: Bounded::of(bindings(cx, run)?),
        stopped_by,
        source: cx.config.target.source(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Catches a list cut in silence, a bound other than the constant, or entries out of order:
    /// past the bound the entries are counted, and a list within it is whole.
    #[test]
    fn a_list_past_the_bound_keeps_its_first_entries_and_counts_the_rest() {
        let past = Bounded::of((0..INSPECTION_ENTRIES_MAX + 3).collect::<Vec<_>>());
        assert_eq!(
            past.entries,
            (0..INSPECTION_ENTRIES_MAX).collect::<Vec<_>>()
        );
        assert_eq!(past.omitted, 3);
        let within = Bounded::of(vec![7, 8]);
        assert_eq!((within.entries, within.omitted), (vec![7, 8], 0));
    }

    /// A loop variable over a measured `let` is shown without an origin: the control's `loop`
    /// binding refuses one, and a halt's state would not be sent. A `let` keeps its origin.
    #[test]
    fn a_loop_variable_is_shown_without_an_origin() {
        let held = |origin| BindingState::Value {
            value: Value::Int(3),
            origin,
            not_known: false,
            inputs: None,
        };
        let measured = || held(Some(Origin::Measured));
        assert_eq!(shown(BindingKind::Loop, measured()), held(None));
        assert_eq!(shown(BindingKind::Let, measured()), measured());
    }

    /// UXR-C4: each slot state as a name's state. Catches a name without a value given one (0,
    /// a default), the two reasons of a missing value swapped, a sensitive reading's value given
    /// out when its slot holds one, and an earlier loop round's value or reason given as this
    /// round's (fix round 1).
    #[test]
    fn a_slot_is_its_names_state_and_a_sensitive_one_gives_no_value() {
        use crate::value::{Filled, Slot, Unfilled};
        let filled = Slot::Filled(Filled {
            value: Value::Int(3),
            origin: Some(Origin::Measured),
            not_known: true,
            inputs: None,
            lost: false,
        });
        assert_eq!(
            binding_state(false, &filled, false),
            BindingState::Value {
                value: Value::Int(3),
                origin: Some(Origin::Measured),
                not_known: true,
                inputs: None,
            }
        );
        assert_eq!(
            binding_state(false, &Slot::Empty, false),
            BindingState::Empty
        );
        assert_eq!(
            binding_state(false, &Slot::Missing(Unfilled::Failed), false),
            BindingState::Missing(MissingWhy::Failed)
        );
        assert_eq!(
            binding_state(false, &Slot::Missing(Unfilled::Errored), false),
            BindingState::Missing(MissingWhy::Errored)
        );
        // An earlier round's value or reason is not this round's (fix round 1).
        for slot in [&filled, &Slot::Missing(Unfilled::Failed)] {
            assert_eq!(binding_state(false, slot, true), BindingState::Empty);
        }
        for slot in [filled, Slot::Empty, Slot::Missing(Unfilled::Failed)] {
            assert_eq!(binding_state(true, &slot, false), BindingState::Sensitive);
        }
    }

    /// UXR-C4: the ledger keeps the newest lines that are no pass, up to its bound, and gives the
    /// newest line of each step asked for in record order. Catches a pass kept, the oldest line of
    /// a step given, the order of the steps asked for taken for the record's, and no bound.
    #[test]
    fn the_ledger_gives_the_newest_line_of_each_step_in_record_order() {
        let step = |line: u32| StepRef {
            input: hbs_schema::Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap(),
            line,
            path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
        };
        let verdict = |line: u32, verdict: Verdict, samples: u32| VerdictEvent {
            step: step(line),
            unrun: None,
            mode: Mode::Expect,
            ordinal: None,
            window: None,
            evidence: None,
            clock: None,
            value: None,
            origin: None,
            computed_from: None,
            samples,
            gap: None,
            read_late: None,
            verdict,
            hold: None,
            through: None,
            notes: Vec::new(),
            basis: None,
        };
        let record = |line| crate::Effect::Record(EventBody::Verdict(line));
        let mut ledger = VerdictLedger::default();
        ledger.note(&[
            record(verdict(3, Verdict::Fail, 1)),
            record(verdict(4, Verdict::Pass, 0)),
            record(verdict(5, Verdict::Error, 0)),
            record(verdict(3, Verdict::Fail, 2)),
        ]);
        assert_eq!(
            ledger.of(&[step(3), step(5), step(4)]),
            [verdict(5, Verdict::Error, 0), verdict(3, Verdict::Fail, 2)]
        );
        let many: Vec<_> = (0..VERDICT_LEDGER_MAX + 2)
            .map(|at| record(verdict(100 + u32::try_from(at).unwrap(), Verdict::Fail, 0)))
            .collect();
        ledger.note(&many);
        assert!(ledger.of(&[step(100), step(101), step(5)]).is_empty());
        assert_eq!(ledger.of(&[step(102)]).len(), 1);
    }
}
