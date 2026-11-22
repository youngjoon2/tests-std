//! The one position model of the four sources, and the basis that decides freshness (section 4
//! of the description document).

use hbs_schema::{ClockName, StepRef};
use hbs_text::Revision;

/// Where a position comes from (design 8: one position model, four sources).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PositionSource {
    /// The replay of a plan, without devices, in plan order.
    PlanReplay,
    /// A simulation run.
    Simulated,
    /// A bench run.
    Bench,
    /// A finished record. A value only in stage 3: walking a record is stage 5, and no stage-3
    /// code makes a position of this source.
    Record,
}

/// The time axis a position belongs to. Plan time and run clocks are never mixed (AGENTS 2, rule
/// 4): a replay position is on the plan, a run position on the run's clock. A position carries
/// no time value; the layer that lays times over it shows this clock with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PositionClock {
    /// The order of the plan: no clock ran.
    Plan,
    /// The clock of the run that reported the position.
    Run(ClockName),
}

/// Where in the plan a position is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    /// Before the line of a place: the step reference in its run form, the plan's step reference
    /// with `iter:<i>` right after the path of every loop around the node (section 4.1). The
    /// same place has the same value from every source.
    Before(StepRef),
    /// At the end of the plan, or of the run.
    End,
    /// A run reported this step reference and it names no place of the plan: kept as reported
    /// and never turned into a place (an observation inside a window, a loop line, a missing or
    /// out-of-range round).
    Unplaced(StepRef),
    /// The position is not known: nothing was reported yet, the last report was not
    /// understood, or the replay cannot determine its first place's loop count.
    NotKnown,
}

/// Whether a position was made from the documents and inputs that hold now (glossary
/// "신선도").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Freshness {
    Current,
    /// Made from an earlier revision or other inputs. Never current again (section 4.3).
    Stale,
}

/// A position of one of the four sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub source: PositionSource,
    pub location: Location,
    pub clock: PositionClock,
    pub freshness: Freshness,
}

/// What a replay or a mirror was opened on: for every plan file that has an editing buffer, its
/// number in `Plan::files` and the revision of that buffer. A file read without a buffer has no
/// entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Basis {
    pub documents: Vec<(u32, Revision)>,
}

/// What the caller tells a replay or a mirror about its basis (section 4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BasisChange {
    /// The buffer of plan file `file` is at `revision` now.
    Document { file: u32, revision: Revision },
    /// An input outside the revisions changed: the DUT profile, the bench, the target, the
    /// registry, or a file read without a buffer.
    Input,
}

pub(crate) fn validate_file(
    plan: &hbs_plan::RunnablePlan,
    file: u32,
) -> Result<(), crate::DebugError> {
    if (file as usize) < plan.plan().files().len() {
        Ok(())
    } else {
        Err(crate::DebugError::NoSuchFile { file })
    }
}

impl Basis {
    pub(crate) fn validate(&self, plan: &hbs_plan::RunnablePlan) -> Result<(), crate::DebugError> {
        let mut seen = std::collections::HashSet::new();
        for &(file, _) in &self.documents {
            validate_file(plan, file)?;
            if !seen.insert(file) {
                return Err(crate::DebugError::FileTwice { file });
            }
        }
        Ok(())
    }

    pub(crate) fn observe(&self, freshness: &mut Freshness, change: BasisChange) -> Freshness {
        if match change {
            BasisChange::Document { file, revision } => !self.documents.contains(&(file, revision)),
            BasisChange::Input => true,
        } {
            *freshness = Freshness::Stale;
        }
        *freshness
    }
}
