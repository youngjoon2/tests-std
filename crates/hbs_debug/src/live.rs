//! The mirror of a run: the state, the guard token and the position the run last reported, in
//! this crate's input vocabulary, and the requests by the live table (sections 5.5 and 6 of
//! the description document).

use std::sync::Arc;

use hbs_plan::RunnablePlan;
use hbs_schema::{ClockName, Source, StepRef};

use crate::error::DebugError;
use crate::operation::{Operation, Unavailable};
use crate::position::{Basis, BasisChange, Freshness, Position};
use crate::table::{LiveState, Request};

/// The value the engine attaches to a run state so that a request made from an older state does
/// nothing (DEB-2). This crate copies it into requests and never compares or orders it. It is
/// not the arming token: the arming token never leaves the engine (contract 32a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GuardToken(u64);

impl GuardToken {
    /// The token with this raw value, as the caller read it from the engine's report.
    pub const fn new(raw: u64) -> GuardToken {
        GuardToken(raw)
    }

    /// The raw value, for the caller that writes it into the engine's debug message.
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// A run state the engine reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunState {
    Running,
    AtBreakpoint,
    Paused,
    AtFailure,
    StopRequested,
    Ended,
}

/// One report of the run state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateReport {
    pub state: RunState,
    /// The guard token the engine attached to this state, if it attached one.
    pub token: Option<GuardToken>,
    /// The run position, as a step reference in its run form, if the engine reported one.
    pub at: Option<StepRef>,
}

/// What the caller hands the mirror, translated from the engine's events (stage 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiveInput {
    State(StateReport),
    /// A report the caller could not translate into this vocabulary, kept as received
    /// (AGENTS 2, rule 2). The state becomes unknown.
    NotUnderstood {
        raw: String,
    },
}

/// A request to send to the run: the request of the live table and the guard token of the
/// last state the mirror saw (`None` when that state had none or no state was seen yet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlRequest {
    pub request: Request,
    pub token: Option<GuardToken>,
}

/// No skeleton value exists: [`Live::start`] always answers the stage marker, so the methods
/// below cannot be reached until S3-N7 gives the type its fields.
#[derive(Clone, Debug)]
enum Unbuilt {}

/// The mirror of one run of a runnable plan.
#[derive(Clone, Debug)]
pub struct Live {
    unbuilt: Unbuilt,
}

impl Live {
    /// Opens the mirror of a run of `plan` from `source`, whose positions are on `clock`, on
    /// `basis`. Nothing is seen yet: the state is unknown, there is no token, the position is
    /// not known.
    ///
    /// Skeleton: every call answers [`DebugError::NotInThisStage`] until the implementation
    /// package S3-N7 fills the body.
    pub fn start(
        plan: Arc<RunnablePlan>,
        basis: Basis,
        source: Source,
        clock: ClockName,
    ) -> Result<Live, DebugError> {
        let _ = (plan, basis, source, clock);
        Err(DebugError::NotInThisStage)
    }

    /// Takes one report of the run (section 6).
    pub fn observe(&mut self, input: LiveInput) {
        let _ = input;
        match self.unbuilt {}
    }

    /// The state the mirror last saw: the row of the live table.
    pub fn state(&self) -> LiveState {
        match self.unbuilt {}
    }

    /// The guard token of the last state the mirror saw.
    pub fn token(&self) -> Option<GuardToken> {
        match self.unbuilt {}
    }

    /// The text of the last report that was not understood, while the state is unknown because
    /// of it.
    pub fn unread(&self) -> Option<&str> {
        match self.unbuilt {}
    }

    /// The run position the mirror last saw, with the source and clock of the run.
    pub fn position(&self) -> Position {
        match self.unbuilt {}
    }

    /// The request for `operation` by the live table, or why it cannot be done. It changes
    /// nothing: the mirror changes only by reports.
    pub fn request(&self, operation: Operation) -> Result<ControlRequest, Unavailable> {
        let _ = operation;
        match self.unbuilt {}
    }

    /// Takes a change of the basis and answers the freshness of the position after it
    /// (section 4.3).
    pub fn observe_basis(&mut self, change: BasisChange) -> Freshness {
        let _ = change;
        match self.unbuilt {}
    }
}
