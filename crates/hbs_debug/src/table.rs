//! The two tables: the replay table and the live table (sections 5.4 and 5.5 of the
//! description document).
//!
//! Each table holds every row times every operation exactly once, row by row in the order of
//! the rows' `ALL` and, within a row, in the order of `Operation::ALL`. The lookup functions
//! read the cell at that place; the integration tests check the layout and that the
//! description document writes the same cells.

use crate::operation::{Operation, Unavailable};

spelled! {
    /// A row of the replay table: the kind of place a replay is at, or the state of the replay
    /// itself. A stopped replay is in `Stopped`, else a stale one in `Stale`, else the row is
    /// the kind of its place (section 4.2).
    pub enum ReplayRow {
        /// Before a node with no place inside it.
        Line => "line",
        /// Before a `step` or a `call`, whose scope holds places.
        Scope => "scope",
        /// At the end of the plan.
        End => "end",
        /// The replay is stale.
        Stale => "stale",
        /// The replay was stopped.
        Stopped => "stopped",
    }
}

spelled! {
    /// Where a manipulation of a replay arrives (section 5.3).
    pub enum Arrival {
        /// The first breakpoint place after this place in run order; the end when there is none.
        NextBreakpoint => "next-breakpoint",
        /// The first place past this node: its windows, the group of a `call`, the whole `step`.
        PastLine => "past-line",
        /// The first place inside the scope; past the node when the scope holds no place.
        Inside => "inside",
        /// The first place past the frame around this place: the step, the group, the test, the
        /// file setup or the file teardown.
        PastFrame => "past-frame",
        /// The replay ends where it is.
        EndReplay => "end-replay",
    }
}

/// A cell of the replay table: where the manipulation arrives, or why it cannot be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayCell {
    Arrive(Arrival),
    Unavailable(Unavailable),
}

/// One cell of the replay table with its row and operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayEntry {
    pub row: ReplayRow,
    pub operation: Operation,
    pub cell: ReplayCell,
}

const fn arrive(row: ReplayRow, operation: Operation, arrival: Arrival) -> ReplayEntry {
    ReplayEntry {
        row,
        operation,
        cell: ReplayCell::Arrive(arrival),
    }
}

const fn refuse_replay(row: ReplayRow, operation: Operation, why: Unavailable) -> ReplayEntry {
    ReplayEntry {
        row,
        operation,
        cell: ReplayCell::Unavailable(why),
    }
}

/// The replay table (section 5.4 of the description document): five rows times six operations.
pub const REPLAY_TABLE: [ReplayEntry; 30] = {
    use Arrival::{EndReplay, Inside, NextBreakpoint, PastFrame, PastLine};
    use Operation::{Continue, Pause, StepIn, StepOut, StepOver, Stop};
    use ReplayRow::{End, Line, Scope, Stale, Stopped};
    use Unavailable::{AlreadyEnded, NothingRunning, PlanEnd};
    [
        arrive(Line, Continue, NextBreakpoint),
        arrive(Line, StepOver, PastLine),
        arrive(Line, StepIn, PastLine),
        arrive(Line, StepOut, PastFrame),
        refuse_replay(Line, Pause, NothingRunning),
        arrive(Line, Stop, EndReplay),
        arrive(Scope, Continue, NextBreakpoint),
        arrive(Scope, StepOver, PastLine),
        arrive(Scope, StepIn, Inside),
        arrive(Scope, StepOut, PastFrame),
        refuse_replay(Scope, Pause, NothingRunning),
        arrive(Scope, Stop, EndReplay),
        refuse_replay(End, Continue, PlanEnd),
        refuse_replay(End, StepOver, PlanEnd),
        refuse_replay(End, StepIn, PlanEnd),
        refuse_replay(End, StepOut, PlanEnd),
        refuse_replay(End, Pause, NothingRunning),
        arrive(End, Stop, EndReplay),
        refuse_replay(Stale, Continue, Unavailable::Stale),
        refuse_replay(Stale, StepOver, Unavailable::Stale),
        refuse_replay(Stale, StepIn, Unavailable::Stale),
        refuse_replay(Stale, StepOut, Unavailable::Stale),
        refuse_replay(Stale, Pause, Unavailable::Stale),
        arrive(Stale, Stop, EndReplay),
        refuse_replay(Stopped, Continue, AlreadyEnded),
        refuse_replay(Stopped, StepOver, AlreadyEnded),
        refuse_replay(Stopped, StepIn, AlreadyEnded),
        refuse_replay(Stopped, StepOut, AlreadyEnded),
        refuse_replay(Stopped, Pause, AlreadyEnded),
        refuse_replay(Stopped, Stop, AlreadyEnded),
    ]
};

/// The cell of the replay table for `row` and `operation`.
pub fn replay_cell(row: ReplayRow, operation: Operation) -> ReplayCell {
    // The table is laid out row by row in the order of the `ALL`s, which is the order of the
    // discriminants, and its length is rows times operations: the index is in range.
    REPLAY_TABLE[row as usize * Operation::ALL.len() + operation as usize].cell
}

spelled! {
    /// A row of the live table: the state of the run as the mirror last saw it (section 6).
    pub enum LiveState {
        /// Running: the run is going through its lines.
        Running => "running",
        /// Halted at a breakpoint.
        AtBreakpoint => "at-breakpoint",
        /// Halted by a pause.
        Paused => "paused",
        /// Halted at a failure or an error, before cleanup (design 8, DEB-4).
        AtFailure => "at-failure",
        /// A stop was requested and the run goes through cleanup to its end.
        StopRequested => "stop-requested",
        /// The run ended.
        Ended => "ended",
        /// The state is not known: nothing was reported yet, or the last report was not
        /// understood.
        Unknown => "unknown",
        /// The engine accepted the second stop: the run skips cleanup and goes to the safe
        /// sequence, and no stop is left to send (S3-C decisions 93.3).
        SkippingCleanup => "skipping-cleanup",
    }
}

