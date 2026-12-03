//! The time rules of a step's slot (contract change SLOT-C, ADR 0067; `hbs_engine.md`,
//! "SLOT-C"): where a slot starts (the grid), whether it overran and what was late, and which
//! event an ordered expectation's line is judged on (assumption A2, the place).
//!
//! Each rule is a pure function of instants and facts the walk already holds, so it is tested
//! on numbers alone. They are skeletons in this package: each answers
//! [`SlotError::NotInThisStage`] until package SLOT-N2 gives the body, calls it from the walk
//! and removes the variant.

use hbs_record::version6::{OverrunCause, SlotAnchor};
use hbs_schema::{InconclusiveReason, Nanos, TimeInterval};

/// How the previous sibling step's slot of the same body ended, as the next slot needs it.
/// `None` where a chain starts: the first slot step of a body, a step after a step without a
/// slot, a test's first step, and every round of a loop (assumption A6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviousSlot {
    /// S + W of that slot.
    pub nominal_end: Nanos,
    pub overran: bool,
    /// The slot was paused (design 8).
    pub paused: bool,
    /// The reply to its last end read, when it had one.
    pub end_read: Option<Nanos>,
}

/// Where a slot starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotStart {
    pub anchor: SlotAnchor,
    pub start: Nanos,
}

/// What the walk knows of a slot at its nominal end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotFacts {
    /// S.
    pub start: Nanos,
    /// W in ns.
    pub length: u64,
    /// The instant the walk reached the slot (the step's `enter`).
    pub arrived: Nanos,
    /// The instant the step's lines were done: `None` while they still run.
    pub lines_done: Option<Nanos>,
    /// The instant the next sibling slot was prepared: `None` while its preparation runs;
    /// `Some` with the instant when it is done, and when there is no next slot, the instant the
    /// lines were done.
    pub next_ready: Option<Nanos>,
    /// A pause fell in the slot.
    pub paused: bool,
}

/// How far a slot ended past its nominal end, and what was late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotOverrun {
    pub by: u64,
    pub cause: OverrunCause,
}

/// One event of an ordered expectation's key in the window, in stream order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyedEvent {
    pub evidence: TimeInterval,
    /// The event's origin is weak (`unknown`, `commanded_unconfirmed`): its place is taken
    /// and its line is indeterminate.
    pub weak: bool,
}

/// What the k-th line of an ordered expectation is judged on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// The event at this index of the key's events: the line is judged on its value.
    Event(usize),
    /// No event is left for the place and the whole window was observed: the line fails
    /// (none).
    Missing,
    /// The place cannot be fixed: the line is indeterminate for this reason.
    Unplaced(InconclusiveReason),
}

/// Why a slot rule gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotError {
    /// The stage skeleton of SLOT-C: package SLOT-N2 gives the bodies and removes this variant.
    NotInThisStage,
}

/// Where a slot whose observers were prepared at `ready` starts, after `previous`
/// (`hbs_engine.md` "SLOT-C", the anchor table). Skeleton: [`SlotError::NotInThisStage`].
pub fn slot_start(previous: Option<&PreviousSlot>, ready: Nanos) -> Result<SlotStart, SlotError> {
    let _ = (previous, ready);
    Err(SlotError::NotInThisStage)
}

/// Whether a slot overran, decided at its nominal end with `facts` (`None`: it kept its
/// time). Skeleton: [`SlotError::NotInThisStage`].
pub fn slot_overrun(facts: &SlotFacts) -> Result<Option<SlotOverrun>, SlotError> {
    let _ = facts;
    Err(SlotError::NotInThisStage)
}

/// The placement of each of `lines` lines of an ordered expectation on `events`, the key's
/// events in the judgment interval `window` in stream order; `observed` is whether the whole
/// window was observed (the watermark passed its end and no gap was reported). Skeleton:
/// [`SlotError::NotInThisStage`].
pub fn place_ordered(
    lines: usize,
    window: (Nanos, Nanos),
    events: &[KeyedEvent],
    observed: bool,
) -> Result<Vec<Placement>, SlotError> {
    let _ = (lines, window, events, observed);
    Err(SlotError::NotInThisStage)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three rules are skeletons: each answers `NotInThisStage` and no value. Catches a
    /// skeleton that answers a start, an overrun verdict or a placement nobody computed (a made
    /// up grid start would shift every later slot); package SLOT-N2 replaces this test with the
    /// cases of `fixtures/s13/slot/engine/cases.timeline`.
    #[test]
    fn the_slot_rules_are_skeletons() {
        assert_eq!(slot_start(None, Nanos(0)), Err(SlotError::NotInThisStage));
        let facts = SlotFacts {
            start: Nanos(0),
            length: 10_000_000,
            arrived: Nanos(0),
            lines_done: Some(Nanos(12_000_000)),
            next_ready: Some(Nanos(12_000_000)),
            paused: false,
        };
        assert_eq!(slot_overrun(&facts), Err(SlotError::NotInThisStage));
        let event = KeyedEvent {
            evidence: TimeInterval {
                earliest: Some(Nanos(1_000_000)),
                latest: Nanos(1_000_000),
            },
            weak: false,
        };
        assert_eq!(
            place_ordered(2, (Nanos(0), Nanos(20_000_000)), &[event], true),
            Err(SlotError::NotInThisStage)
        );
    }
}
