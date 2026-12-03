//! The time rules of a step's slot (contract change SLOT-C, package SLOT-N2, ADR 0067;
//! `hbs_engine.md`, "SLOT-C"): where a slot starts (the grid), whether it overran and what was
//! late, and which event an ordered expectation's line is judged on (assumption A2, the place).
//!
//! Each rule is a pure function of instants and facts the walk already holds, so it is tested
//! on numbers alone. The walk (`walk.rs`) calls them: [`slot_start`] when a slot opens,
//! [`slot_overrun`] when its lines and the next slot's preparation are done, [`place_ordered`]
//! when an ordered expectation is decided.

use hbs_record::version6::{OverrunCause, SlotAnchor};
use hbs_schema::{InconclusiveReason, Nanos, TimeInterval};

/// How the previous sibling step's slot of the same body ended, as the next slot needs it.
/// `None` where a chain starts: the first slot step of a body, a step after a step without a
/// slot, a test's first step, every round of a loop (assumption A6), and after a slot that was
/// cut (its step stopped before its time was kept).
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

/// What the walk knows of a slot when its lines and the next slot's preparation are done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotFacts {
    /// S.
    pub start: Nanos,
    /// W in ns.
    pub length: u64,
    /// The instant the walk reached the slot (the step's `enter`).
    pub arrived: Nanos,
    /// The instant the step's lines were done: `None` while they still run, which is later than
    /// any instant known.
    pub lines_done: Option<Nanos>,
    /// The instant the next sibling slot was prepared: `None` while its preparation runs;
    /// `Some` with the instant when it is done, and when there is no next slot, the instant the
    /// lines were done.
    pub next_ready: Option<Nanos>,
    /// A pause fell in the slot.
    pub paused: bool,
    /// The instant the hold to E was released: `None` while it holds and for a slot that had
    /// no hold (its lines or the next slot's preparation ran past E). Round 3 of package SLOT-N2
    /// (judgment J192): a pause in the hold that takes the release past E is an overrun.
    pub released: Option<Nanos>,
}

/// How far a slot ended past its nominal end, and what was late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotOverrun {
    pub by: u64,
    pub cause: OverrunCause,
}

/// One event of an ordered expectation's key whose evidence lies inside the judgment interval
/// or across one of its ends, in stream order.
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
    /// The place cannot be fixed, or its event cannot decide it: the line is indeterminate for
    /// this reason.
    Unplaced(InconclusiveReason),
}

/// Where a slot whose observers were ready at `ready` starts, after `previous`
/// (`hbs_engine.md` "SLOT-C", the anchor table): an overrun comes before a pause, a pause before
/// an end read. `ready` is the instant the walk reached the slot with its observers prepared:
/// after the barriers of its event lines, or at once when they were prepared before.
pub fn slot_start(previous: Option<&PreviousSlot>, ready: Nanos) -> SlotStart {
    let (anchor, start) = match previous {
        None => (SlotAnchor::Start, ready),
        Some(previous) if previous.overran => (SlotAnchor::AfterOverrun, ready),
        Some(previous) if previous.paused => (SlotAnchor::AfterPause, ready),
        Some(PreviousSlot {
            end_read: Some(reply),
            ..
        }) => (SlotAnchor::AfterEndRead, *reply),
        Some(previous) => (SlotAnchor::Grid, previous.nominal_end),
    };
    SlotStart { anchor, start }
}

/// Whether a slot overran, decided at its nominal end E = S + W with `facts` (`None`: it kept
/// its time). The rows of the table in order (`hbs_engine.md` "SLOT-C"): the walk reached it
/// after E (`arrival`, by the end of its lines), a pause took it past E (`paused`, by its end:
/// its lines, the next slot's preparation and the release of its hold, J192),
/// its lines were not done at E (`lines`, by the end of its lines), the next slot's preparation
/// was not done at E (`prepare`, by the end of the preparation). A slot ends when its lines and
/// the next slot's preparation are done; an instant still unknown is later than E and adds
/// nothing to the overrun. Waking late from the hold is no overrun.
pub fn slot_overrun(facts: &SlotFacts) -> Option<SlotOverrun> {
    let end = Nanos(facts.start.0.saturating_add(facts.length));
    let past = |instant: Option<Nanos>| instant.is_none_or(|at| at > end);
    let by = |instant: Option<Nanos>| instant.map_or(0, |at| at.0.saturating_sub(end.0));
    let ended = match (facts.lines_done, facts.next_ready) {
        (Some(lines), Some(ready)) => Some(lines.max(ready)),
        (lines, ready) => lines.or(ready),
    };
    // A paused slot ends when its hold is released too.
    let paused_end = match facts.released {
        Some(released) => ended.map(|ended| ended.max(released)),
        None => ended,
    };
    let cause = if facts.arrived > end {
        return Some(SlotOverrun {
            by: by(facts.lines_done),
            cause: OverrunCause::Arrival,
        });
    } else if facts.paused && past(paused_end) {
        (OverrunCause::Paused, paused_end)
    } else if past(facts.lines_done) {
        (OverrunCause::Lines, facts.lines_done)
    } else if past(facts.next_ready) {
        (OverrunCause::Prepare, facts.next_ready)
    } else {
        return None;
    };
    Some(SlotOverrun {
        by: by(cause.1),
        cause: cause.0,
    })
}

