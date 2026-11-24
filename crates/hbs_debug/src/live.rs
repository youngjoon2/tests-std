//! The mirror of a run: the state, the guard token and the position the run last reported, in
//! this crate's input vocabulary, and the requests by the live table (sections 5.5 and 6 of
//! the description document).

use std::sync::Arc;

use hbs_plan::RunnablePlan;
use hbs_schema::{ClockName, Source, StepRef};

use crate::error::DebugError;
use crate::index::Index;
use crate::operation::{Operation, Unavailable};
use crate::position::{
    Basis, BasisChange, Freshness, Location, Position, PositionClock, PositionSource,
};
use crate::table::{LiveCell, LiveState, Request, live_cell};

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
    /// The engine accepted the request `stop-skipping-cleanup`: the caller read that reply
    /// (S3-C decisions 93.3). From here every state but `ended` is `skipping-cleanup`.
    SecondStopAccepted,
}

/// A request to send to the run: the request of the live table and the guard token of the
/// last state the mirror saw (`None` when that state had none or no state was seen yet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlRequest {
    pub request: Request,
    pub token: Option<GuardToken>,
}

/// The mirror of one run of a runnable plan.
#[derive(Clone, Debug)]
pub struct Live {
    index: Arc<Index>,
    basis: Basis,
    position: Position,
    state: LiveState,
    token: Option<GuardToken>,
    unread: Option<String>,
    /// The engine accepted the second stop: no stop is left to send.
    second_stop: bool,
}

impl Live {
    /// Opens the mirror of a run of `plan` from `source`, whose positions are on `clock`, on
    /// `basis`. Nothing is seen yet: the state is unknown, there is no token, the position is
    /// not known.
    ///
    pub fn start(
        plan: Arc<RunnablePlan>,
        basis: Basis,
        source: Source,
        clock: ClockName,
    ) -> Result<Live, DebugError> {
        basis.validate(&plan)?;
        Ok(Self {
            index: Arc::new(Index::new(&plan)?),
            basis,
            position: Position {
                source: match source {
                    Source::Simulated => PositionSource::Simulated,
                    Source::Bench => PositionSource::Bench,
                },
                clock: PositionClock::Run(clock),
                location: Location::NotKnown,
                freshness: Freshness::Current,
            },
            state: LiveState::Unknown,
            token: None,
            unread: None,
            second_stop: false,
        })
    }

    /// Takes one report of the run (section 6).
    pub fn observe(&mut self, input: LiveInput) {
        match input {
            LiveInput::SecondStopAccepted => {
                self.second_stop = true;
                if self.state != LiveState::Ended {
                    self.state = LiveState::SkippingCleanup;
                }
            }
            LiveInput::NotUnderstood { raw } => {
                self.state = if self.second_stop {
                    LiveState::SkippingCleanup
                } else {
                    LiveState::Unknown
                };
                self.position.location = Location::NotKnown;
                self.unread = Some(raw);
            }
            LiveInput::State(report) => {
                self.unread = None;
                self.token = report.token;
                self.state = match report.state {
                    RunState::Ended => LiveState::Ended,
                    _ if self.second_stop => LiveState::SkippingCleanup,
                    RunState::Running => LiveState::Running,
                    RunState::AtBreakpoint => LiveState::AtBreakpoint,
                    RunState::Paused => LiveState::Paused,
                    RunState::AtFailure => LiveState::AtFailure,
                    RunState::StopRequested => LiveState::StopRequested,
                };
                self.position.location = if report.state == RunState::Ended {
                    Location::End
                } else {
                    match report.at {
                        Some(at) if self.index.placed(&at) => Location::Before(at),
                        Some(at) => Location::Unplaced(at),
                        None => Location::NotKnown,
                    }
                };
            }
        }
    }

    /// The state the mirror last saw: the row of the live table.
    pub fn state(&self) -> LiveState {
        self.state
    }

    /// The guard token of the last state the mirror saw.
    pub fn token(&self) -> Option<GuardToken> {
        self.token
    }

    /// The text of the last report that was not understood, until the next state report.
    pub fn unread(&self) -> Option<&str> {
        self.unread.as_deref()
    }

    /// The run position the mirror last saw, with the source and clock of the run.
    pub fn position(&self) -> Position {
        self.position.clone()
    }

    /// The request for `operation` by the live table, or why it cannot be done. It changes
    /// nothing: the mirror changes only by what the engine reported or answered.
    pub fn request(&self, operation: Operation) -> Result<ControlRequest, Unavailable> {
        match live_cell(self.state, operation) {
            LiveCell::Send(request) => Ok(ControlRequest {
                request,
                token: self.token,
            }),
            LiveCell::Unavailable(reason) => Err(reason),
        }
    }

    /// Takes a change of the basis and answers the freshness of the position after it
    /// (section 4.3).
    pub fn observe_basis(&mut self, change: BasisChange) -> Freshness {
        self.basis.observe(&mut self.position.freshness, change)
    }
}
