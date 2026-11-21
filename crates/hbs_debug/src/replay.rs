//! The replay of a plan: positions in plan order without devices, walked with the six
//! manipulations by the replay table (sections 4.2, 5.3 and 5.4 of the description document).

use std::sync::Arc;

use hbs_plan::RunnablePlan;
use hbs_text::LineId;

use crate::breakpoint::DebugDocument;
use crate::error::DebugError;
use crate::operation::{Operation, Unavailable};
use crate::position::{Basis, BasisChange, Freshness, Position};
use crate::table::ReplayRow;

/// No skeleton value exists: [`Replay::start`] always answers the stage marker, so the methods
/// below cannot be reached until S3-N7 gives the type its fields.
#[derive(Clone, Debug)]
enum Unbuilt {}

/// The replay of one runnable plan.
#[derive(Clone, Debug)]
pub struct Replay {
    unbuilt: Unbuilt,
}

/// What a manipulation of a replay did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayOutcome {
    /// The replay is at another place ([`Replay::position`]). `hit` lists the breakpoints that
    /// name that place, as (plan file, line), in the order of the documents and of their sets;
    /// it is empty when none does.
    Moved { hit: Vec<(u32, LineId)> },
    /// The replay ended where it was.
    Stopped,
    /// Nothing changed, for this reason.
    Unavailable(Unavailable),
}

impl Replay {
    /// Opens a replay of `plan` at its first place, on `basis`, with the breakpoints of
    /// `documents` resolved against it (section 3.2).
    ///
    /// Skeleton: every call answers [`DebugError::NotInThisStage`] until the implementation
    /// package S3-N7 fills the body.
    pub fn start(
        plan: Arc<RunnablePlan>,
        basis: Basis,
        documents: &[DebugDocument<'_>],
    ) -> Result<Replay, DebugError> {
        let _ = (plan, basis, documents);
        Err(DebugError::NotInThisStage)
    }

    /// The position of the replay: source `PlanReplay`, clock `Plan`.
    pub fn position(&self) -> Position {
        match self.unbuilt {}
    }

    /// The row of the replay table the replay is in now.
    pub fn row(&self) -> ReplayRow {
        match self.unbuilt {}
    }

    /// Whether `operation` can be done now, without doing it: the cell of the table for the
    /// row, and the answer of its arrival rule.
    pub fn availability(&self, operation: Operation) -> Result<(), Unavailable> {
        let _ = operation;
        match self.unbuilt {}
    }

    /// Does `operation` by the replay table.
    pub fn execute(&mut self, operation: Operation) -> ReplayOutcome {
        let _ = operation;
        match self.unbuilt {}
    }

    /// Takes a change of the basis and answers the freshness after it (section 4.3).
    pub fn observe_basis(&mut self, change: BasisChange) -> Freshness {
        let _ = change;
        match self.unbuilt {}
    }
}
