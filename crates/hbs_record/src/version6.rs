//! The new line and labels of record version 6 (contract change SLOT-C, ADR 0067;
//! `hbs_record.md`, "기록 판 6"): the `slot` line of a step's slot, its anchor and its
//! overrun, and the spellings version 6 adds to labels of earlier versions.
//!
//! Package SLOT-N2 raised [`RECORD_VERSION`](crate::RECORD_VERSION) to 6 with the members and
//! variants of existing types ([`EventBody::Slot`](crate::EventBody::Slot),
//! [`VerdictEvent::ordinal`](crate::VerdictEvent::ordinal) and
//! [`read_late`](crate::VerdictEvent::read_late), [`Mode::ExpectAtEnd`](crate::Mode),
//! [`VerdictNote::SlotOverrun`](crate::VerdictNote)), the fold rules (`fold.rs`) and the exports;
//! the bytes are `hbs_wire`'s.

use hbs_schema::{ClockName, Nanos, StepRef, TimeSpan};

use crate::spelling::spellings;

/// The line `slot`: a step's slot ended (after its hold, at its overrun's end, or cut). It
/// stands after the slot's verdict lines and before the step's `leave`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotEvent {
    /// The `slot` line.
    pub step: StepRef,
    /// `W` in ns.
    pub length: u64,
    pub anchor: SlotAnchor,
    /// [S, S + W]: computed, not measured.
    pub nominal: TimeSpan,
    /// The instant the step's lines were done (or cut).
    pub lines_done: Nanos,
    /// The instant the hold was released: only for a slot that kept its time and was not cut.
    pub held_to: Option<Nanos>,
    /// Only for a slot that did not keep its time.
    pub overrun: Option<Overrun>,
    pub clock: ClockName,
}

/// Where a slot started (design 6.5, ADR 0067 decision 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotAnchor {
    /// The instant its observers were prepared: the first slot of a chain.
    Start,
    /// The nominal end of the previous sibling slot, which kept its time (the grid).
    Grid,
    /// The instant it was reached after the previous sibling slot overran.
    AfterOverrun,
    /// The reply to the previous sibling slot's last end read.
    AfterEndRead,
    /// The instant it was reached after a pause in the previous sibling slot.
    AfterPause,
}

spellings!(SlotAnchor {
    Start => "start",
    Grid => "grid",
    AfterOverrun => "after_overrun",
    AfterEndRead => "after_end_read",
    AfterPause => "after_pause",
});

impl SlotAnchor {
    /// Every anchor, in the order of the spelling table.
    pub const ALL: [SlotAnchor; 5] = [
        SlotAnchor::Start,
        SlotAnchor::Grid,
        SlotAnchor::AfterOverrun,
        SlotAnchor::AfterEndRead,
        SlotAnchor::AfterPause,
    ];
}

/// How a slot did not keep its time: a warning, never a verdict (ADR 0067 decision 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overrun {
    /// How far past the nominal end the slot ended, in ns.
    pub by: u64,
    pub cause: OverrunCause,
    /// The line that ran at the nominal end ([`OverrunCause::Lines`]) or the next slot's line
    /// whose preparation was late ([`OverrunCause::Prepare`]). `None` for the other causes.
    pub step: Option<StepRef>,
}

/// What was late.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrunCause {
    /// The step's lines ran past the nominal end.
    Lines,
    /// The next slot's preparation was not done at the nominal end.
    Prepare,
    /// The engine reached the slot after its nominal end.
    Arrival,
    /// A pause in the slot took it past its nominal end.
    Paused,
}

spellings!(OverrunCause {
    Lines => "lines",
    Prepare => "prepare",
    Arrival => "arrival",
    Paused => "paused",
});

impl OverrunCause {
    /// Every cause, in the order of the spelling table.
    pub const ALL: [OverrunCause; 4] = [
        OverrunCause::Lines,
        OverrunCause::Prepare,
        OverrunCause::Arrival,
        OverrunCause::Paused,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mode, VerdictNote};

    /// Each label reads back from its spelling and the spellings are the contract's, and the
    /// two spellings version 6 adds to older labels read as the new variants. Catches a spelling
    /// typed otherwise than `hbs_record.md` ("기록 판 6"), two labels sharing one, and a new
    /// variant that reads as an older spelling.
    #[test]
    fn the_spellings_of_version_6_are_the_contracts() {
        let anchors: Vec<&str> = SlotAnchor::ALL.iter().map(SlotAnchor::as_str).collect();
        assert_eq!(
            anchors,
            [
                "start",
                "grid",
                "after_overrun",
                "after_end_read",
                "after_pause"
            ]
        );
        for anchor in SlotAnchor::ALL {
            assert_eq!(SlotAnchor::parse(anchor.as_str()), Some(anchor));
        }
        let causes: Vec<&str> = OverrunCause::ALL.iter().map(OverrunCause::as_str).collect();
        assert_eq!(causes, ["lines", "prepare", "arrival", "paused"]);
        for cause in OverrunCause::ALL {
            assert_eq!(OverrunCause::parse(cause.as_str()), Some(cause));
        }
        assert_eq!(Mode::parse("expect_at_end"), Some(Mode::ExpectAtEnd));
        assert_eq!(Mode::ExpectAtEnd.as_str(), "expect_at_end");
        assert_eq!(
            VerdictNote::parse("slot_overrun"),
            Some(VerdictNote::SlotOverrun)
        );
        assert_eq!(VerdictNote::SlotOverrun.as_str(), "slot_overrun");
    }
}
