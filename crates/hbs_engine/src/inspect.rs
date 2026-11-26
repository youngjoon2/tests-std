//! What a debug halt shows of its run (design 8 "실시간 들여다보기", DEB-5, UC-5.4 flow 2,
//! FX-LIVE): what the scopes hold, the state of the debugger targets and the observers that are
//! armed. Only what the engine already has: nothing is read for it and no call is made.
use hbs_catalog::DeviceType;
use hbs_record::{ActionOutcome, EventBody, Mode, ReadValue};
use hbs_schema::{Name, Nanos, Source, StepRef};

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
    /// The source of the run's values: what the host runs (honesty rule 5).
    pub source: Source,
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

/// The inspection of `run` as it stands.
pub(crate) fn inspect(
    cx: &Context,
    run: &Run,
    reads: &TargetReads,
) -> Result<Inspection, crate::EngineError> {
    let held = run
        .held
        .iter()
        .map(|held| held.inspected(cx))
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
    Ok(Inspection {
        held: Bounded::of(held),
        targets: Bounded::of(targets),
        observers: Bounded::of(observers),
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
}