/// The placement of each of `lines` lines of an ordered expectation (assumption A2):
/// `events` are the key's events whose evidence touches the judgment interval `window`, in
/// stream order, and `observed` is whether the whole window was observed (the watermark passed
/// its end and the coverage did not break). The k-th line is judged on the k-th event. An event
/// across an end of the window cannot be placed: from its place on every line is
/// indeterminate (`edge_straddle`). A weak event takes its place and leaves its line
/// indeterminate (`weak_origin`). A place without an event fails when the window was observed
/// (`Missing`), else it is indeterminate (`observation_gap`). Events beyond the number of lines
/// are not looked at (assumption A3).
pub fn place_ordered(
    lines: usize,
    window: (Nanos, Nanos),
    events: &[KeyedEvent],
    observed: bool,
) -> Vec<Placement> {
    let (start, end) = window;
    let mut placements = Vec::with_capacity(lines);
    let mut cut: Option<InconclusiveReason> = None;
    for k in 0..lines {
        if let Some(reason) = cut {
            placements.push(Placement::Unplaced(reason));
            continue;
        }
        let placement = match events.get(k) {
            Some(event) => {
                let earliest = event.evidence.earliest.unwrap_or(event.evidence.latest);
                let inside = earliest >= start && event.evidence.latest <= end;
                if !inside {
                    cut = Some(InconclusiveReason::EdgeStraddle);
                    Placement::Unplaced(InconclusiveReason::EdgeStraddle)
                } else if event.weak {
                    Placement::Unplaced(InconclusiveReason::WeakOrigin)
                } else {
                    Placement::Event(k)
                }
            }
            None if observed => Placement::Missing,
            None => {
                cut = Some(InconclusiveReason::ObservationGap);
                Placement::Unplaced(InconclusiveReason::ObservationGap)
            }
        };
        placements.push(placement);
    }
    placements
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1_000_000;

    fn at(earliest: u64, latest: u64) -> KeyedEvent {
        KeyedEvent {
            evidence: TimeInterval {
                earliest: Some(Nanos(earliest)),
                latest: Nanos(latest),
            },
            weak: false,
        }
    }

    /// The anchor table of `hbs_engine.md` "SLOT-C", row by row, with its order (an overrun
    /// before a pause, a pause before an end read). Catches a grid slot that starts where the
    /// walk reached it (the late wake would add up from slot to slot), a slot after an end read
    /// that starts on the grid (a short slot would overrun before it began, A4), and the order of
    /// the rows turned.
    #[test]
    fn the_start_of_a_slot_follows_the_anchor_table() {
        let ready = Nanos(10 * MS + 1_000);
        let kept = PreviousSlot {
            nominal_end: Nanos(10 * MS),
            overran: false,
            paused: false,
            end_read: None,
        };
        let start = |previous: Option<&PreviousSlot>| slot_start(previous, ready);
        assert_eq!(
            start(None),
            SlotStart {
                anchor: SlotAnchor::Start,
                start: ready
            }
        );
        assert_eq!(
            start(Some(&kept)),
            SlotStart {
                anchor: SlotAnchor::Grid,
                start: Nanos(10 * MS)
            }
        );
        let read = PreviousSlot {
            end_read: Some(Nanos(10 * MS + 500_000)),
            ..kept
        };
        assert_eq!(
            start(Some(&read)),
            SlotStart {
                anchor: SlotAnchor::AfterEndRead,
                start: Nanos(10 * MS + 500_000)
            }
        );
        let paused = PreviousSlot {
            paused: true,
            ..read
        };
        assert_eq!(
            start(Some(&paused)),
            SlotStart {
                anchor: SlotAnchor::AfterPause,
                start: ready
            }
        );
        let overran = PreviousSlot {
            overran: true,
            ..paused
        };
        assert_eq!(
            start(Some(&overran)),
            SlotStart {
                anchor: SlotAnchor::AfterOverrun,
                start: ready
            }
        );
    }

    /// The overrun table of `hbs_engine.md` "SLOT-C", each row and its order, and the hold that
    /// wakes late, which is no overrun. Catches an overrun measured from the hold's release (a
    /// late wake would warn), a late preparation reported as late lines, a pause that took the
    /// slot past E reported as late lines, a pause in the hold released after E kept as held
    /// (J192), and the amounts measured from another instant.
    #[test]
    fn an_overrun_is_what_was_late_at_the_nominal_end() {
        let facts = SlotFacts {
            start: Nanos(0),
            length: 10 * MS,
            arrived: Nanos(0),
            lines_done: Some(Nanos(4 * MS)),
            next_ready: Some(Nanos(4 * MS)),
            paused: false,
            released: None,
        };
        assert_eq!(slot_overrun(&facts), None);
        let exact = SlotFacts {
            lines_done: Some(Nanos(10 * MS)),
            next_ready: Some(Nanos(10 * MS)),
            ..facts
        };
        assert_eq!(slot_overrun(&exact), None);
        let lines = SlotFacts {
            lines_done: Some(Nanos(12 * MS)),
            next_ready: Some(Nanos(12 * MS)),
            ..facts
        };
        assert_eq!(
            slot_overrun(&lines),
            Some(SlotOverrun {
                by: 2 * MS,
                cause: OverrunCause::Lines
            })
        );
        let prepare = SlotFacts {
            next_ready: Some(Nanos(11 * MS)),
            ..facts
        };
        assert_eq!(
            slot_overrun(&prepare),
            Some(SlotOverrun {
                by: MS,
                cause: OverrunCause::Prepare
            })
        );
        let paused = SlotFacts {
            paused: true,
            lines_done: Some(Nanos(15 * MS)),
            next_ready: Some(Nanos(15 * MS)),
            ..facts
        };
        assert_eq!(
            slot_overrun(&paused),
            Some(SlotOverrun {
                by: 5 * MS,
                cause: OverrunCause::Paused
            })
        );
        let paused_in_time = SlotFacts {
            paused: true,
            ..facts
        };
        assert_eq!(slot_overrun(&paused_in_time), None);
        // A pause in the hold whose release comes after E (J192): an overrun by the release.
        let paused_in_hold = SlotFacts {
            paused: true,
            released: Some(Nanos(13 * MS)),
            ..facts
        };
        assert_eq!(
            slot_overrun(&paused_in_hold),
            Some(SlotOverrun {
                by: 3 * MS,
                cause: OverrunCause::Paused
            })
        );
        // A hold that wakes late without a pause is no overrun.
        let late_wake = SlotFacts {
            released: Some(Nanos(10 * MS + 1_000)),
            ..facts
        };
        assert_eq!(slot_overrun(&late_wake), None);
        let late = SlotFacts {
            start: Nanos(10 * MS),
            arrived: Nanos(20 * MS + 500_000),
            lines_done: Some(Nanos(21 * MS)),
            next_ready: Some(Nanos(21 * MS)),
            ..paused
        };
        assert_eq!(
            slot_overrun(&late),
            Some(SlotOverrun {
                by: MS,
                cause: OverrunCause::Arrival
            })
        );
    }

    /// The five cases of `engine/cases.timeline` as placements, the start edge, a weak event and
    /// a window not wholly observed. Catches a line judged on the first matching event (order
    /// finding, which A2 is not), extra events failing the expectation (A3), a missing event
    /// failed without the whole window observed, and a straddling event that cuts only its own
    /// place.
    #[test]
    fn the_k_th_line_is_judged_on_the_k_th_event() {
        let window = (Nanos(0), Nanos(20 * MS));
        let one = at(MS, MS);
        let two = at(2 * MS, 2 * MS);
        let three = at(3 * MS, 3 * MS);
        assert_eq!(
            place_ordered(2, window, &[one, two], true),
            [Placement::Event(0), Placement::Event(1)]
        );
        assert_eq!(
            place_ordered(2, window, &[one], true),
            [Placement::Event(0), Placement::Missing]
        );
        assert_eq!(
            place_ordered(2, window, &[one, two, three], true),
            [Placement::Event(0), Placement::Event(1)]
        );
        assert_eq!(
            place_ordered(2, window, &[one], false),
            [
                Placement::Event(0),
                Placement::Unplaced(InconclusiveReason::ObservationGap)
            ]
        );
        let straddle = (Nanos(5 * MS), Nanos(25 * MS));
        assert_eq!(
            place_ordered(2, straddle, &[at(4 * MS, 6 * MS), at(7 * MS, 7 * MS)], true),
            [
                Placement::Unplaced(InconclusiveReason::EdgeStraddle),
                Placement::Unplaced(InconclusiveReason::EdgeStraddle)
            ]
        );
        let weak = KeyedEvent { weak: true, ..one };
        assert_eq!(
            place_ordered(2, window, &[weak, two], true),
            [
                Placement::Unplaced(InconclusiveReason::WeakOrigin),
                Placement::Event(1)
            ]
        );
        assert_eq!(
            place_ordered(3, window, &[one, at(19 * MS, 21 * MS)], true),
            [
                Placement::Event(0),
                Placement::Unplaced(InconclusiveReason::EdgeStraddle),
                Placement::Unplaced(InconclusiveReason::EdgeStraddle)
            ]
        );
    }
}