spelled! {
    /// A request to the run, in this crate's vocabulary. The caller translates it into the
    /// engine's debug message (stage 5); it is not a control message of stage 3.
    pub enum Request {
        Continue => "continue",
        StepOver => "step-over",
        StepIn => "step-in",
        StepOut => "step-out",
        Pause => "pause",
        /// Stop through cleanup.
        Stop => "stop",
        /// The second stop: skip cleanup and go to the safe sequence (ux 7).
        StopSkippingCleanup => "stop-skipping-cleanup",
    }
}

/// A cell of the live table: the request to send, or why the manipulation cannot be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveCell {
    Send(Request),
    Unavailable(Unavailable),
}

/// One cell of the live table with its state and operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveEntry {
    pub state: LiveState,
    pub operation: Operation,
    pub cell: LiveCell,
}

const fn send(state: LiveState, operation: Operation, request: Request) -> LiveEntry {
    LiveEntry {
        state,
        operation,
        cell: LiveCell::Send(request),
    }
}

const fn refuse_live(state: LiveState, operation: Operation, why: Unavailable) -> LiveEntry {
    LiveEntry {
        state,
        operation,
        cell: LiveCell::Unavailable(why),
    }
}

/// The live table (section 5.5 of the description document): eight states times six
/// operations.
pub const LIVE_TABLE: [LiveEntry; 48] = {
    use LiveState::{
        AtBreakpoint, AtFailure, Ended, Paused, Running, SkippingCleanup, StopRequested, Unknown,
    };
    use Operation::{Continue, Pause, StepIn, StepOut, StepOver, Stop};
    use Unavailable::{AlreadyEnded, AlreadyHalted, NotHalted, StateUnknown, StopAlreadyRequested};
    [
        refuse_live(Running, Continue, NotHalted),
        refuse_live(Running, StepOver, NotHalted),
        refuse_live(Running, StepIn, NotHalted),
        refuse_live(Running, StepOut, NotHalted),
        send(Running, Pause, Request::Pause),
        send(Running, Stop, Request::Stop),
        send(AtBreakpoint, Continue, Request::Continue),
        send(AtBreakpoint, StepOver, Request::StepOver),
        send(AtBreakpoint, StepIn, Request::StepIn),
        send(AtBreakpoint, StepOut, Request::StepOut),
        refuse_live(AtBreakpoint, Pause, AlreadyHalted),
        send(AtBreakpoint, Stop, Request::Stop),
        send(Paused, Continue, Request::Continue),
        send(Paused, StepOver, Request::StepOver),
        send(Paused, StepIn, Request::StepIn),
        send(Paused, StepOut, Request::StepOut),
        refuse_live(Paused, Pause, AlreadyHalted),
        send(Paused, Stop, Request::Stop),
        send(AtFailure, Continue, Request::Continue),
        send(AtFailure, StepOver, Request::StepOver),
        send(AtFailure, StepIn, Request::StepIn),
        send(AtFailure, StepOut, Request::StepOut),
        refuse_live(AtFailure, Pause, AlreadyHalted),
        send(AtFailure, Stop, Request::Stop),
        refuse_live(StopRequested, Continue, Unavailable::StopRequested),
        refuse_live(StopRequested, StepOver, Unavailable::StopRequested),
        refuse_live(StopRequested, StepIn, Unavailable::StopRequested),
        refuse_live(StopRequested, StepOut, Unavailable::StopRequested),
        refuse_live(StopRequested, Pause, Unavailable::StopRequested),
        send(StopRequested, Stop, Request::StopSkippingCleanup),
        refuse_live(Ended, Continue, AlreadyEnded),
        refuse_live(Ended, StepOver, AlreadyEnded),
        refuse_live(Ended, StepIn, AlreadyEnded),
        refuse_live(Ended, StepOut, AlreadyEnded),
        refuse_live(Ended, Pause, AlreadyEnded),
        refuse_live(Ended, Stop, AlreadyEnded),
        refuse_live(Unknown, Continue, StateUnknown),
        refuse_live(Unknown, StepOver, StateUnknown),
        refuse_live(Unknown, StepIn, StateUnknown),
        refuse_live(Unknown, StepOut, StateUnknown),
        refuse_live(Unknown, Pause, StateUnknown),
        send(Unknown, Stop, Request::Stop),
        refuse_live(SkippingCleanup, Continue, Unavailable::StopRequested),
        refuse_live(SkippingCleanup, StepOver, Unavailable::StopRequested),
        refuse_live(SkippingCleanup, StepIn, Unavailable::StopRequested),
        refuse_live(SkippingCleanup, StepOut, Unavailable::StopRequested),
        refuse_live(SkippingCleanup, Pause, Unavailable::StopRequested),
        refuse_live(SkippingCleanup, Stop, StopAlreadyRequested),
    ]
};

/// The cell of the live table for `state` and `operation`.
pub fn live_cell(state: LiveState, operation: Operation) -> LiveCell {
    // Laid out like the replay table: the index is in range.
    LIVE_TABLE[state as usize * Operation::ALL.len() + operation as usize].cell
}
